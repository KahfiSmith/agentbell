# 05 — Verification

- `bun run verify:all` passed. It ran formatting, 41 Rust tests, docs validation, Clippy, TypeScript type checking, and the UI build.
- `cargo build -p agentbell-overlay --features tauri/custom-protocol` passed with the refreshed assets embedded.
- Chromium with a simulated Tauri bridge exercised name-only toast content, both dismiss controls, long agent names, duration and position settings, login and mute switches, volume by keyboard, theme changes, test alerts, and custom-media visibility.
- Baseline and refreshed builds were captured at the 360 × 84 toast and 460 × 560 Settings sizes. The input-needed examples use the same event and default theme.
- The comparison uses synthetic event data. The running desktop daemon, OS login settings, and external hook configuration were left outside the preview. Live native window and compositor behavior was outside this verification.
