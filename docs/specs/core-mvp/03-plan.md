# 03 — Technical Plan: Core MVP

## Files to Create / Modify
| Action | Path | Purpose |
|---|---|---|
| Create | `Cargo.toml`, `package.json`, `README.md`, `AGENTS.md`, `CHANGELOG.md`, `LICENSE` | Workspace root and harness commands |
| Create | `docs/**` | Reference docs, ADRs, SDD templates, and Core MVP spec |
| Create | `scripts/check-docs.mjs`, `scripts/run-linux.sh` | Docs validator and Linux XWayland launcher |
| Create | `crates/protocol/src/lib.rs` | Shared event types, state enum, validation, unit tests |
| Create | `crates/cli/src/{main.rs,client.rs,snippets.rs}` | Lightweight `agentbell` CLI (`emit`, `status`, `dismiss`, `wrap`, `hook-snippet`) |
| Create | `apps/overlay/src-tauri/src/{main.rs,lib.rs,store.rs,server.rs}` | Tauri v2 overlay daemon, `SessionStore`, `127.0.0.1` HTTP server |
| Create | `apps/overlay/src/{main.tsx,App.tsx,styles.css,sound.ts,types.ts}` | Animated floating bell pill UI + Web Audio chime |

## Data & Control Flow
`agentbell emit` / `agentbell wrap` -> raw TCP HTTP/1.1 to `127.0.0.1:47821` -> `server.rs` validates body & updates `SessionStore` -> emits `agentbell://sessions` Tauri event -> `App.tsx` updates pill state, triggers bell animation & optional Web Audio chime.

## Security Threat & Mitigation Check
- **Loopback & Port Binding:** `tiny_http::Server::http(("127.0.0.1", port))`.
- **Input Validation & Bounds:** 8 KB read limit + `AgentEvent::validate()` + 32-session cap.
- **Data Exposure & Logging:** Only structured status metadata is stored in memory; nothing persisted to disk.
- **Dotfile / System Safety:** `hook-snippet` prints to stdout only.

## Verification Plan
- Unit tests in `crates/protocol` (validation, serialization), `crates/cli` (URL/HTTP helpers, snippet generation), and `apps/overlay/src-tauri` (`SessionStore` upsert/dismiss/eviction + HTTP server integration test).
- Commands: `bun run verify:all`.
- Reference docs synchronized: `docs/architecture.md`, `docs/protocol.md`, `docs/adapters.md`, `docs/security.md`, `docs/conventions.md`.
