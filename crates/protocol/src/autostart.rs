use std::path::PathBuf;

#[cfg(target_os = "linux")]
pub fn autostart_file_path() -> Result<PathBuf, String> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .ok_or_else(|| "could not determine XDG config directory".to_string())?;
    Ok(base.join("autostart").join("agentbell.desktop"))
}

#[cfg(target_os = "macos")]
pub fn autostart_file_path() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "could not determine HOME directory".to_string())?;
    Ok(home
        .join("Library")
        .join("LaunchAgents")
        .join("dev.agentbell.overlay.plist"))
}

#[cfg(target_os = "windows")]
pub fn autostart_file_path() -> Result<PathBuf, String> {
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
pub fn autostart_file_path() -> Result<PathBuf, String> {
    Err("autostart is not supported on this platform".to_string())
}
