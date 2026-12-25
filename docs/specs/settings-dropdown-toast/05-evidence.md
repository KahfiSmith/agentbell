# 05 — Verification

- `bun run verify:all` passed formatting, 44 Rust tests, documentation validation, Clippy, TypeScript, and frontend build. The toast tests cover elapsed-time progress, the configured deadline, and the absence of a clock for pinned and working alerts.
- `cargo build -p agentbell-cli -p agentbell-overlay --features tauri/custom-protocol` passed on Linux.
- Headless Chrome with simulated Tauri IPC verified mouse and keyboard selection across four dropdowns, Escape, Tab, outside click, disabled chime, menu placement at 444 × 450, and row padding. Progress updates continued during pointer hover, and clicking the toast sent the dismiss command.
- Native macOS and Windows interaction was not exercised. The changes add no dependency, network access, or external file writes and remove the hover IPC command.
