# 05 — Evidence

| Check | Result |
|---|---|
| `bun run verify:fast` | Passed formatting, 32 workspace tests, and documentation validation in an isolated checkout of the fix. |
| `bun run verify:all` | Passed the fast suite, Clippy, TypeScript typecheck, and the UI production build. |
| `bun run ui:build` and `cargo build --offline -p agentbell-overlay --features tauri/custom-protocol` | Built the overlay used in the GNOME/XWayland smoke test. |
| GNOME native smoke test | The initial tray open, three close/reopen cycles, a reopen after minimizing, and CLI reopen all focused the same X11 window. |

The probe dispatched the tray menu's Open Settings action through D-Bus and sent the window's standard X11 close request. After closing, it confirmed the window was hidden while `GET /v1/health` still returned HTTP 200. Explicit tray Quit exited successfully. The installed daemon was kept running throughout.

The Linux activation path uses [GTK's window presentation API](https://gnome.pages.gitlab.gnome.org/gtk/gtk3/method.Window.present_with_time.html). The loopback API, request validation, and settings files retain their existing contracts. Native macOS and Windows were outside this test.

## Rendered WebView follow-up

Version 0.1.2 reproduced a focused Settings window with a blank client area. GTK's window-only show left the initially hidden WebView invisible. The Linux presentation path now shows the window and its children before requesting focus.

- `bun run verify:fast` and `bun run verify:all` passed with 36 workspace tests.
- `cargo build --release --offline --locked -p agentbell-overlay --features tauri/custom-protocol` passed.
- The GNOME/XWayland probe captured the actual Settings client area. The installed baseline stayed a single flat color. The patched debug and release binaries displayed the Settings controls on first open, three tray reopens, a reopen after minimizing, and a CLI reopen. The same window held foreground focus on every open.
- The release verification ran on a separate loopback port. The installed daemon had an active session and was kept running.
