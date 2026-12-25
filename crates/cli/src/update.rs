use agentbell_protocol::UpdateCheck;
use serde::Deserialize;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const DEFAULT_REPO: &str = "KahfiSmith/agentbell";
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

pub struct UpdateOptions {
    pub check_only: bool,
    pub yes: bool,
    pub desktop: bool,
    pub expect_version: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ReleaseInfo {
    tag_name: String,
    #[serde(default)]
    assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Deserialize)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Debug, PartialEq, Eq)]
struct MatchedAssets {
    archive_name: String,
    archive_url: String,
    checksums_url: String,
}

fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().trim_start_matches('v').trim_start_matches('V');
    let core = trimmed.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

fn is_newer_version(latest: &str, current: &str) -> bool {
    match (parse_semver(latest), parse_semver(current)) {
        (Some(l), Some(c)) => l > c,
        _ => latest.trim().trim_start_matches('v') != current.trim().trim_start_matches('v'),
    }
}

fn platform_asset_target() -> Result<(&'static str, &'static str), String> {
    if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Ok(("linux-x86_64", "tar.gz"))
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Ok(("macos-arm64", "tar.gz"))
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        Ok(("macos-x86_64", "tar.gz"))
    } else if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        Ok(("windows-x86_64", "zip"))
    } else {
        Err(format!(
            "automatic updates are not published for {}-{} yet; build from source instead",
            std::env::consts::OS,
            std::env::consts::ARCH
        ))
    }
}

fn find_release_assets(
    release: &ReleaseInfo,
    target: &str,
    ext: &str,
) -> Result<MatchedAssets, String> {
    let expected_name = format!("agentbell-{}-{target}.{ext}", release.tag_name);
    let archive = release
        .assets
        .iter()
        .find(|a| a.name == expected_name)
        .ok_or_else(|| {
            format!(
                "release {} is missing asset {expected_name}",
                release.tag_name
            )
        })?;
    let checksums = release
        .assets
        .iter()
        .find(|a| a.name == "SHA256SUMS.txt")
        .ok_or_else(|| format!("release {} is missing SHA256SUMS.txt", release.tag_name))?;

    Ok(MatchedAssets {
        archive_name: archive.name.clone(),
        archive_url: archive.browser_download_url.clone(),
        checksums_url: checksums.browser_download_url.clone(),
    })
}

fn extract_checksum(checksums_text: &str, asset_name: &str) -> Option<String> {
    for line in checksums_text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut iter = trimmed.splitn(2, |c: char| c.is_whitespace());
        let hash = iter.next()?.trim();
        let raw_name = iter.next()?.trim().trim_start_matches('*');
        let file_name = raw_name.rsplit(['/', '\\']).next().unwrap_or(raw_name);
        if file_name == asset_name
            && hash.len() == 64
            && hash.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn curl_fetch_string(url: &str) -> Result<String, String> {
    let user_agent = format!("agentbell-cli/{CURRENT_VERSION}");
    let output = Command::new("curl")
        .args([
            "-fsSL",
            "--connect-timeout",
            "10",
            "--max-time",
            "30",
            "-H",
            "Accept: application/vnd.github+json",
            "-A",
            &user_agent,
            url,
        ])
        .output()
        .map_err(|e| format!("failed to run curl (is curl installed?): {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("request to {url} failed: {}", stderr.trim()));
    }
    String::from_utf8(output.stdout).map_err(|e| format!("invalid UTF-8 response: {e}"))
}

fn curl_download_file(url: &str, dst: &Path) -> Result<(), String> {
    let user_agent = format!("agentbell-cli/{CURRENT_VERSION}");
    let status = Command::new("curl")
        .args([
            "-fsSL",
            "--connect-timeout",
            "10",
            "--max-time",
            "180",
            "-A",
            &user_agent,
            "-o",
        ])
        .arg(dst)
        .arg(url)
        .status()
        .map_err(|e| format!("failed to run curl (is curl installed?): {e}"))?;

    if !status.success() {
        return Err(format!("failed to download {url}"));
    }
    Ok(())
}

fn compute_sha256(path: &Path) -> Result<String, String> {
    #[cfg(target_os = "windows")]
    {
        let script = format!(
            "(Get-FileHash -Algorithm SHA256 -LiteralPath '{}').Hash",
            path.display().to_string().replace('\'', "''")
        );
        let output = Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .output()
            .map_err(|e| format!("failed to run powershell for SHA-256 check: {e}"))?;
        if !output.status.success() {
            return Err("SHA-256 calculation failed".to_string());
        }
        let hash = String::from_utf8_lossy(&output.stdout)
            .trim()
            .to_ascii_lowercase();
        if hash.len() != 64 {
            return Err(format!("unexpected SHA-256 output: {hash}"));
        }
        Ok(hash)
    }

    #[cfg(not(target_os = "windows"))]
    {
        let candidates: &[(&str, &[&str])] = if cfg!(target_os = "macos") {
            &[("shasum", &["-a", "256"]), ("sha256sum", &[])]
        } else {
            &[("sha256sum", &[]), ("shasum", &["-a", "256"])]
        };

        for (bin, args) in candidates {
            if let Ok(output) = Command::new(bin).args(*args).arg(path).output() {
                if output.status.success() {
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    if let Some(hash) = stdout.split_whitespace().next() {
                        if hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
                            return Ok(hash.to_ascii_lowercase());
                        }
                    }
                }
            }
        }
        Err("could not find sha256sum or shasum to verify download checksum".to_string())
    }
}

fn extract_archive(archive: &Path, dst_dir: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let script = format!(
            "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
            archive.display().to_string().replace('\'', "''"),
            dst_dir.display().to_string().replace('\'', "''")
        );
        let status = Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .status()
            .map_err(|e| format!("failed to run powershell Expand-Archive: {e}"))?;
        if !status.success() {
            return Err("failed to extract zip archive".to_string());
        }
        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    {
        let status = Command::new("tar")
            .arg("-xzf")
            .arg(archive)
            .arg("-C")
            .arg(dst_dir)
            .status()
            .map_err(|e| format!("failed to run tar: {e}"))?;
        if !status.success() {
            return Err("failed to extract tar.gz archive".to_string());
        }
        Ok(())
    }
}

fn find_file_recursive(dir: &Path, target_name: &str) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() && path.file_name().and_then(|n| n.to_str()) == Some(target_name) {
            return Some(path);
        }
        if path.is_dir() {
            if let Some(found) = find_file_recursive(&path, target_name) {
                return Some(found);
            }
        }
    }
    None
}

fn install_dir_for_self() -> Result<PathBuf, String> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            return Ok(parent.to_path_buf());
        }
    }
    #[cfg(target_os = "windows")]
    {
        let local_app_data = std::env::var_os("LOCALAPPDATA")
            .ok_or_else(|| "could not determine LOCALAPPDATA directory".to_string())?;
        Ok(PathBuf::from(local_app_data).join("agentbell").join("bin"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let home = std::env::var_os("HOME")
            .ok_or_else(|| "could not determine HOME directory".to_string())?;
        Ok(PathBuf::from(home).join(".local").join("bin"))
    }
}

fn replace_binary(src: &Path, dst: &Path) -> Result<(), String> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("create install directory {}: {e}", parent.display()))?;
    }

    #[cfg(target_os = "windows")]
    {
        let backup = dst.with_extension("exe.old");
        let _ = fs::remove_file(&backup);
        if dst.exists() {
            fs::rename(dst, &backup)
                .map_err(|e| format!("rename existing {}: {e}", dst.display()))?;
        }
        if let Err(err) = fs::copy(src, dst) {
            let _ = fs::rename(&backup, dst);
            return Err(format!("copy new binary to {}: {err}", dst.display()));
        }
        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    {
        use std::os::unix::fs::PermissionsExt;
        let tmp_dst = dst.with_extension("tmp");
        fs::copy(src, &tmp_dst).map_err(|e| format!("copy to {}: {e}", tmp_dst.display()))?;
        let mut perms = fs::metadata(&tmp_dst)
            .map_err(|e| format!("stat {}: {e}", tmp_dst.display()))?
            .permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&tmp_dst, perms)
            .map_err(|e| format!("chmod {}: {e}", tmp_dst.display()))?;
        fs::rename(&tmp_dst, dst).map_err(|e| format!("replace {}: {e}", dst.display()))?;
        Ok(())
    }
}

fn confirm_update(current: &str, latest: &str, install_dir: &Path) -> bool {
    print!(
        "Update AgentBell from v{current} to {latest} in {}? [y/N]: ",
        install_dir.display()
    );
    let _ = io::stdout().flush();
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        return false;
    }
    matches!(input.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}

fn make_temp_dir() -> Result<PathBuf, String> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("agentbell-update-{stamp}"));
    fs::create_dir_all(&dir).map_err(|e| format!("create temp dir {}: {e}", dir.display()))?;
    Ok(dir)
}

#[cfg(target_os = "linux")]
fn restart_overlay(overlay_dst: &Path, release_tag: &str) -> Result<bool, String> {
    use std::ffi::OsString;
    use std::process::Stdio;
    use std::thread;
    use std::time::{Duration, Instant};

    let executable =
        fs::canonicalize(overlay_dst).map_err(|e| format!("resolve installed overlay: {e}"))?;
    let mut previous = OsString::from(executable.as_os_str());
    previous.push(" (deleted)");
    let mut restarted = false;
    for entry in fs::read_dir("/proc")
        .map_err(|e| format!("list running processes: {e}"))?
        .flatten()
    {
        let pid = entry.file_name();
        if pid
            .to_str()
            .and_then(|name| name.parse::<u32>().ok())
            .is_none()
        {
            continue;
        }
        let link = entry.path().join("exe");
        let Ok(running) = fs::read_link(&link) else {
            continue;
        };
        if running != executable && running.as_os_str() != previous {
            continue;
        }
        restarted = true;
        Command::new("kill")
            .arg(&pid)
            .stderr(Stdio::null())
            .status()
            .map_err(|e| format!("signal previous overlay: {e}"))?;
        let deadline = Instant::now() + Duration::from_secs(2);
        while fs::read_link(&link).is_ok_and(|path| path == running) {
            if Instant::now() >= deadline {
                return Err("the previous overlay did not stop".into());
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
    if !restarted {
        return Ok(false);
    }

    let mut child = Command::new(overlay_dst)
        .env("GDK_BACKEND", "x11")
        .env("WEBKIT_DISABLE_COMPOSITING_MODE", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("start the new overlay: {e}"))?;
    let deadline = Instant::now() + Duration::from_secs(3);
    let port = agentbell_protocol::resolve_port();
    let expected = parse_semver(release_tag);
    loop {
        let health = crate::client::health(port).ok();
        if let Some(status) = child
            .try_wait()
            .map_err(|e| format!("check the new overlay: {e}"))?
        {
            return Err(format!("the new overlay exited with {status}"));
        }
        if health.is_some_and(|info| expected.is_some() && parse_semver(&info.version) == expected)
        {
            return Ok(true);
        }
        if Instant::now() >= deadline {
            return Err("the new overlay did not report the installed version".into());
        }
        thread::sleep(Duration::from_millis(100));
    }
}

pub fn relaunch_overlay(port: u16) -> Result<(), String> {
    use std::net::{SocketAddr, TcpStream};
    use std::process::Stdio;
    use std::thread;
    use std::time::{Duration, Instant};

    let path = install_dir_for_self()?.join(if cfg!(windows) {
        "agentbell-overlay.exe"
    } else {
        "agentbell-overlay"
    });
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    let deadline = Instant::now() + Duration::from_secs(10);
    while TcpStream::connect_timeout(&address, Duration::from_millis(150)).is_ok() {
        if Instant::now() >= deadline {
            return Err("AgentBell did not exit before restart.".into());
        }
        thread::sleep(Duration::from_millis(100));
    }
    Command::new(&path)
        .env("AGENTBELL_PORT", port.to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|err| format!("start AgentBell at {}: {err}", path.display()))?;
    Ok(())
}

fn update_lock(install_dir: &Path) -> Result<fs::File, String> {
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(install_dir.join(".agentbell-update.lock"))
        .map_err(|err| format!("open update lock: {err}"))?;
    lock.try_lock()
        .map_err(|err| format!("could not acquire the update lock: {err}"))?;
    Ok(lock)
}

fn install_binaries(
    overlay_src: &Path,
    cli_src: &Path,
    overlay_dst: &Path,
    cli_dst: &Path,
    backup: &Path,
) -> Result<(), String> {
    let had_overlay = overlay_dst.is_file();
    if had_overlay && !cfg!(windows) {
        fs::copy(overlay_dst, backup).map_err(|err| format!("back up the overlay: {err}"))?;
    }
    replace_binary(overlay_src, overlay_dst)?;
    if let Err(err) = replace_binary(cli_src, cli_dst) {
        let restore = if !had_overlay {
            fs::remove_file(overlay_dst).map_err(|err| err.to_string())
        } else if cfg!(windows) {
            fs::remove_file(overlay_dst)
                .and_then(|()| fs::rename(overlay_dst.with_extension("exe.old"), overlay_dst))
                .map_err(|err| err.to_string())
        } else {
            replace_binary(backup, overlay_dst)
        };
        return Err(match restore {
            Ok(()) => err,
            Err(rollback) => format!("{err}. Could not restore the previous overlay: {rollback}"),
        });
    }
    Ok(())
}

pub fn run_update(opts: UpdateOptions) -> Result<(), String> {
    let install_dir = install_dir_for_self()?;
    let _lock = if opts.check_only {
        None
    } else {
        Some(update_lock(&install_dir)?)
    };
    let api_url = format!("https://api.github.com/repos/{DEFAULT_REPO}/releases/latest");
    let raw = curl_fetch_string(&api_url).map_err(|err| {
        format!(
            "{err}\n(If no GitHub Release has been published yet, update via `git pull` and your OS installer.)"
        )
    })?;
    let release: ReleaseInfo =
        serde_json::from_str(&raw).map_err(|e| format!("parse GitHub release JSON: {e}"))?;

    if opts.desktop
        && !parse_semver(&release.tag_name).is_some_and(|(major, minor, patch)| {
            release.tag_name == format!("v{major}.{minor}.{patch}")
        })
    {
        return Err("GitHub returned an unsupported release version.".into());
    }
    if let Some(expected) = &opts.expect_version {
        if expected != &release.tag_name {
            return Err("The available release changed. Check for updates again.".into());
        }
    }
    let available = is_newer_version(&release.tag_name, CURRENT_VERSION);
    if opts.desktop && opts.check_only {
        if available {
            let (target, ext) = platform_asset_target()?;
            find_release_assets(&release, target, ext)?;
        }
        let check = UpdateCheck {
            current: CURRENT_VERSION.into(),
            latest: release.tag_name,
            available,
        };
        println!(
            "{}",
            serde_json::to_string(&check).map_err(|err| err.to_string())?
        );
        return Ok(());
    }
    if !available {
        println!(
            "AgentBell is already up to date (v{CURRENT_VERSION}, latest: {}).",
            release.tag_name
        );
        return Ok(());
    }

    println!(
        "Update available: v{CURRENT_VERSION} -> {}",
        release.tag_name
    );

    if opts.check_only {
        println!("Run `agentbell update` to install it.");
        return Ok(());
    }

    let (target, ext) = platform_asset_target()?;
    let assets = find_release_assets(&release, target, ext)?;
    let install_dir = install_dir_for_self()?;

    if !opts.yes && !confirm_update(CURRENT_VERSION, &release.tag_name, &install_dir) {
        println!("Update canceled.");
        return Ok(());
    }

    let tmp_dir = make_temp_dir()?;
    let result = (|| {
        println!("Downloading {}...", assets.archive_name);
        let archive_path = tmp_dir.join(&assets.archive_name);
        curl_download_file(&assets.archive_url, &archive_path)?;

        println!("Verifying SHA-256 checksum...");
        let checksums = curl_fetch_string(&assets.checksums_url)?;
        let expected = extract_checksum(&checksums, &assets.archive_name)
            .ok_or_else(|| format!("{} not found in SHA256SUMS.txt", assets.archive_name))?;
        let actual = compute_sha256(&archive_path)?;
        if actual != expected {
            return Err(format!(
                "SHA-256 mismatch for {}: expected {expected}, got {actual}",
                assets.archive_name
            ));
        }

        let extract_dir = tmp_dir.join("extracted");
        fs::create_dir_all(&extract_dir)
            .map_err(|e| format!("create extract dir {}: {e}", extract_dir.display()))?;
        extract_archive(&archive_path, &extract_dir)?;

        let cli_name = if cfg!(target_os = "windows") {
            "agentbell.exe"
        } else {
            "agentbell"
        };
        let overlay_name = if cfg!(target_os = "windows") {
            "agentbell-overlay.exe"
        } else {
            "agentbell-overlay"
        };

        let cli_src = find_file_recursive(&extract_dir, cli_name)
            .ok_or_else(|| format!("{cli_name} not found inside downloaded archive"))?;
        let overlay_src = find_file_recursive(&extract_dir, overlay_name)
            .ok_or_else(|| format!("{overlay_name} not found inside downloaded archive"))?;

        let cli_dst = install_dir.join(cli_name);
        let overlay_dst = install_dir.join(overlay_name);
        install_binaries(
            &overlay_src,
            &cli_src,
            &overlay_dst,
            &cli_dst,
            &tmp_dir.join("previous-overlay"),
        )?;

        println!(
            "Updated AgentBell to {} in {}.",
            release.tag_name,
            install_dir.display()
        );
        if opts.desktop {
            return Ok(());
        }
        #[cfg(target_os = "linux")]
        if restart_overlay(&overlay_dst, &release.tag_name)
            .map_err(|e| format!("Binaries were updated, but the overlay restart failed: {e}"))?
        {
            println!("Restarted agentbell-overlay.");
            return Ok(());
        }
        println!("Open AgentBell from your launcher to use the new version.");
        Ok(())
    })();

    let _ = fs::remove_dir_all(&tmp_dir);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_lock_rejects_concurrent_updates() {
        let folder = make_temp_dir().unwrap();
        let lock = update_lock(&folder).unwrap();
        assert!(update_lock(&folder).is_err());
        drop(lock);
        assert!(update_lock(&folder).is_ok());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn failed_cli_install_restores_the_previous_overlay() {
        let folder = make_temp_dir().unwrap();
        let overlay = folder.join("agentbell-overlay");
        let new_overlay = folder.join("new-overlay");
        let cli = folder.join("agentbell");
        let missing_cli = folder.join("missing-cli");
        let backup = folder.join("backup");
        fs::write(&overlay, b"previous overlay").unwrap();
        fs::write(&new_overlay, b"new overlay").unwrap();
        fs::write(&cli, b"previous cli").unwrap();

        assert!(install_binaries(&new_overlay, &missing_cli, &overlay, &cli, &backup).is_err());
        assert_eq!(fs::read(&overlay).unwrap(), b"previous overlay");
        assert_eq!(fs::read(&cli).unwrap(), b"previous cli");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn semver_comparison_handles_leading_v_and_multi_digit_parts() {
        assert!(is_newer_version("v0.1.1", "0.1.0"));
        assert!(is_newer_version("v0.10.0", "0.2.0"));
        assert!(!is_newer_version("v0.1.0", "0.1.0"));
        assert!(!is_newer_version("v0.1.0", "0.2.0"));
    }

    #[test]
    fn extract_checksum_parses_sha256sum_lines() {
        let hash_linux = "a".repeat(64);
        let hash_win = "b".repeat(64);
        let text = format!(
            "{hash_linux}  agentbell-v0.1.0-linux-x86_64.tar.gz\n\
             {hash_win} *agentbell-v0.1.0-windows-x86_64.zip\n"
        );
        assert_eq!(
            extract_checksum(&text, "agentbell-v0.1.0-linux-x86_64.tar.gz"),
            Some(hash_linux)
        );
        assert_eq!(
            extract_checksum(&text, "agentbell-v0.1.0-windows-x86_64.zip"),
            Some(hash_win)
        );
        assert_eq!(extract_checksum(&text, "missing.tar.gz"), None);
    }

    #[test]
    fn find_release_assets_matches_expected_names() {
        let release = ReleaseInfo {
            tag_name: "v0.2.0".into(),
            assets: vec![
                ReleaseAsset {
                    name: "agentbell-v0.2.0-linux-x86_64.tar.gz".into(),
                    browser_download_url: "https://example.com/linux.tar.gz".into(),
                },
                ReleaseAsset {
                    name: "SHA256SUMS.txt".into(),
                    browser_download_url: "https://example.com/SHA256SUMS.txt".into(),
                },
            ],
        };
        let matched = find_release_assets(&release, "linux-x86_64", "tar.gz").unwrap();
        assert_eq!(matched.archive_name, "agentbell-v0.2.0-linux-x86_64.tar.gz");
        assert_eq!(matched.archive_url, "https://example.com/linux.tar.gz");
        assert_eq!(matched.checksums_url, "https://example.com/SHA256SUMS.txt");
    }
}
