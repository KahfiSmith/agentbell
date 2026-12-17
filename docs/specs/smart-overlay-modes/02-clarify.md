# 02 — Clarification: Smart Overlay Modes

## Open Questions & Decisions
| # | Question / Ambiguity | Decision | Rationale |
|---|---|---|---|
| Q1 | Should idle hiding use CSS `opacity: 0` or native `window.hide()`? | Native `window.hide()` / `window.show()` | Transparent GTK/WebKit windows still intercept mouse clicks if left shown; hiding the OS window ensures zero interference. |
| Q2 | How does the user see the overlay immediately on startup in `smart` mode? | Show briefly on startup for 2.5s (or until first event) when idle, or reveal via `agentbell show` | Gives immediate visual confirmation that AgentBell started, then tucks away cleanly if idle. |
| Q3 | Should window resize dynamically between mini pill (`running`) and expanded (`done`/`needs_input`)? | Yes, compact height (~72px) for mini/idle pill and expanded height (~240px) when showing session cards | Prevents an invisible tall hitbox below the mini pill. |

## Edge Cases
- User switches mode from `always_on` to `smart` while idle: wait a short moment or hide immediately so the user sees the feedback cleanly (we'll hide when idle on next state/mode sync, with `agentbell show` available anytime).
- Overlay starts with `focus: false` / `alwaysOnTop: true` so popping up on `done` doesn't hijack what the user is typing in another window.

## Assumptions
- `window.show()` and `window.hide()` work reliably on Linux XWayland (`GDK_BACKEND=x11`), macOS, and Windows in Tauri v2.
