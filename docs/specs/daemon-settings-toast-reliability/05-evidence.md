# 05 — Evidence: Daemon, Settings, and Toast Reliability

## Verification Commands
| Command | Result | Notes |
|---|---|---|
| `bun run verify:fast` | PASS | Called by `verify:all`; format, 24 Rust tests, and 41 docs passed. |
| `bun run rust:clippy` | PASS | No warnings. |
| `bun run ui:typecheck` | PASS | TypeScript strict check. |
| `bun run ui:build` | PASS | Vite production build. |
| `bun run verify:all` | PASS | Final code revision before this evidence update. |
| `git diff --check` | PASS | No whitespace errors. |

## Behavioral Evidence
- **Happy path:** `successful_write_updates_disk_and_memory` confirms persisted and active settings match. Existing HTTP lifecycle test passes.
- **Error / edge path:** `stalled_event_body_does_not_block_other_requests` confirms a healthy request succeeds while a body is stalled. `failed_write_preserves_in_memory_settings` confirms failed persistence leaves active state unchanged. `rejects_unsupported_settings` covers timer and UI bounds.
- **Toast visual:** UI typecheck and build pass. Desktop hover behavior was not exercised in a live Tauri window.

## Security Sign-Off
- [x] Local HTTP server binds strictly to `127.0.0.1`.
- [x] Event payloads remain validated via `crates/protocol` with an 8 KB size cap.
- [x] No prompt contents, terminal output, or secrets stored or logged.
- [x] External CLI configs are not silently modified.
- [x] Reference docs synchronized.

## Residual Risks / Follow-ups
`tiny_http` does not expose a body read timeout. Up to 32 stalled local clients can occupy all application handlers until they disconnect; additional requests receive 503. A library change or lower-level HTTP server would be needed to enforce per-connection deadlines. macOS and Windows desktop behavior was not tested locally.
