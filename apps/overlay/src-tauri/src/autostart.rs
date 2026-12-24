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

#[cfg(target_os = "macos")]
fn autostart_file_path() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "could not determine HOME directory".to_string())?;
    Ok(home
        .join("Library")
        .join("LaunchAgents")
        .join("dev.agentbell.overlay.plist"))
}

#[cfg(target_os = "windows")]
fn autostart_file_path() -> Result<PathBuf, String> {
    let appdata = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| "could not determine APPDATA directory".to_string())?;
    Ok(appdata
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs")
        .join("Startup")
        .join("AgentBell.vbs"))
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
fn autostart_file_path() -> Result<PathBuf, String> {
    Err("autostart is not supported on this platform".to_string())
}

fn resolve_overlay_binary() -> Result<PathBuf, String> {
    #[cfg(target_os = "linux")]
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

#[cfg(any(target_os = "linux", test))]
fn render_linux_desktop_entry(exe_path: &Path) -> String {
    let escaped = exe_path.display().to_string().replace('"', "\\\"");
    format!(
        "[Desktop Entry]\n\
Type=Application\n\
Version=1.0\n\
Name=AgentBell\n\
Comment=Animated desktop notification companion for terminal AI agents\n\
Exec=env GDK_BACKEND=x11 WEBKIT_DISABLE_COMPOSITING_MODE=1 \"{escaped}\"\n\
Icon=agentbell\n\
Terminal=false\n\
X-GNOME-Autostart-enabled=true\n"
    )
}

#[cfg(any(target_os = "macos", test))]
fn render_macos_plist(exe_path: &Path) -> String {
    let escaped = exe_path
        .display()
        .to_string()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
<plist version=\"1.0\">\n\
<dict>\n\
  <key>Label</key>\n\
  <string>dev.agentbell.overlay</string>\n\
  <key>ProgramArguments</key>\n\
  <array>\n\
    <string>{escaped}</string>\n\
  </array>\n\
  <key>RunAtLoad</key>\n\
  <true/>\n\
  <key>KeepAlive</key>\n\
  <false/>\n\
</dict>\n\
</plist>\n"
    )
}

#[cfg(any(target_os = "windows", test))]
fn render_windows_vbs(exe_path: &Path) -> String {
    let escaped = exe_path.display().to_string().replace('"', "\"\"");
    format!("CreateObject(\"WScript.Shell\").Run \"\"\"{escaped}\"\"\", 0, False\r\n")
}

fn render_platform_autostart(exe_path: &Path) -> Result<String, String> {
    #[cfg(target_os = "linux")]
    {
        Ok(render_linux_desktop_entry(exe_path))
    }
    #[cfg(target_os = "macos")]
    {
        Ok(render_macos_plist(exe_path))
    }
    #[cfg(target_os = "windows")]
    {
        Ok(render_windows_vbs(exe_path))
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = exe_path;
        Err("autostart is not supported on this platform".to_string())
    }
}

pub fn is_enabled() -> bool {
    autostart_file_path().map(|p| p.is_file()).unwrap_or(false)
}

pub fn set_enabled(enabled: bool) -> Result<bool, String> {
    let path = autostart_file_path()?;
    if enabled {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        let exe = resolve_overlay_binary()?;
        let content = render_platform_autostart(&exe)?;
        fs::write(&path, content).map_err(|e| format!("write {}: {e}", path.display()))?;
        Ok(true)
    } else {
        if path.exists() {
            fs::remove_file(&path).map_err(|e| format!("remove {}: {e}", path.display()))?;
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_valid_linux_desktop_entry_with_spaces() {
        let entry =
            render_linux_desktop_entry(Path::new("/home/user/My Projects/agentbell-overlay"));
        assert!(entry.contains("[Desktop Entry]"));
        assert!(entry.contains("X-GNOME-Autostart-enabled=true"));
        assert!(entry.contains("Icon=agentbell\n"));
        assert!(entry.contains("\"/home/user/My Projects/agentbell-overlay\""));
    }

    #[test]
    fn renders_valid_macos_launch_agent_plist() {
        let plist = render_macos_plist(Path::new("/Applications/AgentBell & Co/agentbell-overlay"));
        assert!(plist.contains("<string>dev.agentbell.overlay</string>"));
        assert!(plist.contains("<key>RunAtLoad</key>"));
        assert!(plist.contains("/Applications/AgentBell &amp; Co/agentbell-overlay"));
    }

    #[test]
    fn renders_valid_windows_silent_vbs_launcher() {
        let vbs = render_windows_vbs(Path::new(
            r"C:\Program Files\AgentBell\agentbell-overlay.exe",
        ));
        assert!(vbs.contains("WScript.Shell"));
        assert!(vbs.contains(r"C:\Program Files\AgentBell\agentbell-overlay.exe"));
        assert!(vbs.ends_with(", 0, False\r\n"));
    }
}
