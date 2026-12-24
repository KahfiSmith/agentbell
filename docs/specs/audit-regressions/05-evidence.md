# 05 — Verification evidence

| Check | Result |
|---|---|
| `bun run verify:fast` | Passed Rust formatting, 28 workspace tests, and documentation link validation. |
| `bun run verify:all` | Passed the fast suite, Clippy with warnings denied, TypeScript checking, and Vite production build. |
| `cargo build --offline -p agentbell-cli -p agentbell-overlay --features tauri/custom-protocol` | Built both Linux binaries successfully. |
| Local fixture with the real CLI and daemon HTTP server | `status` returned all 32 long Unicode sessions. Same-named projects retained distinct sessions across repeated emits. |
| Temporary Claude settings file | Setup backed up the original file. Setup and uninstall preserved the unrelated command from the mixed group. |
| Overlay unit tests | Running and pinned toast states do not start a hide timer. Left and above monitor coordinates preserve negative offsets. |

Existing workspace tests also passed for invalid and oversized HTTP payloads, failed settings writes, and concurrent local requests. The server still binds to loopback, and the CLI still applies existing consent and backup rules for external settings. The session ID contains a hash of the directory path.

Native multi-monitor positioning and a visible toast during a real Settings change were not exercised in this run.
