# AgentBell

Animated floating overlay and lightweight CLI companion that rings when your terminal AI agent finishes, needs input, or hits an error—so you can switch windows freely without losing track of background prompts.

Designed to work across AI CLIs (**Antigravity CLI**, **Claude Code**, **Gemini CLI**, **Codex**, **OpenCode**, or any terminal command via `agentbell wrap`) with a **Linux-first** MVP and a cross-platform **Tauri v2 + Rust** architecture.

## Architecture Overview

```text
Terminal AI CLI (Antigravity / Claude Code / Gemini / wrap)
  -> agentbell CLI (hook or wrapper)
     -> Local HTTP API (127.0.0.1:47821)
        -> Tauri v2 Overlay Daemon (Rust)
           -> Animated Floating Pill UI (React + CSS + Web Audio chime)
```

## Workspace Layout

- `crates/protocol` — Shared event types, state machine (`running`, `needs_input`, `done`, `error`), validation, and constants.
- `crates/cli` — Fast, zero-bloat Rust CLI binary (`agentbell`) for emitting events, wrapping commands, and printing hook snippets.
- `apps/overlay` — Cross-platform Tauri v2 floating overlay app (React + TypeScript frontend, Rust daemon + local HTTP server).
- `docs/` — Architecture, protocol, CLI adapters, security rules, ADRs, and Spec-Driven Development records.
- `scripts/` — Linux launcher (`run-linux.sh`) and verification harness (`check-docs.mjs`).

## Quick Start (Linux)

### Prerequisites
- Rust toolchain (`rustc`, `cargo`)
- Node.js + Bun (`bun`)
- Linux GTK3 + WebKit2GTK 4.1 (`webkit2gtk-4.1`, `gtk+-3.0`, `libsoup-3.0`)

### 1. Install frontend dependencies & build
```bash
bun run ui:install
bun run ui:build
cargo build --workspace
```

### 2. Run the floating overlay (or install with autostart)
On Linux (especially GNOME Wayland), use the launcher script:
```bash
./scripts/run-linux.sh
```

Or install optimized release binaries to `~/.local/bin` and enable automatic login startup (`~/.config/autostart/agentbell.desktop`):
```bash
./scripts/install-linux.sh
```

### 3. Send test events from any terminal
```bash
# Mark an agent session as running
cargo run -p agentbell-cli -- emit --agent antigravity --session demo --label "api-refactor" --state running

# Mark it done (triggers green bell ring + chime)
cargo run -p agentbell-cli -- emit --agent antigravity --session demo --label "api-refactor" --state done

# Or wrap any CLI command automatically
cargo run -p agentbell-cli -- wrap --agent generic --label "tests" -- sleep 3
```

### 4. Auto-connect your AI CLIs (Antigravity, Claude Code, etc.)
```bash
# Install `agentbell` globally to ~/.cargo/bin
cargo install --path crates/cli

# Auto-detect installed AI CLIs and configure hooks (with automatic backup)
agentbell setup
```

Or print copy-pasteable hook snippets manually:
```bash
agentbell hook-snippet antigravity
agentbell hook-snippet claude
agentbell hook-snippet gemini
```

## Verification Commands

```bash
bun run docs:check   # Validate docs links, paths, and SDD template
bun run verify:fast  # cargo fmt --check + cargo test + docs:check
bun run verify:all   # verify:fast + clippy + UI typecheck + UI build
```

## Documentation

- [Documentation Index](docs/README.md) — Architecture, protocol, CLI adapters, security, conventions, and SDD workflow (`docs/specs/`).
- [Architecture](docs/architecture.md) — System design, workspace boundaries, and Linux Wayland/XWayland notes.
- [Local Protocol](docs/protocol.md) — Localhost HTTP API contract and event payload rules.
- [CLI Adapters](docs/adapters.md) — Integrating Antigravity CLI, Claude Code, Gemini CLI, and universal wrapping.
- [Security](docs/security.md) — Threat model, loopback-only rules, input bounds, and hook safety.
