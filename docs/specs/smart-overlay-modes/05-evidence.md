# 05 — Evidence: Smart Overlay Modes

Completed on branch `feat/smart-overlay-modes`.

## Verification Commands
| Command | Result | Notes |
|---|---|---|
| `bun run ui:typecheck` (`tsc --noEmit`) | PASS | Zero TypeScript errors |
| `bun run ui:build` (`vite build`) | PASS | Built `apps/overlay/dist` in 807ms |
| `bun run docs:check` | PASS | Validated 26 markdown files and all internal links |
| `cargo test --workspace` | PASS | 12/12 tests passed (`protocol`: 5, `cli`: 3, `overlay`: 4 incl. `POST /v1/show` + event lifecycle) |
| `cargo build -p agentbell-cli` | PASS | Built `target/debug/agentbell` with `show` subcommand |
| `cargo build -p agentbell-overlay --features tauri/custom-protocol` | PASS | Built `target/debug/agentbell-overlay` with embedded frontend |
| `cargo fmt --check` / `cargo clippy` | SKIPPED | `rustfmt` & `clippy` not installed on local rustup toolchain |

## Behavioral Evidence
- **Happy path:**
  - `protocol::tests::evaluates_overlay_mode_visibility_and_compactness` verifies all 3 modes (`Smart`, `AlwaysOn`, `NotifyOnly`) across idle, running, and done sessions.
  - `server::tests::handles_event_lifecycle_and_validation` verifies `POST /v1/show` triggers `on_show` callback (`200 OK`) alongside `POST /v1/events` and `DELETE /v1/sessions/:id`.
- **Error / edge path:**
  - Window starts with `focus: false` so pop-ups do not steal keyboard focus while typing.
  - Dismissing all sessions in `smart` or `notify_only` mode calls `window.hide()` so zero screen area blocks mouse clicks.

## Security Sign-Off
- [x] Local HTTP server binds strictly to `127.0.0.1` (`POST /v1/show` included)
- [x] `OverlayMode` strictly enum-parsed via `serde`
- [x] No prompt contents or secrets stored/logged
- [x] Reference docs synchronized

## Residual Risks / Follow-ups
- Live GNOME desktop visual test of `window.hide()` / `window.show()` and dynamic resize via `./scripts/run-linux.sh` to be confirmed by user.
