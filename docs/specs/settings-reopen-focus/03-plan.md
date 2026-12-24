# 03 — Plan

- Route opening through the UI thread and share a single create-or-reuse path for tray and CLI.
- Intercept the Settings window's close event and hide it. Keep Quit on the existing application-exit path.
- Present the GTK window using an event timestamp or a fresh X server timestamp. Use the existing GTK and GDK X11 stack. Keep the current show and focus calls on other platforms.
- Record native evidence with the X11 window ID and foreground state across reopen cycles. Run both repository verification commands and build the overlay.
