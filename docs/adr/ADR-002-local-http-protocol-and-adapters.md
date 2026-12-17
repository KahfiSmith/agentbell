# ADR-002: Localhost HTTP JSON Protocol and Pluggable CLI Adapters

- **Status:** Accepted
- **Date:** 2026-12-17

## Context
`agentbell` must support multiple terminal AI agents (Antigravity CLI, Claude Code, Gemini CLI, Codex, OpenCode, and arbitrary shell commands) across Linux, macOS, and Windows without coupling the overlay app to any single CLI's internals.

## Decision
1. Define a minimal, versioned JSON-over-HTTP protocol (`crates/protocol`) served by the overlay daemon strictly on `127.0.0.1:47821` (configurable via `AGENTBELL_PORT`).
2. Ship a fast, lightweight Rust CLI (`crates/cli`) with no heavy async/TLS dependencies so hook invocations (`agentbell emit`) execute in milliseconds and fail gracefully if the overlay is not running.
3. Support two integration patterns:
   - **Hook snippets (`agentbell hook-snippet <cli>`)** for hook-capable AI CLIs.
   - **Universal command wrapper (`agentbell wrap -- <cmd>`)** for any CLI without hook support.

## Consequences
- Adding support for a new AI CLI requires only a small adapter/snippet, never changes to the overlay UI.
- Any user script, editor plugin, or `curl` call can also trigger `agentbell` directly via `POST /v1/events`.
- Binding strictly to `127.0.0.1` with strict payload bounds keeps the local attack surface minimal.
