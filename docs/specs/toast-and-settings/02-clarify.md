# 02 — Clarification: WhatsApp-Style Toast & Standalone Settings Window

## Open Questions & Decisions
| # | Question / Ambiguity | Decision | Rationale |
|---|---|---|---|
| Q1 | Should `running` events pop up by default? | Off by default (`show_running: false`), toggleable in Settings | Matches WhatsApp-style single pop-up when the agent actually finishes or needs input. |
| Q2 | What happens when the user closes the Settings window? | Intercept `CloseRequested`, call `window.hide()`, keep daemon running | Matches background companion apps (Burnly, macOS menu bar / Windows tray tools). |
| Q3 | Default auto-hide duration? | `4` seconds (configurable: `3s`, `4s`, `7s`, or `0` = Stay pinned) | Long enough to glance and read, short enough to stay out of the way. |
