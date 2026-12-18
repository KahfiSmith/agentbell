# 02 — Clarification: Cross-Platform Autostart, CI Matrix & Release Workflow

## Open Questions & Decisions
| # | Question / Ambiguity | Decision | Rationale |
|---|---|---|---|
| Q1 | How to implement Windows autostart without extra registry crates or admin rights? | Write a 1-line silent `.vbs` launcher in `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\AgentBell.vbs` | Works for non-admin users, launches without flashing a console window, zero extra crates, cleanly removable. |
| Q2 | How to implement macOS autostart cleanly? | Write a standard LaunchAgent XML plist to `~/Library/LaunchAgents/dev.agentbell.overlay.plist` with `RunAtLoad=true` | Official macOS user login startup mechanism, no extra dependencies. |
| Q3 | Should `release.yml` publish directly or create a draft release? | Create a **draft** GitHub Release (`draft: true`) | Lets the maintainer review release notes and artifacts before clicking Publish. |
