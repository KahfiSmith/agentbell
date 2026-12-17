# 01 — Specification: WhatsApp-Style Toast & Standalone Settings Window

- **Status:** Verified
- **Owner:** Kahfi Smith / Antigravity
- **Date:** 2026-12-17

## Problem & Goal
Putting mode buttons and custom GIF settings inside the floating notification clutters the notification itself, and keeping completed alerts on screen permanently feels heavier than a familiar WhatsApp-style pop-up notification.

We want:
1. **Clean, single-shot WhatsApp-style Toast Notification** — pops out once on `done`, `needs_input`, or `error`, plays a chime, and auto-hides after a configurable duration (default `4s`, paused while hovered). Contains **zero** settings controls—only the cartoon/GIF, agent & message, and a subtle `×` dismiss button.
2. **Standalone Settings Window** — a separate decorated desktop window (opened via `agentbell settings` / `POST /v1/settings` and hidden on close so the daemon keeps running in the background) where users configure auto-hide duration, `show_running`, screen position (`Top Center`, `Top Right`, `Bottom Right`), sound mute + test ring, and Cartoon Buddy / Custom GIFs.

## Scope
- **In scope:**
  - `OverlayPosition` and `AppSettings` types in `crates/protocol`.
  - Persisting `AppSettings` to `~/.config/agentbell/settings.json` in `apps/overlay/src-tauri/src/settings.rs`.
  - Second Tauri window (`label: "settings"`, `visible: false`, hide-on-close) in `tauri.conf.json` & `lib.rs`.
  - Generation-safe auto-hide timer with hover pause (`set_hover`) in `lib.rs`.
  - `POST /v1/settings` HTTP endpoint and `agentbell settings` CLI subcommand.
  - Separate `<ToastApp />` (clean toast) and `<SettingsApp />` (standalone settings window) routed by Tauri window label.
- **Out of scope:**
  - Native Linux AppIndicator tray icon (optional future spec once `libayatana-appindicator3` packaging is added).

## Acceptance Criteria
- [ ] AC-1: Overlay toast contains zero settings/mode buttons; shows only cartoon/GIF, agent/label/message, dismiss `×`, and auto-hide progress bar.
- [ ] AC-2: Toast pops up on `done` / `needs_input` / `error` and auto-hides after `auto_hide_secs` (default `4s`), pausing while hovered; `auto_hide_secs = 0` keeps it pinned.
- [ ] AC-3: `agentbell settings` (`POST /v1/settings`) opens and focuses the standalone Settings window; closing the Settings window hides it without terminating the background daemon.
- [ ] AC-4: Settings changes persist to `~/.config/agentbell/settings.json` and immediately sync to the live toast window.
- [ ] AC-5: All unit/integration tests, UI typecheck/build, and `docs:check` pass.
