# 01 — Specification: Smart Overlay Modes (Dynamic Island UX)

- **Status:** Verified
- **Owner:** Kahfi Smith / Antigravity
- **Date:** 2026-12-17

## Problem & Goal
Leaving a full-sized floating overlay permanently on screen when no AI agent is active clutters the desktop and blocks clicks in the top-right corner, while auto-dismissing notifications (like standard OS toasts) are easily missed if the user steps away.

We want a **Dynamic Island-style Smart Overlay** with 3 selectable modes:
- `smart` (default): hidden when idle (zero click obstruction), compact 1-line mini pill while `running`, expanded ringing pill that **stays pinned until dismissed** when `done`, `needs_input`, or `error`.
- `always_on`: always visible on screen even when idle.
- `notify_only`: hidden while `idle` and `running`; pops up and stays pinned only for `done`, `needs_input`, or `error`.

## Scope
- **In scope:**
  - `OverlayMode` enum (`smart`, `always_on`, `notify_only`) in `crates/protocol`.
  - Backend window visibility & dynamic height management (`window.show()` / `window.hide()` / `window.set_size()`) in `apps/overlay/src-tauri` driven by `OverlayMode` + active sessions.
  - `POST /v1/show` endpoint and `agentbell show` CLI command to reveal a hidden overlay on demand.
  - Compact mini-pill vs expanded alert-pill UI transitions and mode-switcher button in `apps/overlay/src/App.tsx`.
- **Out of scope:**
  - System tray menu (deferred to a separate tray spec).
  - Persistent TOML config file on disk (mode is stored in `localStorage` and synced to Rust on startup).

## Acceptance Criteria
- [ ] AC-1: `OverlayMode` (`smart`, `always_on`, `notify_only`) is shared in `crates/protocol` with serialization & visibility helper `should_show(mode, sessions)` tested for all combinations.
- [ ] AC-2: In `smart` mode, the OS window hides when idle, shows as a compact mini pill during `running`, and expands + stays visible on `done`, `needs_input`, or `error` until dismissed.
- [ ] AC-3: In `notify_only` mode, `running` events keep the window hidden; `done`, `needs_input`, and `error` events reveal and expand the window.
- [ ] AC-4: In `always_on` mode, the window remains visible even when idle.
- [ ] AC-5: `agentbell show` (`POST /v1/show`) reveals a hidden overlay window on demand.
- [ ] AC-6: All unit/integration tests, UI typecheck/build, and `docs:check` pass.

## Contract Impact
- **Local Protocol / HTTP API:** Adds `OverlayMode` type and `POST /v1/show` endpoint.
- **CLI Interface:** Adds `agentbell show` subcommand.
- **Overlay UI / Tauri IPC:** Adds `set_mode` and `get_mode` Tauri commands; adds `agentbell://mode` event.

## Security Requirements
- **Network Surface:** `POST /v1/show` remains bound strictly to `127.0.0.1`.
- **Input Validation:** No new untrusted text fields; `OverlayMode` is strictly enum-parsed.
- **Privacy & Dotfiles:** Zero prompt capture; no external dotfiles touched.
