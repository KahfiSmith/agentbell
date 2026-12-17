use agentbell_protocol::AppSettings;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct SettingsStore {
    inner: Arc<Mutex<AppSettings>>,
}

impl SettingsStore {
    pub fn load_or_default() -> Self {
        let loaded = settings_path()
            .ok()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|raw| serde_json::from_str::<AppSettings>(&raw).ok())
            .unwrap_or_default();
        Self {
            inner: Arc::new(Mutex::new(loaded)),
        }
    }

    pub fn get(&self) -> AppSettings {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn update(&self, next: AppSettings) -> Result<AppSettings, String> {
        {
            let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            *guard = next.clone();
        }
        if let Ok(path) = settings_path() {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("create settings dir {}: {e}", parent.display()))?;
            }
            let json = serde_json::to_string_pretty(&next)
                .map_err(|e| format!("serialize settings: {e}"))?;
            fs::write(&path, format!("{json}\n"))
                .map_err(|e| format!("write settings {}: {e}", path.display()))?;
        }
        Ok(next)
    }
}

fn settings_path() -> Result<PathBuf, String> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(|h| PathBuf::from(h).join(".config"))
        })
        .ok_or_else(|| "could not determine config directory".to_string())?;
    Ok(base.join("agentbell").join("settings.json"))
}
