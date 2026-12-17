mod media;
mod server;
mod store;

use agentbell_protocol::{resolve_port, OverlayMode, SessionSnapshot};
use media::CustomMediaMap;
use std::sync::Arc;
use std::time::Duration;
use store::SessionStore;
use tauri::{Emitter, LogicalSize, Manager, PhysicalPosition, Size, State};

const SESSIONS_EVENT: &str = "agentbell://sessions";
const MODE_EVENT: &str = "agentbell://mode";
const WINDOW_WIDTH: f64 = 380.0;
const COMPACT_HEIGHT: f64 = 84.0;
const EXPANDED_HEIGHT: f64 = 290.0;
const CUSTOMIZER_HEIGHT: f64 = 360.0;

fn position_top_center(window: &tauri::WebviewWindow) {
    if let Ok(Some(monitor)) = window.current_monitor() {
        let monitor_size = monitor.size();
        let monitor_pos = monitor.position();
        let scale = monitor.scale_factor();
        let win_width = (WINDOW_WIDTH * scale) as i32;
        let top_offset = (36.0 * scale) as i32;
        let x = monitor_pos.x + ((monitor_size.width as i32) - win_width) / 2;
        let y = monitor_pos.y + top_offset;
        let _ = window.set_position(PhysicalPosition::new(x.max(0), y.max(0)));
    }
}

fn sync_window(app: &tauri::AppHandle, store: &SessionStore, force_show: bool) {
    let Some(window) = app.get_webview_window("overlay") else {
        return;
    };

    let sessions = store.list();
    let mode = store.mode();
    let visible = force_show || mode.should_show(&sessions);

    if visible {
        let height = if mode.is_compact(&sessions) {
            COMPACT_HEIGHT
        } else {
            EXPANDED_HEIGHT
        };
        let _ = window.set_size(Size::Logical(LogicalSize::new(WINDOW_WIDTH, height)));
        position_top_center(&window);
        let _ = window.show();
        let _ = window.set_always_on_top(true);
        position_top_center(&window);
    } else {
        let _ = window.hide();
    }
}

#[tauri::command]
fn get_sessions(store: State<'_, SessionStore>) -> Vec<SessionSnapshot> {
    store.list()
}

#[tauri::command]
fn get_mode(store: State<'_, SessionStore>) -> OverlayMode {
    store.mode()
}

#[tauri::command]
fn set_mode(
    mode: OverlayMode,
    store: State<'_, SessionStore>,
    app: tauri::AppHandle,
) -> OverlayMode {
    let updated = store.set_mode(mode);
    let _ = app.emit(MODE_EVENT, updated);
    // Keep window briefly visible when switching modes interactively;
    // it will hide automatically once sessions are dismissed or via hide button.
    let sessions = store.list();
    if let Some(window) = app.get_webview_window("overlay") {
        let height = if updated.is_compact(&sessions) {
            COMPACT_HEIGHT
        } else {
            EXPANDED_HEIGHT
        };
        let _ = window.set_size(Size::Logical(LogicalSize::new(WINDOW_WIDTH, height)));
    }
    updated
}

#[tauri::command]
fn set_expanded(expanded: bool, app: tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("overlay") {
        let height = if expanded {
            EXPANDED_HEIGHT
        } else {
            COMPACT_HEIGHT
        };
        let _ = window.set_size(Size::Logical(LogicalSize::new(WINDOW_WIDTH, height)));
    }
}

#[tauri::command]
fn set_window_height(mode: String, app: tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("overlay") {
        let height = match mode.as_str() {
            "customizer" => CUSTOMIZER_HEIGHT,
            "expanded" => EXPANDED_HEIGHT,
            _ => COMPACT_HEIGHT,
        };
        let _ = window.set_size(Size::Logical(LogicalSize::new(WINDOW_WIDTH, height)));
    }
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
) -> Result<CustomMediaMap, String> {
    media::save_custom_media(&state, &ext, &bytes)
}

#[tauri::command]
fn clear_custom_media(state: String) -> Result<CustomMediaMap, String> {
    media::clear_custom_media(&state)
}

#[tauri::command]
fn hide_overlay(app: tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("overlay") {
        let _ = window.hide();
    }
}

#[tauri::command]
fn dismiss_session(
    session_id: String,
    store: State<'_, SessionStore>,
    app: tauri::AppHandle,
) -> Vec<SessionSnapshot> {
    store.dismiss(&session_id);
    let sessions = store.list();
    let _ = app.emit(SESSIONS_EVENT, &sessions);
    sync_window(&app, &store, false);
    sessions
}

#[tauri::command]
fn clear_done(store: State<'_, SessionStore>, app: tauri::AppHandle) -> Vec<SessionSnapshot> {
    store.clear_done();
    let sessions = store.list();
    let _ = app.emit(SESSIONS_EVENT, &sessions);
    sync_window(&app, &store, false);
    sessions
}

pub fn run() {
    let store = SessionStore::new();
    let port = resolve_port();

    tauri::Builder::default()
        .manage(store.clone())
        .setup(move |app| {
            if let Some(window) = app.get_webview_window("overlay") {
                position_top_center(&window);
                let _ = window.set_always_on_top(true);
            }

            let app_handle = app.handle().clone();
            let store_for_change = store.clone();
            let on_change = Arc::new(move |sessions: Vec<SessionSnapshot>| {
                let _ = app_handle.emit(SESSIONS_EVENT, &sessions);
                sync_window(&app_handle, &store_for_change, false);
            });

            let app_for_show = app.handle().clone();
            let store_for_show = store.clone();
            let on_show = Arc::new(move || {
                sync_window(&app_for_show, &store_for_show, true);
            });

            match server::spawn_http_server(port, store.clone(), on_change, on_show) {
                Ok(()) => {
                    println!(
                        "[agentbell] Overlay active (mode: smart) — listening on http://127.0.0.1:{port}"
                    );
                }
                Err(err) => {
                    eprintln!("[agentbell] {err}");
                }
            }

            // Show compact pill briefly on startup so the user sees AgentBell is alive,
            // then tuck away automatically if still idle in Smart / NotifyOnly mode.
            let startup_app = app.handle().clone();
            let startup_store = store.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(2500));
                sync_window(&startup_app, &startup_store, false);
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_sessions,
            get_mode,
            set_mode,
            set_expanded,
            set_window_height,
            get_custom_media,
            save_custom_media,
            clear_custom_media,
            hide_overlay,
            dismiss_session,
            clear_done
        ])
        .run(tauri::generate_context!())
        .expect("error while running AgentBell overlay");
}
