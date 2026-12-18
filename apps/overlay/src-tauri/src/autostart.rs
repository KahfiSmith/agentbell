use std::fs;
use std::path::{Path, PathBuf};

#[cfg(target_os = "linux")]
fn autostart_file_path() -> Result<PathBuf, String> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .ok_or_else(|| "could not determine XDG config directory".to_string())?;
    Ok(base.join("autostart").join("agentbell.desktop"))
}

#[cfg(target_os = "linux")]
fn resolve_overlay_binary() -> Result<PathBuf, String> {
    if let Some(home) = std::env::var_os("HOME") {
        let installed = PathBuf::from(home)
            .join(".local")
            .join("bin")
            .join("agentbell-overlay");
        if installed.is_file() {
            return Ok(installed);
        }
    }
    std::env::current_exe().map_err(|e| format!("resolve current executable: {e}"))
}

#[cfg(target_os = "linux")]
fn render_desktop_entry(exe_path: &Path) -> String {
    let escaped = exe_path.display().to_string().replace('"', "\\\"");
    format!(
        "[Desktop Entry]\n\
Type=Application\n\
Version=1.0\n\
Name=AgentBell\n\
Comment=Animated desktop notification companion for terminal AI agents\n\
Exec=env GDK_BACKEND=x11 WEBKIT_DISABLE_COMPOSITING_MODE=1 \"{escaped}\"\n\
Terminal=false\n\
X-GNOME-Autostart-enabled=true\n"
    )
}

#[cfg(target_os = "linux")]
pub fn is_enabled() -> bool {
    autostart_file_path()
        .map(|p| p.is_file())
        .unwrap_or(false)
}

#[cfg(target_os = "linux")]
pub fn set_enabled(enabled: bool) -> Result<bool, String> {
    let path = autostart_file_path()?;
    if enabled {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        let exe = resolve_overlay_binary()?;
        let content = render_desktop_entry(&exe);
        fs::write(&path, content)
            .map_err(|e| format!("write {}: {e}", path.display()))?;
        Ok(true)
    } else {
        if path.exists() {
            fs::remove_file(&path)
                .map_err(|e| format!("remove {}: {e}", path.display()))?;
        }
        Ok(false)
    }
}

#[cfg(not(target_os = "linux"))]
pub fn is_enabled() -> bool {
    false
}

#[cfg(not(target_os = "linux"))]
pub fn set_enabled(_enabled: bool) -> Result<bool, String> {
    Err("autostart toggle is currently implemented for Linux; macOS/Windows support coming soon".to_string())
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn renders_valid_xdg_desktop_entry_with_spaces() {
        let entry = render_desktop_entry(Path::new("/home/user/My Projects/agentbell-overlay"));
        assert!(entry.contains("[Desktop Entry]"));
        assert!(entry.contains("X-GNOME-Autostart-enabled=true"));
        assert!(entry.contains("\"/home/user/My Projects/agentbell-overlay\""));
    }
}
