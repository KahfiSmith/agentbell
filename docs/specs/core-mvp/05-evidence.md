# 05 — Evidence: Core MVP

Completed after implementation on the initial MVP revision.

## Verification Commands
| Command | Result | Notes |
|---|---|---|
| `bun run docs:check` | PASS | Validated 21 markdown files and all internal doc links |
| `bun run ui:typecheck` (`tsc --noEmit`) | PASS | Zero TypeScript errors |
| `bun run ui:build` (`vite build`) | PASS | Built `apps/overlay/dist` in 782ms |
| `cargo test --workspace` | PASS | 11/11 tests passed (`protocol`: 4, `cli`: 3, `overlay`: 4 incl. live loopback HTTP lifecycle test) |
| `cargo build --workspace` | PASS | Built `agentbell` CLI and `agentbell-overlay` Tauri v2 binary with zero compiler warnings |
| `bun run rust:fmt` (`cargo fmt --all -- --check`) | SKIPPED | `rustfmt` component not installed on local rustup toolchain (`rustup component add rustfmt`) |
| `bun run rust:clippy` | SKIPPED | `clippy` component not installed on local rustup toolchain (`rustup component add clippy`) |

## Behavioral Evidence
- **Happy path:**
  - `server::tests::handles_event_lifecycle_and_validation` binds `127.0.0.1`, posts `POST /v1/events` (`200 OK`), verifies store upsert, and dismisses via `DELETE /v1/sessions/t1` (`200 OK`).
  - `./target/debug/agentbell --help` renders all 5 subcommands (`emit`, `status`, `dismiss`, `wrap`, `hook-snippet`).
- **Error / edge path:**
  - `server::tests::handles_event_lifecycle_and_validation` rejects blank `session_id` with `400 Bad Request`.
  - `protocol::tests::rejects_oversized_message` rejects payloads exceeding `MAX_MESSAGE_LEN`.
  - `store::tests::enforces_max_session_cap` evicts oldest sessions beyond `MAX_STORED_SESSIONS` (32).

## Security Sign-Off
- [x] Local HTTP server binds strictly to `127.0.0.1`
- [x] All event payloads validated via `crates/protocol` with 8 KB size cap
- [x] No prompt contents, terminal output, or secrets stored or logged
- [x] External CLI configs are not silently modified (`hook-snippet` is read-only)
- [x] Reference docs synchronized

## Residual Risks / Follow-ups
- Local `rustfmt` and `clippy` checks require `rustup component add rustfmt clippy` (CI installs both automatically).
- Interactive GUI rendering on GNOME Wayland via `./scripts/run-linux.sh` should be visually tested on the user's live desktop session.
- System tray icon and macOS/Windows signed installers are deferred to follow-up specs.
