# 03 — Technical Plan: Daemon, Settings, and Toast Reliability

Design the minimal, clean implementation based on `01-spec.md` and `02-clarify.md`.

## Files to Create / Modify
| Action | Path | Purpose |
|---|---|---|
| Modify | `apps/overlay/src-tauri/src/server.rs` | Bounded request dispatch and stalled-body test. |
| Modify | `crates/protocol/src/lib.rs` | Settings validation. |
| Modify | `apps/overlay/src-tauri/src/settings.rs` | Persist before publishing memory; test failure. |
| Modify | `apps/overlay/src-tauri/src/lib.rs`, `apps/overlay/src/ToastApp.tsx` | Align hover budget. |
| Modify | `docs/protocol.md`, `docs/security.md` | Document changed behavior. |

## Data & Control Flow
The HTTP receive loop dispatches to bounded handlers. Settings IPC validates and persists before publishing. Rust and UI timers use the same eight-second hover budget.

## Security Threat & Mitigation Check
- **Loopback & Port Binding:** Existing bind and Host/Origin checks remain.
- **Input Validation & Bounds:** Existing event cap remains; settings are validated.
- **Data Exposure & Logging:** No payload logging added.
- **Dotfile / System Safety:** Settings temp file is in the same directory; memory changes after successful rename.

## Verification Plan
- Unit / integration tests to add: stalled body followed by healthy request; invalid settings; failed settings persistence.
- Commands: `bun run verify:all`
- Reference docs to sync: `docs/protocol.md`, `docs/security.md`.
