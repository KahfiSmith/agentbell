# 05 — Verification

- `bun run verify:all` passed formatting, 43 Rust tests, docs validation, Clippy, TypeScript, and frontend build.
- `cargo build -p agentbell-cli -p agentbell-overlay --features tauri/custom-protocol` passed.
- The built CLI checked the current GitHub release and reported v0.1.6 in both terminal and desktop modes.
- An isolated Linux installation checked a simulated release, rejected a changed version and an incorrect checksum, replaced both binaries after validation, and relaunched the overlay after the old listener closed. The isolated settings file stayed intact.
- Chromium with a simulated Tauri bridge exercised Check for updates, error feedback, retry, and Restarting feedback. It measured an intermediate countdown position between daemon samples and confirmed that a new toast resets the bar immediately.
- Native Windows and macOS update and relaunch runs are pending. No release was published for this branch.
