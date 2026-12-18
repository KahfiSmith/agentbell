# 03 — Technical Plan: Cross-Platform Autostart, CI Matrix & Release Workflow

## Files to Create / Modify
| Action | Path | Purpose |
|---|---|---|
| Modify | `apps/overlay/src-tauri/src/autostart.rs` | Implement macOS `.plist` and Windows `.vbs` autostart alongside Linux `.desktop` + cross-platform unit tests |
| Modify | `.github/workflows/ci.yml` | Expand CI to `ubuntu-latest`, `macos-latest`, and `windows-latest` matrix |
| Create | `.github/workflows/release.yml` | Build release `agentbell` + `agentbell-overlay` archives + SHA-256 checksums across Linux, macOS, Windows on `v*` tags |
| Modify | `README.md`, `docs/architecture.md`, `docs/README.md`, `CHANGELOG.md` | Document cross-platform autostart, CI matrix, and release process |
