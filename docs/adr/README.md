# Architecture Decision Records (ADRs)

Directory housing architectural choices and technical designs for `agentbell`.

- [ADR-001: Tauri v2 Floating Overlay with XWayland Fallback on Linux](./ADR-001-tauri-overlay-and-xwayland.md) — why Tauri v2 was chosen over Electron/native toolkits and how GNOME Wayland is handled.
- [ADR-002: Localhost HTTP JSON Protocol and Pluggable CLI Adapters](./ADR-002-local-http-protocol-and-adapters.md) — why CLI hooks and wrappers communicate with the overlay over a loopback HTTP JSON API.

New ADRs should record a context, a decision, a consequence, and a status.
