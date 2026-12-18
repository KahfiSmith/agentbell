# AgentBell

Animated floating overlay and lightweight CLI companion that rings when your terminal AI agent finishes, needs input, or hits an error—so you can switch windows freely without losing track of background prompts.

Designed to work across AI CLIs (**Antigravity CLI**, **Claude Code**, **Gemini CLI**, **Codex**, **OpenCode**, or any terminal command via `agentbell wrap`) with a **Linux-first** MVP and a cross-platform **Tauri v2 + Rust** architecture.

## Supported AI CLIs & Integration Tiers

`agentbell` works with **any** terminal AI agent or CLI tool through three integration tiers:

1. **One-Command Auto-Setup (`agentbell setup`) — Per-Prompt Alerts**
   - **Antigravity CLI** — installed as an isolated plugin (`~/.gemini/config/plugins/agentbell/`) with `--cli-only` so it never duplicates notifications when using Antigravity Desktop or IDE.
   - **Claude Code** — safely merged into `~/.claude/settings.json` (`Stop` → finished, `Notification` → input needed) with automatic timestamped backups.

2. **Custom Hook / Direct Local API (`agentbell emit` or `POST http://127.0.0.1:47821/v1/events`)**
   - Any hook-capable AI CLI (**Gemini CLI**, **OpenCode**, **Codex**, editor plugins, or `tmux` hooks) can trigger alerts directly without waiting for a built-in adapter:
     ```bash
     agentbell emit --agent gemini --state done --message "Prompt finished"
     ```

3. **Universal Command Wrapper (`agentbell wrap -- <command>`)**
   - Wraps any non-interactive CLI or long-running terminal command (`cargo build`, `npm test`, `docker build`, deploy scripts, etc.) and emits `running` on start and `done`/`error` on exit.
   - *Note:* `agentbell wrap` detects completion when the wrapped process exits. For interactive REPL-style AI CLIs that stay open between prompts, use a lifecycle hook (`agentbell setup` or `agentbell emit`) for per-prompt notifications.

## Architecture Overview

```text
Terminal AI CLI (Antigravity / Claude Code / Gemini / wrap)
  -> agentbell CLI (`emit --cli-only`, `wrap`, `setup`, `settings`)
     -> Local HTTP API (127.0.0.1:47821)
        -> Tauri v2 Background Daemon + System Tray (Rust)
           -> Rounded Toast Notification (`ToastApp`) + Standalone Settings (`SettingsApp`)
              (Built-in Cartoon Buddies or Custom GIF/WebP/PNG + Web Audio chime)
```

## Workspace Layout

- `crates/protocol` — Shared event types (`AgentState`, `AgentEvent`, `AppSettings`, `OverlayPosition`), validation, and constants.
- `crates/cli` — Fast Rust CLI binary (`agentbell`) with `emit` (`--cli-only`), `status`, `dismiss`, `wrap`, `show`, `settings`, `setup`, and `hook-snippet`.
- `apps/overlay` — Cross-platform Tauri v2 background app with System Tray menu, rounded WhatsApp-style toast, standalone Settings window, custom GIF/WebP/PNG storage, and Linux/macOS/Windows login autostart.
- `docs/` — Architecture, protocol, CLI adapters, security rules, ADRs, and Spec-Driven Development records.
- `scripts/` — Linux launcher (`run-linux.sh`), Linux release installer + autostart (`install-linux.sh`), and doc checker (`check-docs.mjs`).

## Quick Start (Linux)

### Prerequisites
- Rust toolchain (`rustc`, `cargo`)
- Node.js + Bun (`bun`)
- Linux GTK3 + WebKit2GTK 4.1 + AppIndicator (`webkit2gtk-4.1`, `gtk+-3.0`, `libsoup-3.0`, `libayatana-appindicator3`)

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

## Releasing (Linux, macOS, Windows)

Pushing a version tag (for example `v0.1.0`) triggers [release.yml](.github/workflows/release.yml), which builds `agentbell` + `agentbell-overlay` for `linux-x86_64`, `macos-arm64`, and `windows-x86_64`, generates `SHA256SUMS.txt`, and creates a Draft GitHub Release ready for review.

```bash
git tag v0.1.0
git push origin v0.1.0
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
