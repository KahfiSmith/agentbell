mod atomic_file;
mod autostart;
mod media;
mod server;
mod settings;
mod store;
mod toast;
mod updates;

use agentbell_protocol::{
    resolve_port, AgentEvent, AgentState, AppSettings, OverlayPosition, SessionSnapshot,
};
use media::CustomMediaMap;
use settings::SettingsStore;
use std::io::Write;
use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use store::SessionStore;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::window::Color;
use tauri::{
    Emitter, LogicalSize, Manager, PhysicalPosition, PhysicalSize, RunEvent, Size, State,
    WebviewUrl, WebviewWindowBuilder, WindowEvent,
};

const TOAST_EVENT: &str = "agentbell://toast";
const SETTINGS_EVENT: &str = "agentbell://settings";
const MEDIA_EVENT: &str = "agentbell://media";
const TRAY_ICON_PNG: &[u8] = include_bytes!("../icons/tray.png");

const TOAST_WIDTH: f64 = 360.0;
const TOAST_HEIGHT: f64 = 84.0;
#[cfg(target_os = "linux")]
const CORNER_RADIUS: i32 = 16;

#[cfg(target_os = "linux")]
fn apply_rounded_shape(window: &tauri::WebviewWindow) {
    use gtk::prelude::WidgetExt;

    let Ok(gtk_win) = window.gtk_window() else {
        return;
    };

    let w = TOAST_WIDTH as i32;
    let h = TOAST_HEIGHT as i32;
    let r = CORNER_RADIUS;
    let region = cairo::Region::create();

    // Middle solid body
    let _ = region.union_rectangle(&cairo::RectangleInt::new(0, r, w, h - 2 * r));

    // Top and bottom rounded corner slices
    for i in 0..r {
        let dy = (r - i) as f64 - 0.5;
        let dx = ((r as f64).powi(2) - dy.powi(2)).max(0.0).sqrt();
        let inset = (r as f64 - dx).floor() as i32;
        let slice_w = (w - 2 * inset).max(1);
        let _ = region.union_rectangle(&cairo::RectangleInt::new(inset, i, slice_w, 1));
        let _ = region.union_rectangle(&cairo::RectangleInt::new(inset, h - 1 - i, slice_w, 1));
    }

    gtk_win.shape_combine_region(Some(&region));
}

#[cfg(not(target_os = "linux"))]
fn apply_rounded_shape(_window: &tauri::WebviewWindow) {}

#[derive(Default)]
struct Toasts {
    queue: Mutex<toast::Queue>,
    tick_pending: AtomicBool,
    clock_ready: Condvar,
}

#[derive(serde::Serialize, Clone)]
struct PresentedToast {
    snapshot: SessionSnapshot,
    progress: Option<f64>,
    chime: bool,
}

impl Toasts {
    fn present(&self, app: &tauri::AppHandle, snapshot: SessionSnapshot, respect_settings: bool) {
        let settings = app.state::<SettingsStore>().get();
        let mut queue = self.queue.lock().unwrap_or_else(|err| err.into_inner());
        if respect_settings && !settings.should_pop_for(snapshot.state) {
            if snapshot.state == AgentState::Running {
                queue.clear_queued_input(&snapshot.session_id);
            }
            return;
        }
        match queue.offer(snapshot) {
            toast::Offer::Show(snapshot) => self.show(app, &mut queue, snapshot, &settings),
            toast::Offer::Refresh(snapshot) => {
                let _ = app.emit_to(
                    "overlay",
                    TOAST_EVENT,
                    PresentedToast {
                        snapshot,
                        progress: queue.progress(Instant::now()),
                        chime: false,
                    },
                );
            }
            toast::Offer::Wait => {}
        }
    }

    fn show(
        &self,
        app: &tauri::AppHandle,
        queue: &mut toast::Queue,
        snapshot: SessionSnapshot,
        settings: &AppSettings,
    ) {
        let now = Instant::now();
        queue.begin(
            snapshot.clone(),
            Duration::from_secs(settings.auto_hide_secs),
            now,
        );
        if queue.has_clock() {
            self.clock_ready.notify_one();
        }
        let _ = app.emit_to(
            "overlay",
            TOAST_EVENT,
            PresentedToast {
                snapshot,
                progress: queue.progress(now),
                chime: true,
            },
        );
        show_toast_window(app, settings.position);
    }

    fn dismiss(&self, app: &tauri::AppHandle, session: Option<&str>) {
        let mut queue = self.queue.lock().unwrap_or_else(|err| err.into_inner());
        if let Some(session) = session {
            queue.remove_pending(session);
            if queue
                .active
                .as_ref()
                .is_none_or(|active| active.session_id != session)
            {
                return;
            }
        }
        self.advance(app, &mut queue);
    }

    fn advance(&self, app: &tauri::AppHandle, queue: &mut toast::Queue) {
        if let Some(next) = queue.advance() {
            self.show(app, queue, next, &app.state::<SettingsStore>().get());
        } else if let Some(window) = app.get_webview_window("overlay") {
            let _ = window.hide();
        }
    }

    fn tick(&self, app: &tauri::AppHandle) {
        let mut queue = self.queue.lock().unwrap_or_else(|err| err.into_inner());
        match queue.progress(Instant::now()) {
            Some(0.0) => self.advance(app, &mut queue),
            Some(progress) => {
                let _ = app.emit_to("overlay", "agentbell://toast-progress", progress);
            }
            None => {}
        }
    }
}

fn start_toast_clock(app: &tauri::AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || loop {
        let toasts = app.state::<Toasts>();
        let queue = toasts.queue.lock().unwrap_or_else(|err| err.into_inner());
        drop(
            toasts
                .clock_ready
                .wait_while(queue, |queue| !queue.has_clock())
                .unwrap_or_else(|err| err.into_inner()),
        );
        std::thread::sleep(Duration::from_millis(100));
        if toasts.tick_pending.swap(true, Ordering::AcqRel) {
            continue;
        }
        let handle = app.clone();
        if app
            .run_on_main_thread(move || {
                let toasts = handle.state::<Toasts>();
                toasts.tick(&handle);
                toasts.tick_pending.store(false, Ordering::Release);
            })
            .is_err()
        {
            break;
        }
    });
}

fn position_overlay(window: &tauri::WebviewWindow, pos: OverlayPosition) {
    if let Ok(Some(monitor)) = window.current_monitor() {
        let _ = window.set_position(overlay_position(
            pos,
            *monitor.position(),
            *monitor.size(),
            monitor.scale_factor(),
        ));
    }
}

fn overlay_position(
    pos: OverlayPosition,
    monitor_pos: PhysicalPosition<i32>,
    monitor_size: PhysicalSize<u32>,
    scale: f64,
) -> PhysicalPosition<i32> {
    let win_w = (TOAST_WIDTH * scale) as i32;
    let win_h = (TOAST_HEIGHT * scale) as i32;
    let margin = (20.0 * scale) as i32;
    let top_offset = (36.0 * scale) as i32;

    match pos {
        OverlayPosition::TopCenter => PhysicalPosition::new(
            monitor_pos.x + (monitor_size.width as i32 - win_w) / 2,
            monitor_pos.y + top_offset,
        ),
        OverlayPosition::TopRight => PhysicalPosition::new(
            monitor_pos.x + monitor_size.width as i32 - win_w - margin,
            monitor_pos.y + top_offset,
        ),
        OverlayPosition::BottomRight => PhysicalPosition::new(
            monitor_pos.x + monitor_size.width as i32 - win_w - margin,
            monitor_pos.y + monitor_size.height as i32 - win_h - margin - 24,
        ),
    }
}

fn show_toast_window(app: &tauri::AppHandle, position: OverlayPosition) {
    if let Some(window) = app.get_webview_window("overlay") {
        let _ = window.set_size(Size::Logical(LogicalSize::new(TOAST_WIDTH, TOAST_HEIGHT)));
        position_overlay(&window, position);
        apply_rounded_shape(&window);
        let _ = window.show();
        let _ = window.set_always_on_top(true);
        position_overlay(&window, position);
        apply_rounded_shape(&window);
    }
}

const SETTINGS_WIDTH: f64 = 460.0;
const SETTINGS_HEIGHT: f64 = 560.0;
const SETTINGS_TITLEBAR_ESTIMATE: f64 = 32.0;

fn centered_physical_pos(
    monitor: &tauri::Monitor,
    width: f64,
    height: f64,
) -> (PhysicalPosition<i32>, (f64, f64)) {
    let monitor_size = monitor.size();
    let monitor_pos = monitor.position();
    let scale = monitor.scale_factor();
    let win_w = (width * scale) as i32;
    let win_h = ((height + SETTINGS_TITLEBAR_ESTIMATE) * scale) as i32;
    let x = (monitor_pos.x + ((monitor_size.width as i32) - win_w) / 2).max(0);
    let y = (monitor_pos.y + ((monitor_size.height as i32) - win_h) / 2).max(0);
    (
        PhysicalPosition::new(x, y),
        (x as f64 / scale, y as f64 / scale),
    )
}

fn center_settings_window(window: &tauri::WebviewWindow) {
    let monitor = window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten());
    if let Some(monitor) = monitor {
        let (phys, _) = centered_physical_pos(&monitor, SETTINGS_WIDTH, SETTINGS_HEIGHT);
        let _ = window.set_position(phys);
    } else {
        let _ = window.center();
    }
}

#[cfg(target_os = "linux")]
fn present_settings_window(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    use gtk::glib::prelude::Cast;
    use gtk::prelude::{GtkWindowExt, WidgetExt};

    let gtk_window = window.gtk_window()?;
    gtk_window.realize();

    let timestamp = if let Some(x11_window) = gtk_window
        .window()
        .and_then(|window| window.downcast::<gdkx11::X11Window>().ok())
    {
        // A D-Bus tray activation has no GTK input timestamp. Set the X11 user
        // time before mapping.
        let timestamp = gdkx11::x11_get_server_time(&x11_window);
        x11_window.set_user_time(timestamp);
        timestamp
    } else {
        gtk::current_event_time()
    };

    // Match Tauri's GTK show path so the initially hidden webview is shown too.
    gtk_window.show_all();
    gtk_window.present_with_time(timestamp);
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn present_settings_window(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    window.unminimize()?;
    window.show()?;
    window.set_focus()
}

fn open_settings_window(app: &tauri::AppHandle) {
    let app_handle = app.clone();
    if let Err(err) = app.run_on_main_thread(move || {
        if let Err(err) = show_settings_window(&app_handle) {
            eprintln!("[agentbell] failed to open settings window: {err}");
        }
    }) {
        eprintln!("[agentbell] failed to schedule settings window: {err}");
    }
}

fn show_settings_window(app: &tauri::AppHandle) -> tauri::Result<()> {
    let window = if let Some(window) = app.get_webview_window("settings") {
        window
    } else {
        let mut builder =
            WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("index.html".into()))
                .title("AgentBell Settings")
                .inner_size(SETTINGS_WIDTH, SETTINGS_HEIGHT)
                .resizable(false)
                .background_color(Color(23, 29, 25, 255))
                .visible(false)
                .focused(true);

        if let Ok(Some(monitor)) = app.primary_monitor() {
            let (_, (lx, ly)) = centered_physical_pos(&monitor, SETTINGS_WIDTH, SETTINGS_HEIGHT);
            builder = builder.position(lx, ly);
        } else {
            builder = builder.center();
        }

        builder.build()?
    };

    center_settings_window(&window);
    present_settings_window(&window)?;
    center_settings_window(&window);
    Ok(())
}

#[tauri::command]
fn get_settings(settings_store: State<'_, SettingsStore>) -> AppSettings {
    settings_store.get()
}

#[tauri::command]
fn update_settings(
    next: AppSettings,
    settings_store: State<'_, SettingsStore>,
    app: tauri::AppHandle,
) -> Result<AppSettings, String> {
    let saved = settings_store.update(next)?;
    let _ = app.emit(SETTINGS_EVENT, &saved);

    if let Some(window) = app.get_webview_window("overlay") {
        if window.is_visible().unwrap_or(false) {
            position_overlay(&window, saved.position);
        }
    }

    Ok(saved)
}

#[tauri::command]
fn get_current_toast(toasts: State<'_, Toasts>) -> Option<PresentedToast> {
    let mut queue = toasts.queue.lock().unwrap_or_else(|err| err.into_inner());
    let snapshot = queue.active.clone()?;
    Some(PresentedToast {
        snapshot,
        progress: queue.progress(Instant::now()),
        chime: true,
    })
}

#[tauri::command]
fn set_hover(hovered: bool, toasts: State<'_, Toasts>) {
    toasts
        .queue
        .lock()
        .unwrap_or_else(|err| err.into_inner())
        .hover(hovered, Instant::now());
}

#[tauri::command]
fn hide_overlay(app: tauri::AppHandle, toasts: State<'_, Toasts>) {
    toasts.dismiss(&app, None);
}

#[tauri::command]
fn open_settings(app: tauri::AppHandle) {
    open_settings_window(&app);
}

#[tauri::command]
fn test_notification(state: AgentState, store: State<'_, SessionStore>, app: tauri::AppHandle) {
    let msg = match state {
        AgentState::Done => "Prompt finished! Ready for you.",
        AgentState::NeedsInput => "Waiting for your approval.",
        AgentState::Running => "Generating response...",
        AgentState::Error => "Command exited with error.",
    };
    let snapshot = store.upsert(AgentEvent {
        session_id: "settings-preview".into(),
        agent: "antigravity".into(),
        state,
        label: Some("preview".into()),
        message: Some(msg.into()),
    });
    app.state::<Toasts>().present(&app, snapshot, false);
}

#[tauri::command]
fn get_autostart() -> bool {
    autostart::is_enabled()
}

#[tauri::command]
fn set_autostart(enabled: bool) -> Result<bool, String> {
    autostart::set_enabled(enabled)
}

#[tauri::command]
fn get_custom_media() -> Result<CustomMediaMap, String> {
    media::load_custom_media()
}

#[tauri::command]
fn save_custom_media(
    state: String,
    ext: String,
    bytes: Vec<u8>,
    app: tauri::AppHandle,
) -> Result<CustomMediaMap, String> {
    let updated = media::save_custom_media(&state, &ext, &bytes)?;
    let _ = app.emit(MEDIA_EVENT, &updated);
    Ok(updated)
}

#[tauri::command]
fn clear_custom_media(state: String, app: tauri::AppHandle) -> Result<CustomMediaMap, String> {
    let updated = media::clear_custom_media(&state)?;
    let _ = app.emit(MEDIA_EVENT, &updated);
    Ok(updated)
}

fn setup_tray(app: &tauri::App, store: SessionStore) -> tauri::Result<()> {
    let open_settings_item =
        MenuItem::with_id(app, "open_settings", "Open Settings", true, None::<&str>)?;
    let test_toast_item =
        MenuItem::with_id(app, "test_toast", "Test Notification", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit AgentBell", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[&open_settings_item, &test_toast_item, &sep, &quit_item],
    )?;

    let builder = TrayIconBuilder::with_id("agentbell-tray")
        .icon(tauri::image::Image::from_bytes(TRAY_ICON_PNG)?)
        .tooltip("AgentBell")
        .menu(&menu)
        .on_menu_event(move |app_handle, event| match event.id().as_ref() {
            "open_settings" => open_settings_window(app_handle),
            "test_toast" => {
                let snapshot = store.upsert(AgentEvent {
                    session_id: "tray-preview".into(),
                    agent: "antigravity".into(),
                    state: AgentState::Done,
                    label: Some("preview".into()),
                    message: Some("Prompt finished! Ready for you.".into()),
                });
                app_handle
                    .state::<Toasts>()
                    .present(app_handle, snapshot, false);
            }
            "quit" => {
                app_handle.exit(0);
            }
            _ => {}
        });

    builder.build(app)?;
    Ok(())
}

fn notify_existing_instance(port: u16) -> bool {
    let Ok(addr) = format!("127.0.0.1:{port}").parse::<SocketAddr>() else {
        return false;
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(300)) else {
        return false;
    };
    let _ = stream.set_write_timeout(Some(Duration::from_millis(500)));
    let req = format!(
        "POST /v1/settings HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(req.as_bytes()).is_ok()
}

pub fn run() {
    let store = SessionStore::new();
    let settings_store = SettingsStore::load_or_default();
    let port = resolve_port();

    let app = tauri::Builder::default()
        .manage(store.clone())
        .manage(settings_store.clone())
        .manage(Toasts::default())
        .manage(updates::DesktopUpdates::new())
        .on_window_event(|window, event| {
            if let ("settings", WindowEvent::CloseRequested { api, .. }) = (window.label(), event) {
                api.prevent_close();
                if let Err(err) = window.hide() {
                    eprintln!("[agentbell] failed to hide settings window: {err}");
                }
            }
        })
        .setup(move |app| {
            start_toast_clock(app.handle());
            let app_handle = app.handle().clone();
            let on_change = Arc::new(move |change| {
                let handle = app_handle.clone();
                let _ = app_handle.run_on_main_thread(move || {
                    let toasts = handle.state::<Toasts>();
                    match change {
                        server::SessionChange::Upsert(snapshot) => toasts.present(&handle, snapshot, true),
                        server::SessionChange::Dismiss(session) => toasts.dismiss(&handle, Some(&session)),
                    }
                });
            });

            let app_for_show = app.handle().clone();
            let on_show = Arc::new(move || {
                let handle = app_for_show.clone();
                let _ = app_for_show.run_on_main_thread(move || {
                    let preview = SessionSnapshot {
                        session_id: "manual-show".into(),
                        agent: "agentbell".into(),
                        state: AgentState::Done,
                        label: Some("ready".into()),
                        message: Some("Run `agentbell settings` to customize".into()),
                        updated_at_ms: 0,
                    };
                    handle.state::<Toasts>().present(&handle, preview, false);
                });
            });

            let app_for_settings = app.handle().clone();
            let on_settings = Arc::new(move || {
                open_settings_window(&app_for_settings);
            });

            match server::spawn_http_server(
                port,
                store.clone(),
                on_change,
                on_show,
                on_settings,
            ) {
                Ok(()) => {
                    println!(
                        "[agentbell] Running in background on http://127.0.0.1:{port} (run `agentbell settings` to customize)"
                    );
                }
                Err(err) => {
                    if notify_existing_instance(port) {
                        println!(
                            "[agentbell] Already running on 127.0.0.1:{port}; opened existing Settings window."
                        );
                        std::process::exit(0);
                    }
                    eprintln!("[agentbell] {err}");
                    std::process::exit(1);
                }
            }

            if let Err(err) = setup_tray(app, store.clone()) {
                eprintln!("[agentbell] tray setup failed: {err}");
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            update_settings,
            updates::get_app_version,
            updates::check_for_update,
            updates::install_update,
            get_autostart,
            set_autostart,
            get_current_toast,
            set_hover,
            hide_overlay,
            open_settings,
            test_notification,
            get_custom_media,
            save_custom_media,
            clear_custom_media
        ])
        .build(tauri::generate_context!())
        .expect("error while building AgentBell overlay");

    app.run(|_app_handle, event| {
        if let RunEvent::ExitRequested { code, api, .. } = event {
            // Keep running in background when windows close; allow explicit Quit (code = Some(_)).
            if code.is_none() {
                api.prevent_exit();
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_tray_icon_decodes() {
        let icon = tauri::image::Image::from_bytes(TRAY_ICON_PNG).unwrap();
        assert_eq!((icon.width(), icon.height()), (64, 64));
    }

    #[test]
    fn overlay_preserves_negative_monitor_coordinates() {
        let size = PhysicalSize::new(1920, 1080);
        assert_eq!(
            overlay_position(
                OverlayPosition::TopRight,
                PhysicalPosition::new(-1920, 0),
                size,
                1.0,
            ),
            PhysicalPosition::new(-380, 36)
        );
        assert_eq!(
            overlay_position(
                OverlayPosition::BottomRight,
                PhysicalPosition::new(0, -1080),
                size,
                1.0,
            ),
            PhysicalPosition::new(1540, -128)
        );
    }
}
