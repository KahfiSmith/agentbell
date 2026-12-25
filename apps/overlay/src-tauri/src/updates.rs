//! Settings access to the installed AgentBell CLI updater.

use agentbell_protocol::UpdateCheck;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, State, WebviewWindow};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone)]
pub(crate) struct DesktopUpdates {
    cli: Option<PathBuf>,
    available: Arc<Mutex<Option<String>>>,
}

impl DesktopUpdates {
    pub(crate) fn new() -> Self {
        let name = if cfg!(windows) {
            "agentbell.exe"
        } else {
            "agentbell"
        };
        Self {
            cli: std::env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(|dir| dir.join(name))),
            available: Arc::new(Mutex::new(None)),
        }
    }

    fn command(&self) -> Result<Command, String> {
        let cli = self
            .cli
            .as_ref()
            .filter(|path| {
                path.symlink_metadata()
                    .is_ok_and(|metadata| metadata.is_file())
            })
            .ok_or_else(|| "The AgentBell updater is missing. Reinstall AgentBell.".to_string())?;
        let mut command = Command::new(cli);
        command.stdin(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        Ok(command)
    }

    fn run(&self, args: &[&str]) -> Result<Vec<u8>, String> {
        let output = self
            .command()?
            .args(args)
            .output()
            .map_err(|err| format!("Could not start the updater: {err}"))?;
        if output.status.success() {
            return Ok(output.stdout);
        }
        let error = String::from_utf8_lossy(&output.stderr);
        let detail: String = error.trim().chars().take(360).collect();
        Err(if detail.is_empty() {
            "The updater exited before finishing.".into()
        } else {
            detail
        })
    }
}

fn require_settings(window: &WebviewWindow) -> Result<(), String> {
    if window.label() == "settings" {
        Ok(())
    } else {
        Err("Open AgentBell Settings to manage updates.".into())
    }
}

#[tauri::command]
pub(crate) fn get_app_version(window: WebviewWindow) -> Result<&'static str, String> {
    require_settings(&window)?;
    Ok(VERSION)
}

#[tauri::command]
pub(crate) async fn check_for_update(
    window: WebviewWindow,
    updates: State<'_, DesktopUpdates>,
) -> Result<UpdateCheck, String> {
    require_settings(&window)?;
    let updates = updates.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut available = updates
            .available
            .try_lock()
            .map_err(|_| "An update operation is already running.")?;
        *available = None;
        let output = updates.run(&["update", "--check", "--desktop"])?;
        let check: UpdateCheck = serde_json::from_slice(&output)
            .map_err(|_| "The installed CLI did not return update information.")?;
        if check.current != VERSION {
            return Err("The installed CLI and open overlay use different versions. Quit and reopen AgentBell, then check again.".into());
        }
        *available = check.available.then(|| check.latest.clone());
        Ok(check)
    })
    .await
    .map_err(|err| format!("The update check was interrupted: {err}"))?
}

#[tauri::command]
pub(crate) async fn install_update(
    window: WebviewWindow,
    updates: State<'_, DesktopUpdates>,
    app: AppHandle,
) -> Result<(), String> {
    require_settings(&window)?;
    let updates = updates.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let available = updates
            .available
            .try_lock()
            .map_err(|_| "An update operation is already running.")?;
        let version = available
            .as_deref()
            .ok_or("Check for an update before installing.")?;
        updates.run(&["update", "--desktop", "--yes", "--expect-version", version])?;
        updates
            .command()?
            .arg("relaunch-overlay")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|err| {
                format!("Update installed. Quit and reopen AgentBell to finish: {err}")
            })?;
        // The newly installed CLI waits for the old overlay's port to close.
        app.exit(0);
        Ok(())
    })
    .await
    .map_err(|err| format!("The update was interrupted: {err}"))?
}
