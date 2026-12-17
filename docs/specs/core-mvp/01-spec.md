# 01 — Specification: Core MVP (Protocol, CLI, Animated Overlay)

- **Status:** Verified (Linux MVP)
- **Owner:** Kahfi Smith / Antigravity
- **Date:** 2026-12-17

## Problem & Goal
Developers running terminal-based AI agents (Antigravity CLI, Claude Code, Gemini CLI, Codex, etc.) frequently switch to browsers, editors, or chat apps while waiting for a response and lose track of when the agent finishes or pauses for approval.

`agentbell` solves this with a lightweight, animated, always-on-top floating bell overlay paired with a universal CLI so any terminal agent can signal `running`, `needs_input`, `done`, or `error`.

## Scope
- **In scope:**
  - Shared Rust protocol crate (`crates/protocol`) with event validation and state definitions.
  - Fast Rust CLI (`crates/cli`) supporting `emit`, `status`, `dismiss`, `wrap`, and `hook-snippet`.
  - Tauri v2 floating overlay app (`apps/overlay`) with embedded `127.0.0.1` HTTP server, in-memory multi-session store, animated floating bell pill UI, and Web Audio synthesized chime.
  - Linux-first launch script (`scripts/run-linux.sh`) handling GNOME Wayland via XWayland fallback.
  - Full repository documentation (`docs/`, ADRs, SDD templates, CI workflow, `docs:check`).
- **Out of scope (future specs):**
  - Automatic dotfile mutation (`agentbell setup --apply`).
  - System tray icon (requires optional `libayatana-appindicator3` on Linux).
  - Signed macOS/Windows installers and Homebrew/AUR packaging.

## Acceptance Criteria
- [ ] AC-1: `crates/protocol` validates `AgentEvent` payloads and rejects empty/oversized fields.
- [ ] AC-2: `agentbell emit`, `status`, `dismiss`, `wrap`, and `hook-snippet` work from the terminal and handle offline daemon gracefully.
- [ ] AC-3: `apps/overlay` runs an embedded `127.0.0.1` HTTP server (`GET /v1/health`, `POST /v1/events`, `GET /v1/sessions`, `DELETE /v1/sessions/:id`) and emits `agentbell://sessions` updates to the WebView.
- [ ] AC-4: The floating pill UI animates distinctly per state (`running`, `needs_input`, `done`, `error`), supports multi-session display, click-to-dismiss, drag-to-move, and muteable synthesized chime.
- [ ] AC-5: `bun run verify:all` passes cleanly (Rust fmt, tests, clippy, docs check, UI typecheck, UI build).

## Contract Impact
- **Local Protocol / HTTP API:** Introduces `/v1/health`, `/v1/events`, `/v1/sessions`, `/v1/sessions/:id` on `127.0.0.1:47821`.
- **CLI Interface:** Introduces `agentbell` binary with 5 subcommands.
- **Overlay UI / Tauri IPC:** Introduces Tauri commands `get_sessions`, `dismiss_session`, `clear_done` and event `agentbell://sessions`.

## Security Requirements
- **Network Surface:** Bind strictly to `127.0.0.1`.
- **Input Validation:** Cap HTTP body at 8 KB, validate field lengths, cap stored sessions at 32.
- **Privacy & Dotfiles:** Never capture prompt contents; `hook-snippet` is read-only.
