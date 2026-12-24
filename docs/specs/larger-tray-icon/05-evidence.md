# 05 — Evidence

- `bun run verify:fast` and `bun run verify:all` passed. The 29 workspace tests include decoding the embedded 64 × 64 PNG.
- `cargo build --offline -p agentbell-overlay --features tauri/custom-protocol` passed on Linux.
- The before-and-after render downsamples both icons to 16 × 16 px for comparison. The new bell occupies more of the slot.
- A fresh overlay running on an isolated loopback port registered its tray indicator with GNOME. ImageMagick comparison found no pixel differences between the PNG published by the indicator and the new embedded asset. The installed instance stayed registered.
- The mascot source and CSS match the revision before the enlargement. The application PNG and ICO match that revision as well.
- The tray icon is packaged locally and the change adds no network activity or external settings writes. Native Windows and macOS panels were outside this verification.
