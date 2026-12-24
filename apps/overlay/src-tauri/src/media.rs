use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

static MEDIA_WRITE: Mutex<()> = Mutex::new(());

const MAX_MEDIA_BYTES: usize = 5 * 1024 * 1024; // 5 MB per custom GIF/image
const ALLOWED_STATES: &[&str] = &["idle", "running", "needs_input", "done", "error"];
const ALLOWED_EXTS: &[(&str, &str)] = &[
    ("gif", "image/gif"),
    ("webp", "image/webp"),
    ("png", "image/png"),
    ("apng", "image/apng"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomMediaMap {
    pub dir: String,
    pub slots: HashMap<String, String>,
}

pub fn custom_media_dir() -> Result<PathBuf, String> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(|h| PathBuf::from(h).join(".config"))
        })
        .ok_or_else(|| "could not determine config directory".to_string())?;
    Ok(base.join("agentbell").join("custom"))
}

pub fn load_custom_media() -> Result<CustomMediaMap, String> {
    let dir = custom_media_dir()?;
    let mut slots = HashMap::new();

    if dir.exists() {
        for &state in ALLOWED_STATES {
            if let Some((path, mime)) = find_slot_file(&dir, state) {
                if let Ok(bytes) = fs::read(&path) {
                    if bytes.len() <= MAX_MEDIA_BYTES {
                        let encoded = base64_encode(&bytes);
                        slots.insert(state.to_string(), format!("data:{mime};base64,{encoded}"));
                    }
                }
            }
        }
    }

    Ok(CustomMediaMap {
        dir: dir.display().to_string(),
        slots,
    })
}

pub fn save_custom_media(state: &str, ext: &str, bytes: &[u8]) -> Result<CustomMediaMap, String> {
    if !ALLOWED_STATES.contains(&state) {
        return Err(format!("invalid state slot: {state}"));
    }
    let ext_lower = ext.trim().trim_start_matches('.').to_ascii_lowercase();
    if !ALLOWED_EXTS.iter().any(|(e, _)| *e == ext_lower) {
        return Err(format!(
            "unsupported format '{ext_lower}' (use gif, webp, png, apng, or jpg)"
        ));
    }
    if bytes.is_empty() || bytes.len() > MAX_MEDIA_BYTES {
        return Err("image must be between 1 byte and 5 MB".to_string());
    }

    let dir = custom_media_dir()?;
    fs::create_dir_all(&dir).map_err(|e| format!("create {}: {e}", dir.display()))?;

    let _guard = MEDIA_WRITE.lock().unwrap_or_else(|e| e.into_inner());
    replace_slot(&dir, state, &ext_lower, bytes)?;
    load_custom_media()
}

fn replace_slot(dir: &Path, state: &str, ext: &str, bytes: &[u8]) -> Result<(), String> {
    let target = dir.join(format!("{state}.{ext}"));
    crate::atomic_file::replace(&target, bytes)?;

    for (old_ext, _) in ALLOWED_EXTS {
        if *old_ext != ext {
            let old = dir.join(format!("{state}.{old_ext}"));
            if let Err(err) = fs::remove_file(&old) {
                if err.kind() != std::io::ErrorKind::NotFound {
                    return Err(format!(
                        "new image saved, but could not remove {}: {err}",
                        old.display()
                    ));
                }
            }
        }
    }
    Ok(())
}

pub fn clear_custom_media(state: &str) -> Result<CustomMediaMap, String> {
    if !ALLOWED_STATES.contains(&state) {
        return Err(format!("invalid state slot: {state}"));
    }
    let dir = custom_media_dir()?;
    let _guard = MEDIA_WRITE.lock().unwrap_or_else(|e| e.into_inner());
    if dir.exists() {
        for (ext, _) in ALLOWED_EXTS {
            let candidate = dir.join(format!("{state}.{ext}"));
            if candidate.exists() {
                let _ = fs::remove_file(&candidate);
            }
        }
    }
    load_custom_media()
}

fn find_slot_file(dir: &Path, state: &str) -> Option<(PathBuf, &'static str)> {
    for (ext, mime) in ALLOWED_EXTS {
        let candidate = dir.join(format!("{state}.{ext}"));
        if candidate.is_file() {
            return Some((candidate, *mime));
        }
    }
    None
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_base64_correctly() {
        assert_eq!(base64_encode(b"hello"), "aGVsbG8=");
        assert_eq!(base64_encode(b"hi"), "aGk=");
        assert_eq!(base64_encode(b"abc"), "YWJj");
    }

    #[test]
    fn rejects_invalid_slot_or_extension() {
        assert!(save_custom_media("unknown", "gif", b"123").is_err());
        assert!(save_custom_media("done", "exe", b"123").is_err());
        assert!(save_custom_media("done", "gif", b"").is_err());
    }

    #[test]
    fn failed_replacement_preserves_old_image() {
        let dir = std::env::temp_dir().join(format!("agentbell-media-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let previous = dir.join("done.gif");
        let target = dir.join("done.png");
        fs::write(&previous, b"previous").unwrap();
        fs::create_dir(&target).unwrap();

        assert!(replace_slot(&dir, "done", "png", b"new").is_err());
        assert_eq!(fs::read(&previous).unwrap(), b"previous");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);

        fs::remove_dir(&target).unwrap();
        replace_slot(&dir, "done", "png", b"new").unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"new");
        assert!(!previous.exists());

        replace_slot(&dir, "done", "png", b"replacement").unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"replacement");
        fs::remove_dir_all(&dir).unwrap();
    }
}
