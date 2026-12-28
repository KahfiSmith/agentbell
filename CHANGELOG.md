# Changelog

All notable changes to `agentbell` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.9] — 2026-12-28

### Added

- macOS Quick Install and source installation add a branded Finder launcher for Apple Silicon and Intel.

### Fixed

- Windows installers add the branded AgentBell shortcut to the current user's Start menu.

## [0.1.8] — 2026-12-25

### Fixed

- Settings dropdown menus match the green theme, and Custom media has more room around its file controls.
- Timed notifications continue to count down while hovered.

## [0.1.7] — 2026-12-25

### Added

- Desktop Settings can check for updates, install a verified release, and restart AgentBell.

### Changed

- Settings and notification accents use the AgentBell logo's green.
- Settings dropdowns use smaller chevrons with consistent spacing.

### Fixed

- The notification countdown animates smoothly between progress updates.

## [0.1.6] — 2026-12-25

### Added

- `agentbell doctor` checks the running overlay, login autostart, and installed AI CLI hooks.

### Changed

- Notifications show the status and agent name. Settings uses aligned rows for Notifications, Sound, and Appearance, with clickable theme previews.
- Important alerts queue while a toast is visible. Input requests are prioritized, and pending alerts for the same session coalesce.

### Fixed

- The macOS installers verify LaunchAgent startup and report failures.
- The toast window restores the current notification when its UI connects.
- Cross-platform CI passes Clippy with the current Rust toolchain.

## Earlier changes through 0.1.5

### Added
- Prebuilt AgentBell archives for Apple Silicon and Intel Macs, available through the shell installer and CLI updater.
- Auto-setup support in `agentbell setup` (with backups, `--dry-run`, and `--uninstall`) for **Gemini CLI** (`~/.gemini/settings.json`), **OpenCode** (`~/.config/opencode/plugins/agentbell.js`), and **Codex CLI** (`~/.codex/config.toml` + `codex-notify` payload handler).
- One-line binary release installers (`scripts/install.sh` for Linux/macOS via `curl` and `scripts/install.ps1` for Windows via `irm`) with SHA-256 verification, autostart setup, and background launch.
- Lightweight `agentbell update` (`--check`, `--yes`) CLI subcommand to fetch the latest GitHub Release archive, verify its SHA-256 checksum against `SHA256SUMS.txt`, safely replace binaries, and restart `agentbell-overlay` on Linux (using built-in OS tools with zero extra Cargo dependencies).
- Separate per-OS release installers (`scripts/install-linux.sh`, `scripts/install-macos.sh`, `scripts/install-windows.ps1`) and OS-specific installation sections in `README.md`.
- Linux desktop app launcher (`~/.local/share/applications/agentbell.desktop`) and `128x128` icon install (`~/.local/share/icons/hicolor/128x128/apps/agentbell.png`) in `scripts/install-linux.sh`.
- Redesigned iconic **Minimal Buddy Mark** application and system tray icon (`icon.png` 128×128 and multi-size Windows `icon.ico`).
- Click anywhere on the notification toast to dismiss it immediately.
- Live thumbnail previews in Settings for each notification slot, `.jpg`/`.jpeg` custom media support, 4 synthesized chime presets (`soft_bell`, `classic_ding`, `arcade_pop`, `subtle_tick`), and a volume slider.
- Cross-platform login autostart for Linux (`.desktop`), macOS (`LaunchAgent` `.plist`), and Windows (silent Startup `.vbs`).
- 3-OS GitHub Actions CI matrix (`ubuntu-latest`, `macos-latest`, `windows-latest`) and tag-triggered Draft Release workflow (`.github/workflows/release.yml`) with SHA-256 checksums.
- Linux XDG autostart support (`~/.config/autostart/agentbell.desktop`), Settings toggle (`Jalankan saat startup`), and `scripts/install-linux.sh` release installer.
- Clean WhatsApp-style single-shot toast notification (auto-hides after 4s with hover pause and progress bar) separated from a standalone **AgentBell Settings** window (`agentbell settings` / `POST /v1/settings`) persisted to `~/.config/agentbell/settings.json`.

### Fixed
- Create the Settings window dynamically on demand with explicit centered monitor coordinates and dark pre-paint styling so it reliably reopens on GTK3/XWayland, always lands centered, and avoids white startup flicker.
- Cap toast hover pause at 8 seconds so notifications can never freeze permanently if `mouseleave` is missed.
- Use cross-platform double-quoted hook commands (compatible with both Unix `sh -c` and Windows `cmd /c`) and timestamped `.agentbell.bak` backups in `agentbell setup`.
- Reject cross-origin browser requests (`Origin` header) and non-loopback `Host` headers on the local HTTP server (`403 Forbidden`) to prevent CSRF/DNS rebinding.
- Add single-instance guard in `agentbell-overlay` so launching a second instance opens the existing Settings window and exits cleanly without creating a duplicate tray icon.
- Reset stuck toast hover state when starting/canceling auto-hide timers so subsequent notifications always auto-hide reliably.
- One-command `agentbell setup` (auto-detect, safe JSON merge with `.agentbell.bak` backup, `--dry-run`, and `--uninstall`) for Antigravity CLI and Claude Code.
- Dynamic Island-style Smart Overlay Modes (`smart`, `always_on`, `notify_only`) with native window show/hide, dynamic compact/expanded sizing, `POST /v1/show`, and `agentbell show` CLI command.
- Initial Rust Cargo workspace (`crates/protocol`, `crates/cli`, `apps/overlay/src-tauri`).
- Localhost-only HTTP event protocol (`POST /v1/events`, `GET /v1/sessions`, `DELETE /v1/sessions/:id`, `GET /v1/health`).
- `agentbell` CLI with `emit`, `status`, `dismiss`, `wrap`, and `hook-snippet` subcommands.
- Tauri v2 animated floating bell overlay (React + TypeScript) with multi-session pill, Web Audio chime, and Linux XWayland launcher script.
- Spec-Driven Development documentation suite (`docs/`, ADRs, and `docs/specs/core-mvp/`).
