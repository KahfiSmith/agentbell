# 03 — Technical Plan: Smart Overlay Modes

## Files to Create / Modify
| Action | Path | Purpose |
|---|---|---|
| Modify | `crates/protocol/src/lib.rs` | Add `OverlayMode` enum (`Smart`, `AlwaysOn`, `NotifyOnly`) + `should_show` & `is_compact` pure helpers + unit tests |
| Modify | `crates/cli/src/client.rs`, `crates/cli/src/main.rs` | Add `show_overlay()` client helper and `agentbell show` subcommand |
| Modify | `apps/overlay/src-tauri/src/store.rs` | Track active `OverlayMode` inside `SessionStore` |
| Modify | `apps/overlay/src-tauri/src/server.rs` | Add `POST /v1/show` endpoint and pass `on_show` callback |
| Modify | `apps/overlay/src-tauri/src/lib.rs` | Sync window show/hide + compact/expanded height on events, mode changes, and startup; add `get_mode` & `set_mode` commands |
| Modify | `apps/overlay/src-tauri/tauri.conf.json` | Set `"focus": false` on overlay window so pop-ups don't steal typing focus |
| Modify | `apps/overlay/src/{types.ts,App.tsx,styles.css}` | Add mode switcher pill, compact mini-pill layout for `running`, expanded pinned layout for `done`/`needs_input`/`error`, `localStorage` persistence |
| Modify | `docs/protocol.md`, `docs/README.md`, `CHANGELOG.md` | Document `POST /v1/show`, `agentbell show`, and Smart Overlay Modes |

## Data & Control Flow
`POST /v1/events` -> `SessionStore::upsert` -> evaluate `OverlayMode::should_show` & `is_compact` -> resize/show/hide Tauri `overlay` window -> emit `agentbell://sessions` -> React UI renders compact mini pill (`running`) or expanded ringing alert (`done`/`needs_input`/`error`).

## Security Threat & Mitigation Check
- **Loopback & Port Binding:** `POST /v1/show` served on existing `127.0.0.1` listener only.
- **Input Validation & Bounds:** `OverlayMode` deserialized strictly via `serde` enum.
- **Data Exposure & Logging:** No sensitive data added.
- **Dotfile / System Safety:** No external dotfiles touched.

## Verification Plan
- Unit tests in `crates/protocol` for all `OverlayMode` visibility and compactness matrix cases.
- Unit tests in `apps/overlay/src-tauri` for `SessionStore` mode persistence and `POST /v1/show` HTTP endpoint.
- Build & run `bun run docs:check`, `bun run ui:typecheck`, `bun run ui:build`, `cargo test --workspace`, `cargo build --workspace --features tauri/custom-protocol`.
