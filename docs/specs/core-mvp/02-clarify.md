# 02 — Clarification: Core MVP

## Open Questions & Decisions
| # | Question / Ambiguity | Decision | Rationale |
|---|---|---|---|
| Q1 | Target OS for initial release? | Cross-platform Tauri v2 architecture, Linux-first verification | User develops on Linux (GNOME Wayland) and plans to publish for all OSes. |
| Q2 | How to handle GNOME Wayland overlay restrictions? | Default to `GDK_BACKEND=x11` in `scripts/run-linux.sh` | GNOME Mutter lacks `wlr-layer-shell`; XWayland enables transparent always-on-top positioning. |
| Q3 | Should `agentbell emit` fail loudly if overlay is closed? | Print concise warning and exit `0` when `--best-effort` is set (default for hooks), or non-zero when `--strict` is passed | Prevents broken terminal agent hooks when the user intentionally closed the overlay. |
| Q4 | System tray icon in MVP? | Deferred to follow-up spec | Avoids requiring `libayatana-appindicator3-dev` on fresh Linux machines during initial setup. |

## Edge Cases
- Multiple terminal agents running concurrently (each has a distinct `session_id`; overlay shows all active/done sessions sorted by recency).
- Re-emitting `done` after `running` triggers the bell animation and chime; repeated identical `done` updates should not spam audio.
- Oversized HTTP body (>8 KB) or malformed JSON returns `413` / `400` without crashing the daemon.

## Assumptions
- Rust (`rustc`, `cargo`), Bun, Node.js, and Linux GTK3 + WebKit2GTK 4.1 headers are available on the dev machine.
