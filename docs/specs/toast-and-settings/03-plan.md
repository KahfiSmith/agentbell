# 03 — Technical Plan: WhatsApp-Style Toast & Standalone Settings Window

## Files to Create / Modify
| Action | Path | Purpose |
|---|---|---|
| Modify | `crates/protocol/src/lib.rs` | Add `OverlayPosition` and `AppSettings` structs + tests |
| Create | `apps/overlay/src-tauri/src/settings.rs` | Load/save `~/.config/agentbell/settings.json` |
| Modify | `apps/overlay/src-tauri/tauri.conf.json`, `capabilities/default.json` | Add hidden `settings` window and grant capability to both `overlay` and `settings` |
| Modify | `apps/overlay/src-tauri/src/{lib.rs,server.rs}` | Add `POST /v1/settings`, auto-hide timer with hover pause, multi-position placement, `get_settings`/`update_settings`/`test_notification` commands |
| Create | `apps/overlay/src/{ToastApp.tsx,SettingsApp.tsx}` | Separate clean WhatsApp-style toast UI and standalone Settings window UI |
| Modify | `apps/overlay/src/{App.tsx,types.ts,styles.css}` | Route by Tauri window label and style both windows cleanly |
| Modify | `crates/cli/src/{client.rs,main.rs}` | Add `agentbell settings` subcommand |
| Modify | `docs/protocol.md`, `docs/README.md`, `README.md`, `CHANGELOG.md` | Sync docs |
