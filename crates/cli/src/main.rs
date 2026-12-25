mod client;
mod setup;
mod snippets;
mod update;

use agentbell_protocol::{resolve_port, AgentEvent, AgentState};
use clap::{Parser, Subcommand, ValueEnum};
use setup::{SetupOptions, SetupTarget};
use snippets::HookTarget;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{IsTerminal, Read};
use std::path::Path;
use std::process::{Command, ExitCode};
use update::UpdateOptions;

#[derive(Parser)]
#[command(
    name = "agentbell",
    version,
    about = "Ring your floating desktop overlay when a terminal AI agent finishes."
)]
struct Cli {
    /// Local overlay port (defaults to AGENTBELL_PORT or 47821)
    #[arg(long, global = true)]
    port: Option<u16>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliState {
    Running,
    NeedsInput,
    Done,
    Error,
}

impl From<CliState> for AgentState {
    fn from(value: CliState) -> Self {
        match value {
            CliState::Running => Self::Running,
            CliState::NeedsInput => Self::NeedsInput,
            CliState::Done => Self::Done,
            CliState::Error => Self::Error,
        }
    }
}

#[derive(Subcommand)]
enum Commands {
    /// Emit a session state event to the running overlay
    Emit {
        /// Agent name (e.g. antigravity, claude, gemini, codex)
        #[arg(long, default_value = "agent")]
        agent: String,

        /// Unique session identifier
        #[arg(long)]
        session: Option<String>,

        /// Current agent state
        #[arg(long, value_enum)]
        state: CliState,

        /// Short label (e.g. project or repo name)
        #[arg(long)]
        label: Option<String>,

        /// Optional short status message
        #[arg(long)]
        message: Option<String>,

        /// Exit with non-zero code if the overlay daemon is not running
        #[arg(long)]
        strict: bool,

        /// Skip emitting when hook stdin indicates a Desktop/IDE host (e.g. Antigravity Desktop/IDE)
        #[arg(long)]
        cli_only: bool,
    },

    /// List active sessions currently displayed on the overlay
    Status,

    /// Check the local daemon, autostart, and AI CLI hook configuration
    Doctor {
        /// Which AI CLI to check (defaults to detecting configured CLIs)
        #[arg(long, value_enum, default_value_t = SetupTarget::Auto)]
        target: SetupTarget,
    },

    /// Dismiss a session from the overlay
    Dismiss {
        /// Session ID to dismiss
        session_id: String,
    },

    /// Wrap any CLI command: emits `running` on start and `done`/`error` on exit
    Wrap {
        /// Agent name shown in the overlay
        #[arg(long, default_value = "cli")]
        agent: String,

        /// Unique session identifier (auto-generated if omitted)
        #[arg(long)]
        session: Option<String>,

        /// Short label (defaults to current directory name)
        #[arg(long)]
        label: Option<String>,

        /// Command and arguments to execute
        #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
        command: Vec<String>,
    },

    /// Reveal a preview notification toast
    Show,

    /// Open the standalone AgentBell Settings window
    Settings,

    /// Auto-detect and install (or uninstall) hooks for supported AI CLIs
    Setup {
        /// Which CLI to configure (defaults to auto-detecting installed CLIs)
        #[arg(long, value_enum, default_value_t = SetupTarget::Auto)]
        target: SetupTarget,

        /// Skip confirmation prompt
        #[arg(short = 'y', long)]
        yes: bool,

        /// Remove AgentBell hooks instead of installing them
        #[arg(long)]
        uninstall: bool,

        /// Show planned changes without modifying any files
        #[arg(long)]
        dry_run: bool,
    },

    /// Print copy-pasteable hook snippets for popular AI CLIs
    HookSnippet {
        #[arg(value_enum)]
        target: HookTarget,
    },

    /// Handle a Codex CLI `notify` JSON payload (used by `agentbell setup --target codex`)
    #[command(hide = true)]
    CodexNotify {
        /// JSON payload passed as the final argument by Codex CLI
        payload: Option<String>,
    },

    /// Check for and install the latest AgentBell release from GitHub
    Update {
        /// Only check if a newer version is available without downloading
        #[arg(long)]
        check: bool,

        /// Skip confirmation prompt
        #[arg(short = 'y', long)]
        yes: bool,

        #[arg(long, hide = true)]
        desktop: bool,

        #[arg(long, hide = true, requires_all = ["desktop", "yes"], conflicts_with = "check")]
        expect_version: Option<String>,
    },

    #[command(hide = true)]
    RelaunchOverlay,
}

fn default_label() -> Option<String> {
    std::env::current_dir()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
}

fn default_session_id(agent: &str, directory: Option<&Path>) -> String {
    let Some(directory) = directory else {
        return format!("{agent}-session");
    };
    let mut hasher = DefaultHasher::new();
    directory.hash(&mut hasher);
    format!("{agent}-{:016x}", hasher.finish())
}

fn is_desktop_or_ide_hook_payload(raw_stdin: &str) -> bool {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(raw_stdin) else {
        return false;
    };
    for key in ["transcriptPath", "artifactDirectoryPath"] {
        if let Some(path) = val.get(key).and_then(|v| v.as_str()) {
            let normalized = path.replace('\\', "/");
            if normalized.contains("/antigravity-cli/") {
                return false;
            }
            if normalized.contains("/antigravity/") || normalized.contains("/antigravity-ide/") {
                return true;
            }
        }
    }
    false
}

fn truncate_chars(input: &str, max_chars: usize) -> String {
    let trimmed = input.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = trimmed.chars();
    let collected: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{collected}…")
    } else {
        collected
    }
}

fn parse_codex_notify_event(raw_json: &str) -> AgentEvent {
    let parsed = serde_json::from_str::<serde_json::Value>(raw_json).ok();
    let event_type = parsed
        .as_ref()
        .and_then(|v| v.get("type"))
        .and_then(|v| v.as_str())
        .unwrap_or("agent-turn-complete");

    let (state, fallback_msg) = match event_type {
        "approval-requested" => (AgentState::NeedsInput, "Awaiting approval"),
        _ => (AgentState::Done, "Prompt finished"),
    };

    let cwd_label = parsed
        .as_ref()
        .and_then(|v| v.get("cwd"))
        .and_then(|v| v.as_str())
        .and_then(|p| Path::new(p).file_name())
        .map(|n| n.to_string_lossy().into_owned());

    let session_id = parsed
        .as_ref()
        .and_then(|v| v.get("thread-id"))
        .and_then(|v| v.as_str())
        .map(|id| format!("codex-{id}"))
        .unwrap_or_else(|| default_session_id("codex", std::env::current_dir().ok().as_deref()));

    let message = parsed
        .as_ref()
        .and_then(|v| v.get("last-assistant-message"))
        .and_then(|v| v.as_str())
        .map(|m| truncate_chars(m, 80))
        .filter(|m| !m.is_empty())
        .unwrap_or_else(|| fallback_msg.to_string());

    AgentEvent {
        session_id,
        agent: "codex".to_string(),
        state,
        label: cwd_label.or_else(default_label),
        message: Some(message),
    }
}

fn should_skip_for_cli_only() -> bool {
    let stdin = std::io::stdin();
    if stdin.is_terminal() {
        return false;
    }
    let mut buf = String::new();
    if stdin
        .lock()
        .take(16 * 1024)
        .read_to_string(&mut buf)
        .is_err()
    {
        return false;
    }
    is_desktop_or_ide_hook_payload(&buf)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let port = cli.port.unwrap_or_else(resolve_port);

    match cli.command {
        Commands::Emit {
            agent,
            session,
            state,
            label,
            message,
            strict,
            cli_only,
        } => {
            if cli_only && should_skip_for_cli_only() {
                return ExitCode::SUCCESS;
            }
            let session_id = session.unwrap_or_else(|| {
                default_session_id(&agent, std::env::current_dir().ok().as_deref())
            });
            let event = AgentEvent {
                session_id,
                agent,
                state: state.into(),
                label: label.or_else(default_label),
                message,
            };
            let event = match event.normalized() {
                Ok(e) => e,
                Err(err) => {
                    eprintln!("agentbell: invalid event: {err}");
                    return ExitCode::from(2);
                }
            };
            match client::post_event(port, &event) {
                Ok(_) => ExitCode::SUCCESS,
                Err(err) => {
                    eprintln!("agentbell: {err}");
                    if strict {
                        ExitCode::FAILURE
                    } else {
                        ExitCode::SUCCESS
                    }
                }
            }
        }
        Commands::Status => match client::list_sessions(port) {
            Ok(sessions) => {
                if sessions.is_empty() {
                    println!("No active sessions.");
                } else {
                    for s in sessions {
                        let label = s.label.as_deref().unwrap_or("-");
                        println!("[{}] {} ({}) — {}", s.state, s.agent, label, s.session_id);
                    }
                }
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("agentbell: {err}");
                ExitCode::FAILURE
            }
        },
        Commands::Doctor { target } => {
            let healthy = match client::health(port) {
                Ok(health) => {
                    // The response is local but still untrusted. Keep terminal output single-line.
                    let version: String = health
                        .version
                        .chars()
                        .filter(|c| c.is_ascii_alphanumeric() || ".+-".contains(*c))
                        .take(48)
                        .collect();
                    println!("Daemon (127.0.0.1:{port}): responding ({version})");
                    true
                }
                Err(_) => {
                    println!("Daemon (127.0.0.1:{port}): not responding; open AgentBell and check the configured port.");
                    false
                }
            };
            let autostart = match agentbell_protocol::autostart_file_path() {
                Ok(path) if path.is_file() => "configured on disk",
                Ok(_) => "not configured (optional)",
                Err(_) => "configuration unavailable",
            };
            println!("Autostart: {autostart}");
            let hooks = setup::report_hooks(target).unwrap_or_else(|_| {
                println!("Hooks: could not locate the config directory.");
                false
            });
            ExitCode::from(u8::from(!healthy || !hooks))
        }
        Commands::Dismiss { session_id } => match client::dismiss_session(port, &session_id) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("agentbell: {err}");
                ExitCode::FAILURE
            }
        },
        Commands::Wrap {
            agent,
            session,
            label,
            command,
        } => {
            let session_id = session.unwrap_or_else(|| {
                let pid = std::process::id();
                format!("{agent}-{pid}")
            });
            let resolved_label = label.or_else(default_label);
            let program = &command[0];
            let args = &command[1..];
            let cmd_name = Path::new(program)
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| program.clone());

            if let Ok(start_ev) = (AgentEvent {
                session_id: session_id.clone(),
                agent: agent.clone(),
                state: AgentState::Running,
                label: resolved_label.clone(),
                message: Some(format!("Running {cmd_name}")),
            })
            .normalized()
            {
                let _ = client::post_event(port, &start_ev);
            }

            let status = match Command::new(program).args(args).status() {
                Ok(s) => s,
                Err(err) => {
                    eprintln!("agentbell: failed to spawn '{program}': {err}");
                    if let Ok(err_ev) = (AgentEvent {
                        session_id,
                        agent,
                        state: AgentState::Error,
                        label: resolved_label,
                        message: Some(format!("Failed to start {cmd_name}")),
                    })
                    .normalized()
                    {
                        let _ = client::post_event(port, &err_ev);
                    }
                    return ExitCode::FAILURE;
                }
            };

            let (final_state, msg) = if status.success() {
                (AgentState::Done, format!("{cmd_name} finished"))
            } else {
                let code = status.code().unwrap_or(1);
                (
                    AgentState::Error,
                    format!("{cmd_name} exited with code {code}"),
                )
            };

            if let Ok(end_ev) = (AgentEvent {
                session_id,
                agent,
                state: final_state,
                label: resolved_label,
                message: Some(msg),
            })
            .normalized()
            {
                let _ = client::post_event(port, &end_ev);
            }

            match status.code() {
                Some(code) if (0..=255).contains(&code) => ExitCode::from(code as u8),
                _ if status.success() => ExitCode::SUCCESS,
                _ => ExitCode::FAILURE,
            }
        }
        Commands::Show => match client::show_overlay(port) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("agentbell: {err}");
                ExitCode::FAILURE
            }
        },
        Commands::Settings => match client::open_settings(port) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("agentbell: {err}");
                ExitCode::FAILURE
            }
        },
        Commands::Setup {
            target,
            yes,
            uninstall,
            dry_run,
        } => match setup::run_setup(SetupOptions {
            target,
            yes,
            uninstall,
            dry_run,
        }) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("agentbell: {err}");
                ExitCode::FAILURE
            }
        },
        Commands::HookSnippet { target } => {
            println!("{}", snippets::render_snippet(target));
            ExitCode::SUCCESS
        }
        Commands::CodexNotify { payload } => {
            let event = parse_codex_notify_event(payload.as_deref().unwrap_or(""));
            if let Ok(event) = event.normalized() {
                if let Err(err) = client::post_event(port, &event) {
                    eprintln!("agentbell: {err}");
                }
            }
            ExitCode::SUCCESS
        }
        Commands::Update {
            check,
            yes,
            desktop,
            expect_version,
        } => match update::run_update(UpdateOptions {
            check_only: check,
            yes,
            desktop,
            expect_version,
        }) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("agentbell: {err}");
                ExitCode::FAILURE
            }
        },
        Commands::RelaunchOverlay => match update::relaunch_overlay(port) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("agentbell: {err}");
                ExitCode::FAILURE
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn implicit_session_id_uses_the_full_working_directory() {
        let first = default_session_id("codex", Some(Path::new("team-one/app")));
        let second = default_session_id("codex", Some(Path::new("team-two/app")));
        assert_ne!(first, second);
        assert_eq!(
            first,
            default_session_id("codex", Some(Path::new("team-one/app")))
        );
    }

    #[test]
    fn cli_only_allows_antigravity_cli_and_skips_desktop_or_ide() {
        let cli_payload =
            r#"{"transcriptPath":"/home/u/.gemini/antigravity-cli/brain/1/transcript.jsonl"}"#;
        let desktop_payload =
            r#"{"transcriptPath":"/home/u/.gemini/antigravity/brain/1/transcript.jsonl"}"#;
        let ide_payload = r#"{"artifactDirectoryPath":"/home/u/.gemini/antigravity-ide/brain/1"}"#;

        assert!(!is_desktop_or_ide_hook_payload(cli_payload));
        assert!(is_desktop_or_ide_hook_payload(desktop_payload));
        assert!(is_desktop_or_ide_hook_payload(ide_payload));
        assert!(!is_desktop_or_ide_hook_payload(""));
    }

    #[test]
    fn codex_notify_maps_turn_complete_and_approval_events() {
        let done_payload = r#"{"type":"agent-turn-complete","thread-id":"t1","cwd":"/tmp/my-app","last-assistant-message":"All tests passing!"}"#;
        let done_ev = parse_codex_notify_event(done_payload);
        assert_eq!(done_ev.agent, "codex");
        assert_eq!(done_ev.state, AgentState::Done);
        assert_eq!(done_ev.session_id, "codex-t1");
        assert_eq!(done_ev.label.as_deref(), Some("my-app"));
        assert_eq!(done_ev.message.as_deref(), Some("All tests passing!"));

        let approval_payload = r#"{"type":"approval-requested","cwd":"/tmp/api"}"#;
        let approval_ev = parse_codex_notify_event(approval_payload);
        assert_eq!(approval_ev.state, AgentState::NeedsInput);
        assert_eq!(approval_ev.message.as_deref(), Some("Awaiting approval"));
    }
}
