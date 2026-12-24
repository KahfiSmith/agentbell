# 02 — Clarification: Linux Desktop Icons

## Open Questions & Decisions
| # | Question | Decision | Rationale |
|---|---|---|---|
| Q1 | Which AgentBell icon? | Existing `apps/overlay/src-tauri/icons/icon.png`. | Already used by source installer and matches current branding. |
| Q2 | How should the release installer obtain it? | Include `agentbell.png` in the checksummed archive. | Keeps the icon version matched to the binary and avoids an extra download. |
| Q3 | Which Burnly icon? | Extract `usr/share/icons/hicolor/128x128/apps/burnly.png` from the installed AppImage. | Uses Burnly's own embedded artwork. |

## Edge Cases
- Older release archives lack `agentbell.png`; the updated installer warns and still installs the binaries.
- Existing local launchers must be backed up before editing.
- Desktop caches may need to refresh before GNOME displays changed icons.

## Assumptions
- The requested Burnly is the installed `~/.local/share/burnly/Burnly.AppImage` on this Fedora workstation.
