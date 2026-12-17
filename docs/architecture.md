# Architecture

`agentbell` is a lightweight desktop companion and CLI toolkit that notifies you with an animated floating overlay when a terminal AI agent finishes a prompt, requests input, or errors out.

## System Flow

```text
Terminal AI CLI (Antigravity / Claude Code / Gemini / Codex / wrap)
  -> agentbell CLI (`crates/cli`)
     -> HTTP POST http://127.0.0.1:47821/v1/events
        -> Overlay Local Server (`apps/overlay/src-tauri/src/server.rs`)
           -> In-Memory SessionStore (`apps/overlay/src-tauri/src/store.rs`)
              -> Tauri Event (`agentbell://sessions`)
                 -> Floating Pill UI (`apps/overlay/src/App.tsx`) + Web Audio Chime
```

## Workspace Layers & Ownership

| Layer | Path | Responsibility |
|---|---|---|
| Shared Protocol | `crates/protocol` | `AgentState`, `AgentEvent`, `SessionSnapshot`, `HealthResponse`, validation, default port (`47821`) |
| CLI Client | `crates/cli` | Fast binary (`agentbell`) for `emit`, `status`, `dismiss`, `wrap`, and `hook-snippet` |
| Overlay Daemon | `apps/overlay/src-tauri` | Tauri v2 window lifecycle, `127.0.0.1` HTTP server (`tiny_http`), thread-safe `SessionStore`, Tauri commands & event emitter |
| Overlay UI | `apps/overlay/src` | Transparent, frameless floating pill with state-driven bell animations, multi-session list, dismiss controls, and synthesized chime |
| Scripts | `scripts/` | Linux Wayland/XWayland launcher (`run-linux.sh`) and doc link checker (`check-docs.mjs`) |

## Dependency Direction

```text
crates/cli             -> crates/protocol
apps/overlay/src-tauri -> crates/protocol
apps/overlay/src       -> Tauri IPC (`invoke` / `listen`) matching `crates/protocol` JSON schema
```

- `crates/protocol` must **never** depend on `crates/cli`, `tauri`, or UI tooling.
- `crates/cli` must stay free of heavy async/TLS runtimes so hook invocations complete in a few milliseconds.

## Platform Notes (Linux First, Cross-Platform Ready)

| Platform | Overlay Strategy | Notes |
|---|---|---|
| Linux (GNOME Wayland) | Tauri v2 via XWayland (`GDK_BACKEND=x11`) | GNOME Mutter restricts native Wayland self-positioning and always-on-top; `scripts/run-linux.sh` sets `GDK_BACKEND=x11` automatically. |
| Linux (X11 / wlroots) | Tauri v2 native transparent always-on-top | Works out of the box. |
| macOS / Windows | Tauri v2 native transparent always-on-top | Same codebase; platform polish and installers planned after Linux MVP. |

## Architecture Decision Records (ADRs)

Key architectural decisions are recorded in [ADRs](adr/README.md):

- [ADR-001: Tauri v2 Floating Overlay with XWayland Fallback on Linux](adr/ADR-001-tauri-overlay-and-xwayland.md)
- [ADR-002: Localhost HTTP JSON Protocol and Pluggable CLI Adapters](adr/ADR-002-local-http-protocol-and-adapters.md)
