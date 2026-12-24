use agentbell_protocol::AppSettings;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone)]
pub struct SettingsStore {
    inner: Arc<Mutex<AppSettings>>,
    path: Result<PathBuf, String>,
}

impl SettingsStore {
    pub fn load_or_default() -> Self {
        let path = settings_path();
        let loaded = path
            .as_ref()
            .ok()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|raw| serde_json::from_str::<AppSettings>(&raw).ok())
            .filter(|settings| settings.validate().is_ok())
            .unwrap_or_default();
        Self {
            inner: Arc::new(Mutex::new(loaded)),
            path,
        }
    }

    pub fn get(&self) -> AppSettings {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn update(&self, next: AppSettings) -> Result<AppSettings, String> {
        next.validate().map_err(str::to_string)?;
        let path = self.path.as_ref().map_err(Clone::clone)?;
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        persist_settings(path, &next)?;
        *guard = next.clone();
        Ok(next)
    }
}

fn persist_settings(path: &PathBuf, next: &AppSettings) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("create settings dir {}: {e}", parent.display()))?;
    }
    let json =
        serde_json::to_string_pretty(next).map_err(|e| format!("serialize settings: {e}"))?;
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let temp_path = path.with_extension(format!("json.{}.{}.tmp", std::process::id(), sequence));
    let result = (|| -> Result<(), String> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)
            .map_err(|e| format!("create temporary settings file: {e}"))?;
        file.write_all(format!("{json}\n").as_bytes())
            .and_then(|_| file.sync_all())
            .map_err(|e| format!("write temporary settings file: {e}"))?;
        drop(file);
        fs::rename(&temp_path, path)
            .map_err(|e| format!("replace settings {}: {e}", path.display()))
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }
    result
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_write_preserves_in_memory_settings() {
        let base = std::env::temp_dir().join(format!(
            "agentbell-settings-test-{}-{}",
            std::process::id(),
            TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::write(&base, b"blocking parent").unwrap();
        let store = SettingsStore {
            inner: Arc::new(Mutex::new(AppSettings::default())),
            path: Ok(base.join("settings.json")),
        };
        let changed = AppSettings {
            muted: true,
            ..AppSettings::default()
        };
        assert!(store.update(changed).is_err());
        assert_eq!(store.get(), AppSettings::default());
        fs::remove_file(base).unwrap();
    }

    #[test]
    fn successful_write_updates_disk_and_memory() {
        let base = std::env::temp_dir().join(format!(
            "agentbell-settings-test-{}-{}",
            std::process::id(),
            TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        let path = base.join("settings.json");
        let store = SettingsStore {
            inner: Arc::new(Mutex::new(AppSettings::default())),
            path: Ok(path.clone()),
        };
        let changed = AppSettings {
            theme: "minimal".into(),
            muted: true,
            ..AppSettings::default()
        };
        assert_eq!(store.update(changed.clone()).unwrap(), changed);
        assert_eq!(store.get(), changed);
        let saved: AppSettings = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(saved, changed);
        fs::remove_dir_all(base).unwrap();
    }
}
