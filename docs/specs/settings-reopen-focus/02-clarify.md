# 02 — Clarification

The close action is the Settings window's native close button. Opening from the top bar means the AgentBell tray menu's Open Settings action. Bringing the window forward is an explicit user action. Settings stays a normal window without a persistent always-on-top flag.

GNOME uses the XWayland path configured by the Linux launcher. Linux uses GTK's window presentation API, with an X11 timestamp when available. The tray callback can arrive without a GTK input timestamp. On X11, set a fresh user timestamp before showing the window and request activation afterward. Other platforms continue using the Tauri window APIs. Native verification uses a second daemon on a separate loopback port and does not restart the installed daemon.
