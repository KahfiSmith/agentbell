mod server;
mod store;

use agentbell_protocol::{resolve_port, SessionSnapshot};
use std::sync::Arc;
use store::SessionStore;
use tauri::{Emitter, Manager, PhysicalPosition, State};

const SESSIONS_EVENT: &str = "agentbell://sessions";

#[tauri::command]
fn get_sessions(store: State<'_, SessionStore>) -> Vec<SessionSnapshot> {
    store.list()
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
    sessions
}

#[tauri::command]
fn clear_done(store: State<'_, SessionStore>, app: tauri::AppHandle) -> Vec<SessionSnapshot> {
    store.clear_done();
    let sessions = store.list();
    let _ = app.emit(SESSIONS_EVENT, &sessions);
    sessions
}

fn position_top_right(window: &tauri::WebviewWindow) {
    if let Ok(Some(monitor)) = window.current_monitor() {
        let monitor_size = monitor.size();
        let monitor_pos = monitor.position();
        let win_width = 360i32;
        let margin = 20i32;
        let x = monitor_pos.x + (monitor_size.width as i32) - win_width - margin;
        let y = monitor_pos.y + margin + 28;
        let _ = window.set_position(PhysicalPosition::new(x.max(0), y.max(0)));
    }
}

pub fn run() {
    let store = SessionStore::new();
    let port = resolve_port();

    tauri::Builder::default()
        .manage(store.clone())
        .setup(move |app| {
            if let Some(window) = app.get_webview_window("overlay") {
                position_top_right(&window);
            }

            let app_handle = app.handle().clone();
            let on_change = Arc::new(move |sessions: Vec<SessionSnapshot>| {
                let _ = app_handle.emit(SESSIONS_EVENT, &sessions);
            });

            if let Err(err) = server::spawn_http_server(port, store.clone(), on_change) {
                eprintln!("[agentbell] {err}");
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_sessions,
            dismiss_session,
            clear_done
        ])
        .run(tauri::generate_context!())
        .expect("error while running AgentBell overlay");
}
