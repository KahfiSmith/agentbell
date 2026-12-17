# CLI Adapters & Multi-Agent Integration

`agentbell` is designed to work with any terminal AI agent without coupling the overlay UI to a specific tool.

## Integration Modes

1. **One-Command Auto-Setup (`agentbell setup`) — Recommended:**
   ```bash
   agentbell setup
   ```
   Automatically detects installed AI CLIs (`~/.gemini/config/hooks.json` for Antigravity CLI, `~/.claude/settings.json` for Claude Code), asks for confirmation, creates a `.agentbell.bak` backup, and safely merges AgentBell hooks. Use `agentbell setup --uninstall` to remove cleanly or `--dry-run` to preview.
2. **Hook Snippets (`agentbell hook-snippet <cli>`):** Read-only copy-pasteable configuration for manual setup.
3. **Universal Wrapper (`agentbell wrap`):** For any CLI or long-running command without hooks, wrap it:
   ```bash
   agentbell wrap --agent my-cli --label "refactor" -- <command> [args...]
   ```
   `wrap` emits `running` before spawning the child process, forwards stdin/stdout/stderr transparently, and emits `done` (exit code 0) or `error` (non-zero exit) when the process finishes.

## Supported Snippets (`agentbell hook-snippet <cli>`)

Use `agentbell hook-snippet <target>` to print ready-to-paste configuration without mutating your dotfiles automatically:

| Target | Command | Notes |
|---|---|---|
| `antigravity` | `agentbell hook-snippet antigravity` | Prints shell commands for Antigravity CLI turn/stop hooks |
| `claude` | `agentbell hook-snippet claude` | Prints `settings.json` hook block (`Stop` / `Notification`) for Claude Code |
| `gemini` | `agentbell hook-snippet gemini` | Prints hook snippet for Gemini CLI |
| `generic` | `agentbell hook-snippet generic` | Prints shell function / `wrap` usage for any CLI (Codex, OpenCode, Aider, etc.) |

## Adding a New CLI Adapter

1. Keep the overlay untouched—every adapter emits standard `AgentEvent` payloads via `agentbell emit`.
2. Add a snippet variant in `crates/cli/src/main.rs` (or a dedicated `adapters` module as the list grows).
3. Document the adapter in this file and add unit tests verifying the emitted command flags.
