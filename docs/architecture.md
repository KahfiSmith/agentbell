# Architecture

`agentbell` is a lightweight desktop companion and CLI toolkit that notifies you with an animated floating overlay when a terminal AI agent finishes a prompt, requests input, or errors out.

## System Flow

```text
Terminal AI CLI (Antigravity / Claude Code / Gemini / Codex / wrap)
  -> agentbell CLI (`crates/cli`)
     -> HTTP POST http://127.0.0.1:47821/v1/events (or /v1/settings, /v1/show)
        -> Overlay Local Server (`apps/overlay/src-tauri/src/server.rs`)
           -> SessionStore + SettingsStore + Toast Queue and Clock (`store.rs`, `settings.rs`, `lib.rs`)
              -> Tauri Events (`agentbell://toast`, `agentbell://settings`, `agentbell://media`)
                 -> Rounded Toast (`ToastApp.tsx`) + Standalone Settings (`SettingsApp.tsx`) + System Tray
```

## Workspace Layers & Ownership

| Layer | Path | Responsibility |
|---|---|---|
| Shared Protocol | `crates/protocol` | `AgentState`, `AgentEvent`, `SessionSnapshot`, `AppSettings`, `OverlayPosition`, `HealthResponse`, validation, default port (`47821`) |
| CLI Client | `crates/cli` | Fast binary (`agentbell`) for `emit` (`--cli-only`), `status`, `dismiss`, `wrap`, `show`, `settings`, `setup`, and `hook-snippet` |
| Overlay Daemon | `apps/overlay/src-tauri` | Tauri v2 System Tray + dual windows (`overlay` toast & `settings`), `127.0.0.1` HTTP server (`tiny_http`), `SessionStore`, persistent `SettingsStore`, bounded toast queue and elapsed-time countdown, custom media (`media.rs`), cross-platform login autostart (`autostart.rs`) |
| Overlay UI | `apps/overlay/src` | Rounded toast (`ToastApp.tsx`), standalone Settings window (`SettingsApp.tsx`), cartoon themes with custom media (`CartoonStage.tsx`), Minimal theme with status icons (`StatusIcon.tsx`), and synthesized Web Audio chime (`sound.ts`) |
| Scripts | `scripts/` | One-line release installers (`install.sh`, `install.ps1`), per-OS source installers (`install-linux.sh`, `install-macos.sh`, `install-windows.ps1`), Linux dev launcher (`run-linux.sh`), and doc checker (`check-docs.mjs`) |

The system tray uses a dedicated transparent bell mark in `apps/overlay/src-tauri/icons/tray.png`. The application and desktop launchers use the app icon.
The Windows installers create an `AgentBell.lnk` in the current user's Start menu Programs folder. This shortcut launches the overlay and uses the bell icon embedded in its executable.

macOS releases bundle a native `AgentBell.app` launcher with the same bell artwork. Both macOS installers place the bundle in `~/Applications`. The launcher opens Settings through the installed CLI or starts the overlay when the daemon is unavailable.

Linux release archives include `agentbell.png`; the installer places it in the user's hicolor icon theme and both desktop entries reference `Icon=agentbell`. Runtime autostart writes the same icon name. Linux installers restart the overlay at the selected install path and check that it responds before reporting startup. The CLI updater restarts that overlay when it was running and checks its reported version.

The daemon serializes session mutations before handing toast changes to the Tauri main thread. Terminal notifications share an eight-entry pending queue. Rust owns the clock and sends progress to the overlay. On macOS the installers register the LaunchAgent in the signed-in desktop session and check for a response before reporting startup.

Settings groups controls under Notifications, Sound, and Appearance. The theme previews can trigger test alerts. Settings can check GitHub and invoke the installed sibling updater on request. After installation it starts a helper that waits until the old overlay releases the loopback port before opening the new overlay.

Closing Settings hides its window while the daemon keeps running. The tray and CLI reuse that window on the UI thread. On Linux with X11 or XWayland, the overlay refreshes the window's X11 user time and requests activation after showing it.

## Dependency Direction

```text
crates/cli             -> crates/protocol
apps/overlay/src-tauri -> crates/protocol
apps/overlay/src       -> Tauri IPC (`invoke` / `listen`) matching `crates/protocol` JSON schema
```

- `crates/protocol` must **never** depend on `crates/cli`, `tauri`, or UI tooling.
- `crates/cli` must stay free of heavy async/TLS runtimes so hook invocations complete in a few milliseconds.

## Platform Notes (Cross-Platform)

| Platform | Overlay & Autostart Strategy | Notes |
|---|---|---|
| Linux (GNOME Wayland / X11) | Tauri v2 via XWayland (`GDK_BACKEND=x11`) + GTK/Cairo rounded mask + `~/.config/autostart/agentbell.desktop` | Verified live on Fedora GNOME; `scripts/run-linux.sh` and `scripts/install-linux.sh` handle Wayland/XWayland flags automatically. |
| macOS | Tauri v2 native overlay + Menu Bar tray + `~/Library/LaunchAgents/dev.agentbell.overlay.plist` | The release workflow builds Intel and cross-compiles Apple Silicon on Intel macOS runners. The shell installer and CLI updater select the archive for their architecture. Live desktop testing is pending. |
| Windows | Tauri v2 native overlay + System Tray + `%APPDATA%\...\Startup\AgentBell.vbs` | Built & verified in `windows-latest` CI matrix & Release workflow; live desktop testing pending. |

## Architecture Decision Records (ADRs)

Key architectural decisions are recorded in [ADRs](adr/README.md):

- [ADR-001: Tauri v2 Floating Overlay with XWayland Fallback on Linux](adr/ADR-001-tauri-overlay-and-xwayland.md)
- [ADR-002: Localhost HTTP JSON Protocol and Pluggable CLI Adapters](adr/ADR-002-local-http-protocol-and-adapters.md)
