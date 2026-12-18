# 01 — Specification: Cross-Platform Autostart, CI Matrix & Release Workflow

- **Status:** Verified
- **Owner:** Kahfi Smith / Antigravity
- **Date:** 2026-12-18

## Problem & Goal
`agentbell` currently verifies and supports autostart only on Linux. Before publishing `v0.1.0` for Linux, macOS, and Windows users, we need:
1. Native login autostart across **Linux**, **macOS**, and **Windows** (zero extra native dependencies, clean toggle in Settings).
2. A **3-OS GitHub Actions CI matrix** (`ubuntu-latest`, `macos-latest`, `windows-latest`) to verify builds and tests on every push/PR.
3. A **GitHub Releases workflow** (`.github/workflows/release.yml`) triggered on `v*` tags that builds and uploads ready-to-run release archives (`agentbell` CLI + `agentbell-overlay`) for all 3 OSes.

## Scope
- **In scope:**
  - macOS LaunchAgent (`~/Library/LaunchAgents/dev.agentbell.overlay.plist`) and Windows Startup launcher (`%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\AgentBell.vbs`) in `apps/overlay/src-tauri/src/autostart.rs`, with unit tests for all 3 OS renderers.
  - Multi-OS CI matrix in `.github/workflows/ci.yml` (`ubuntu-latest`, `macos-latest`, `windows-latest`).
  - Tag-triggered release workflow in `.github/workflows/release.yml` creating draft GitHub Releases with per-OS archives (`tar.gz` / `zip`) + SHA-256 checksums.
  - Updated `README.md`, `docs/architecture.md`, `docs/README.md`, and `CHANGELOG.md`.
- **Out of scope:**
  - Apple Developer notarization / Windows Authenticode code signing (requires paid certificates; can be layered onto `release.yml` later).

## Acceptance Criteria
- [ ] AC-1: `autostart.rs` implements `is_enabled()` and `set_enabled(bool)` for Linux, macOS, and Windows with unit tests verifying rendered config formats on every platform.
- [ ] AC-2: `.github/workflows/ci.yml` runs docs check, UI typecheck/build, `cargo test --workspace`, and `cargo build` across `ubuntu-latest`, `macos-latest`, and `windows-latest`.
- [ ] AC-3: `.github/workflows/release.yml` builds release `agentbell` + `agentbell-overlay` binaries for all 3 OSes and attaches versioned archives + checksums to a GitHub Release on `v*` tags.
- [ ] AC-4: All local tests, UI builds, and `docs:check` pass with zero compiler warnings.
