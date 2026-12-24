# 01 — Repository audit fixes

- **Status** Verified

## Problem and acceptance criteria

- Claude setup and uninstall remove only matching AgentBell commands and preserve unrelated commands and group metadata.
- The built-in CLI reads the full session list when its JSON body exceeds the daemon's chunking threshold.
- Implicit `emit` session IDs distinguish projects with the same directory name and stay stable across invocations from each project. Explicit IDs keep their current behavior.
- Saving Settings while a running toast is displayed keeps it visible until a subsequent notification or manual dismissal.
- Overlay placement preserves negative desktop coordinates for monitors to the left or above the origin.

The daemon's HTTP endpoints, payload fields, request validation, loopback binding, and user confirmation and backups for CLI setup stay in place.
