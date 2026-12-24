# 05 — Evidence: Linux Desktop Icons

## Verification Commands
| Command | Result | Notes |
|---|---|---|
| `bun run verify:all` | PASS | 36 Rust tests, Rust formatting, docs, Clippy, UI typecheck, and Vite build. |
| `sh -n scripts/install.sh` | PASS | Release installer syntax. |
| `bash -n scripts/install-linux.sh` | PASS | Source installer syntax. |
| `desktop-file-validate` on four local launchers | PASS | Only existing multi-category hints for application launchers. |
| `gtk-update-icon-cache -f ~/.local/share/icons/hicolor` | PASS | Cache refreshed. |
| `update-desktop-database ~/.local/share/applications` | PASS | Desktop database refreshed. |
| `sha256sum` for source and installed icons | PASS | AgentBell and Burnly installed PNGs match their sources. |
| `git diff --check` | PASS | No whitespace errors in the code diff. |

## Behavioral Evidence
- **Happy path:** Local AgentBell and Burnly application and autostart entries contain `Icon=agentbell` or `Icon=burnly`. Both 128×128 PNGs are installed in the user hicolor theme. The Linux autostart renderer test now asserts its icon field.
- **Error path:** Release installer warns and continues if an older checksummed archive has no PNG; it still installs binaries.

## Security Sign-Off
- [x] HTTP protocol and loopback binding unchanged.
- [x] No prompt, output, environment variable, or secret capture added.
- [x] Four local desktop entries backed up before editing.
- [x] Burnly AppImage untouched; icon extracted from its embedded asset.
- [x] Architecture reference updated.

## Residual Risks / Follow-ups
- No tagged release was produced, so the archive and release installer were inspected and syntax checked but not exercised end to end.
- GNOME may need a session refresh before it redraws icons already cached in its app grid.
- macOS and Windows desktop appearance was not tested on those operating systems. macOS release packaging is currently disabled and this fix does not change it.
