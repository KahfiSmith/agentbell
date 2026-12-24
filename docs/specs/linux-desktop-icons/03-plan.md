# 03 — Technical Plan: Linux Desktop Icons

## Files to Modify
| Action | Path | Purpose |
|---|---|---|
| Modify | `.github/workflows/release.yml` | Include the PNG in Linux archives. |
| Modify | `scripts/install.sh` | Install PNG and add `Icon=` to Linux desktop files. |
| Modify | `apps/overlay/src-tauri/src/autostart.rs` | Add `Icon=` to runtime autostart and assert it in the renderer test. |
| Modify | `docs/architecture.md` | Document desktop icon packaging. |
| Create | `docs/specs/linux-desktop-icons/` | Record spec, plan, tasks, and evidence. |

## Data & Control Flow
Release archive carries the existing PNG. The installer copies it to the user hicolor icon theme, then writes desktop entries referring to `agentbell`. Runtime autostart uses the same icon name. Separately, extract Burnly's embedded PNG locally and repair its two launcher files.

## Security Threat & Mitigation Check
- **Loopback & Port Binding:** No change.
- **Input Validation & Bounds:** No change.
- **Data Exposure & Logging:** No new data handling.
- **Dotfile / System Safety:** Back up local desktop entries; do not alter Burnly's AppImage.

## Verification Plan
- Run `bun run verify:all`, `sh -n scripts/install.sh`, `desktop-file-validate` on local launchers, and check installed icon hashes.
- Check archive packaging and installer paths by source inspection; no tagged release is published in this task.
