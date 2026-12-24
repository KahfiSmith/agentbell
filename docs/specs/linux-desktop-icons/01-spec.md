# 01 — Specification: Linux Desktop Icons

- **Status:** Verified
- **Owner:** Codex
- **Date:** 2026-12-24

## Problem & Goal
The release installer creates AgentBell launchers without an icon, and release archives omit the icon asset. GNOME displays a generic application icon. The runtime Linux autostart writer also omits `Icon=`. Make the Linux app icon survive installation, updates, and autostart changes.

## Scope
- **In scope:** Package AgentBell's existing PNG, install it into the user icon theme, and reference it from both Linux desktop entries and runtime autostart.
- **Out of scope:** Redesigning the icon, changing tray graphics, macOS/Windows packaging, and Burnly source code. The installed Burnly AppImage launcher is repaired locally from its embedded icon.

## Acceptance Criteria
- [x] AC-1: Linux release archive packages the PNG and release installer installs it when present.
- [x] AC-2: Linux release and source installers write `Icon=agentbell` in application and autostart launchers.
- [x] AC-3: Runtime autostart writes `Icon=agentbell`.
- [x] AC-4: Local AgentBell and Burnly launchers resolve to their own icons.

## Contract Impact
- **Local Protocol / HTTP API:** None.
- **CLI Interface:** None.
- **Overlay UI / Tauri IPC:** No IPC change; Linux desktop integration only.

## Security Requirements
- **Network Surface:** No change.
- **Input Validation:** No change.
- **Privacy & Dotfiles:** Use an icon from the checked-in repo or installed Burnly AppImage; back up existing local launchers before changing them.
