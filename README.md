# AgentBell

Desktop notification bell that pops up and chimes when your terminal AI agent finishes, needs input, or hits an error—so you can switch windows freely without losing track of background prompts.

Works **100% locally** on Linux, macOS, and Windows (no account, no cloud, no hosting).

## Install

### Quick Install *(prebuilt binaries, no Rust/Bun needed)*

| OS | One-Line Install Command |
| :--- | :--- |
| **Linux / macOS (Apple Silicon and Intel)** | `curl -fsSL https://raw.githubusercontent.com/KahfiSmith/agentbell/master/scripts/install.sh \| sh` |
| **Windows (PowerShell)** | `irm https://raw.githubusercontent.com/KahfiSmith/agentbell/master/scripts/install.ps1 \| iex` |

> Automatically downloads the latest GitHub Release, verifies SHA-256, enables login autostart, and starts **AgentBell** in the background (closing your terminal will **not** close AgentBell).

### Build from Source

Use this path if the latest release does not yet include a binary for your platform.

| OS | Requirements | Install Commands |
| :--- | :--- | :--- |
| **Linux** | Rust, Bun, `webkit2gtk-4.1`, `gtk+-3.0`, `libsoup-3.0`, `libayatana-appindicator3` | `bun run ui:install`<br>`./scripts/install-linux.sh` |
| **macOS** | Xcode Command Line Tools (`xcode-select --install`), Rust, Bun | `bun run ui:install`<br>`./scripts/install-macos.sh` |
| **Windows** | Rust (MSVC), VS C++ Build Tools, WebView2 Runtime, Bun | `bun run ui:install`<br>`powershell -ExecutionPolicy Bypass -File .\scripts\install-windows.ps1` |

### Manual Launch (If Not Running)

| OS | How to Open |
| :--- | :--- |
| **Linux** | Open **AgentBell** from the App Grid, or run `GDK_BACKEND=x11 WEBKIT_DISABLE_COMPOSITING_MODE=1 agentbell-overlay` |
| **macOS** | Open **AgentBell** in Finder under `~/Applications` when the installer includes the launcher, or run `launchctl kickstart "gui/$(id -u)/dev.agentbell.overlay"`. |
| **Windows** | Search for **AgentBell** under **Apps** in Start, or run `%LOCALAPPDATA%\agentbell\bin\agentbell-overlay.exe` |

For existing installs, rerun the installer to register the launcher. On macOS, Quick Install adds the Finder launcher once the release archive includes it.

## Quick Start

1. Check that the **AgentBell icon** is in your **top bar / system tray**.
2. Connect your AI CLIs (then **restart any already-open CLI session** so hooks reload):
   ```bash
   agentbell setup
   ```
3. Send a test notification:
   ```bash
   agentbell emit --agent antigravity --state done --message "AgentBell ready!"
   ```

## Supported AI CLIs

| CLI | Config Path | Command | Events |
| :--- | :--- | :--- | :--- |
| **Antigravity CLI** | `~/.gemini/config/plugins/agentbell/hooks.json` | `agentbell setup --target antigravity` | `PreInvocation`, `Stop` (`--cli-only`) |
| **Claude Code** | `~/.claude/settings.json` | `agentbell setup --target claude` | `Stop`, `Notification` |
| **Gemini CLI** | `~/.gemini/settings.json` | `agentbell setup --target gemini` | `BeforeAgent`, `AfterAgent`, `Notification` |
| **OpenCode** | `~/.config/opencode/plugins/agentbell.js` | `agentbell setup --target opencode` | `session.idle`, `permission.asked`, `session.error` |
| **Codex CLI** | `~/.codex/config.toml` | `agentbell setup --target codex` | `notify` (`agent-turn-complete`, `approval-requested`) |
| **Any other CLI / command** | — | `agentbell emit ...` or `agentbell wrap -- <command>` | Custom hook or exit status |

> Run `agentbell setup` without `--target` to auto-detect all installed CLIs and back up existing configs. Restart running CLI sessions (e.g. `codex` / `codex resume`) after setup so the new hook is loaded.

## Useful Commands

| Command | What It Does |
| :--- | :--- |
| `agentbell setup` | Auto-connect supported AI CLIs. |
| `agentbell setup --target <cli>` | Connect one CLI (`antigravity`, `claude`, `gemini`, `opencode`, `codex`). |
| `agentbell setup --dry-run` | Preview hook changes without editing files. |
| `agentbell setup --uninstall` | Remove AgentBell hooks. |
| `agentbell hook-snippet <target>` | Print hook snippet (`antigravity`, `claude`, `gemini`, `opencode`, `codex`, `generic`). |
| `agentbell settings` | Open the **AgentBell Settings** window. |
| `agentbell show` | Show a preview notification toast. |
| `agentbell emit --agent <name> --state <state>` | Send an alert (`running`, `needs_input`, `done`, `error`). |
| `agentbell wrap -- <command>` | Run any command and notify when it finishes or fails. |
| `agentbell status` | Show active sessions. |
| `agentbell doctor` | Check the daemon, autostart file, and AI CLI hooks. Use `--target codex` (or another supported CLI) to focus the hook check. |
| `agentbell dismiss <session_id>` | Dismiss a session from the overlay. |

## Updating

Open **Settings → Check for updates**. When a newer release is available, choose **Update and restart**. AgentBell verifies the download before installation and then reopens the overlay.

| Situation | Command |
| :--- | :--- |
| **Check for a new version** | `agentbell update --check` |
| **Install latest release** | `agentbell update` |
| **Update from source** *(including macOS)* | Quit from tray → `git pull` → re-run your OS installer |

> Settings and AI CLI hooks are preserved across updates.

---

For contributor docs, architecture, protocol, and security details, see [docs/README.md](docs/README.md).
