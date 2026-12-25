# 03 — Plan

- Validate macOS launch registration and probe the installed daemon from both installers.
- Reuse setup target detection, autostart paths, and the health endpoint in a read-only doctor.
- Keep queue and clock state in Rust, serialize presentation on the Tauri main thread, and emit progress to the overlay.
- Preview volume locally and persist on interaction completion.
- Add regressions for queue ordering, hover accounting, diagnostics, and installer success and failure paths.
