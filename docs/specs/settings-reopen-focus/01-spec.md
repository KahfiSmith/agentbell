# 01 — Settings window reopen and focus

- **Status** Verified

Closing Settings currently destroys its window. On GNOME with XWayland, opening Settings from the panel afterward creates a new window that can ask for attention without coming to the front.

## Acceptance criteria

- The Settings close button hides the window and keeps the daemon available.
- Open Settings from the tray shows the existing window and brings it forward after repeated close and reopen cycles on GNOME/XWayland.
- The Settings controls render on first open and after reopen.
- The CLI Settings action continues to open the same window. Explicit Quit still exits.
- The local HTTP contract, request guards, and persisted settings format stay the same.
