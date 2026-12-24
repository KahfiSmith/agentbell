# 05 — Evidence

| Check | Result |
|---|---|
| `bun run verify:fast` | Passed formatting, 32 workspace tests, and documentation validation in an isolated checkout of the fix. |
| `bun run verify:all` | Passed the fast suite, Clippy, TypeScript typecheck, and the UI production build. |
| `bun run ui:build` and `cargo build --offline -p agentbell-overlay --features tauri/custom-protocol` | Built the overlay used in the GNOME/XWayland smoke test. |
| GNOME native smoke test | The initial tray open, three close/reopen cycles, a reopen after minimizing, and CLI reopen all focused the same X11 window. |

The probe dispatched the tray menu's Open Settings action through D-Bus and sent the window's standard X11 close request. After closing, it confirmed the window was hidden while `GET /v1/health` still returned HTTP 200. Explicit tray Quit exited successfully. The installed daemon was kept running throughout.

The Linux activation path uses [GTK's window presentation API](https://gnome.pages.gitlab.gnome.org/gtk/gtk3/method.Window.present_with_time.html). The loopback API, request validation, and settings files retain their existing contracts. Native macOS and Windows were outside this test.
