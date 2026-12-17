# ADR-001: Tauri v2 Floating Overlay with XWayland Fallback on Linux

- **Status:** Accepted
- **Date:** 2026-12-17

## Context
`agentbell` is a background companion app meant to stay open all day on Linux, macOS, and Windows while displaying smooth, expressive animations (bell sway, pulse, ring burst) in a transparent floating overlay.

- **Electron** ships Chromium + Node (~100+ MB installers and high idle RAM), which discourages users from keeping a small notification companion running continuously.
- **Pure native toolkits** (GTK4, SwiftUI, WinUI) provide native OS integration but require maintaining three separate UI codebases and animation stacks.
- On **Linux GNOME Wayland**, Mutter does not implement `wlr-layer-shell` and restricts standard Wayland clients from setting global `(x, y)` coordinates or forcing `always-on-top`.

## Decision
1. Build the desktop overlay with **Tauri v2** (Rust backend + React/TypeScript/CSS WebView frontend).
2. On Linux Wayland sessions, provide a launcher (`scripts/run-linux.sh`) that defaults to `GDK_BACKEND=x11` (XWayland) so transparent frameless always-on-top windows and corner positioning work reliably on GNOME.
3. Omit the Linux `tray-icon` Cargo feature in the initial MVP so builds do not require `libayatana-appindicator3` out of the box; add optional system tray support in a follow-up spec.

## Consequences
- Small binary footprint, low idle memory, and full freedom for CSS/SVG/Lottie/Rive animations across all desktop OSes.
- GNOME Wayland users get reliable overlay behavior via XWayland today, while macOS and Windows use native Tauri overlay support from the same codebase.
