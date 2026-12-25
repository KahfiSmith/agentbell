use clap::ValueEnum;
use serde_json::{json, Map, Value};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SetupTarget {
    Auto,
    Antigravity,
    Claude,
    Gemini,
    Opencode,
    Codex,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConcreteTarget {
    Antigravity,
    Claude,
    Gemini,
    Opencode,
    Codex,
}

impl ConcreteTarget {
    fn display_name(self) -> &'static str {
        match self {
            Self::Antigravity => "Antigravity CLI",
            Self::Claude => "Claude Code",
            Self::Gemini => "Gemini CLI",
            Self::Opencode => "OpenCode",
            Self::Codex => "Codex CLI",
        }
    }

    fn config_path(self, home: &Path) -> PathBuf {
        match self {
            Self::Antigravity => home
                .join(".gemini")
                .join("config")
                .join("plugins")
                .join("agentbell")
                .join("hooks.json"),
            Self::Claude => home.join(".claude").join("settings.json"),
            Self::Gemini => home.join(".gemini").join("settings.json"),
            Self::Opencode => resolve_xdg_config_dir(home)
                .join("opencode")
                .join("plugins")
                .join("agentbell.js"),
            Self::Codex => home.join(".codex").join("config.toml"),
        }
    }

    fn is_detected(self, home: &Path) -> bool {
        match self {
            Self::Antigravity => home.join(".gemini").join("config").exists(),
            Self::Claude => home.join(".claude").exists(),
            // Distinguish Gemini CLI from Antigravity CLI (both share ~/.gemini).
            Self::Gemini => {
                let dir = home.join(".gemini");
                dir.join("settings.json").exists()
                    || dir.join("oauth_creds.json").exists()
                    || dir.join("google_accounts.json").exists()
            }
            Self::Opencode => resolve_xdg_config_dir(home).join("opencode").exists(),
            Self::Codex => home.join(".codex").exists(),
        }
    }
}

fn resolve_xdg_config_dir(home: &Path) -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| home.join(".config"))
}

pub struct SetupOptions {
    pub target: SetupTarget,
    pub yes: bool,
    pub uninstall: bool,
    pub dry_run: bool,
}

pub fn run_setup(opts: SetupOptions) -> Result<(), String> {
    let home = resolve_home_dir()?;
    let targets = resolve_targets(&home, opts.target);

    if targets.is_empty() {
        println!("No supported AI CLI config directories detected.");
        println!(
            "Tip: pass --target <antigravity|claude|gemini|opencode|codex>, or use `agentbell wrap -- <cmd>`."
        );
        return Ok(());
    }

    let action = if opts.uninstall {
        "Remove AgentBell hooks from"
    } else {
        "Install AgentBell hooks into"
    };

    println!("{action}:");
    for t in &targets {
        println!(
            "  - {} ({})",
            t.display_name(),
            t.config_path(&home).display()
        );
    }

    if opts.dry_run {
        println!("\n[dry-run] No files were modified.");
        return Ok(());
    }

    if !opts.yes {
        print!("\nProceed? [y/N]: ");
        io::stdout()
            .flush()
            .map_err(|e| format!("flush stdout: {e}"))?;
        let mut line = String::new();
        io::stdin()
            .read_line(&mut line)
            .map_err(|e| format!("read confirmation: {e}"))?;
        let answer = line.trim().to_ascii_lowercase();
        if answer != "y" && answer != "yes" {
            println!("Cancelled.");
            return Ok(());
        }
    }

    for t in targets {
        let path = t.config_path(&home);
        apply_to_file(t, &path, opts.uninstall)?;
        let verb = if opts.uninstall {
            "Removed"
        } else {
            "Configured"
        };
        println!("✓ {verb} {} ({})", t.display_name(), path.display());
    }

    if !opts.uninstall {
        println!(
            "\nDone! Make sure `agentbell` is on your PATH and `agentbell-overlay` is running."
        );
    }

    Ok(())
}

pub fn report_hooks(target: SetupTarget) -> Result<bool, String> {
    let home = resolve_home_dir()?;
    let targets = resolve_targets(&home, target);
    if targets.is_empty() {
        println!("Hooks: no supported AI CLI configs detected (optional when using wrap).");
        return Ok(true);
    }
    let mut ok = true;
    for target in targets {
        let path = target.config_path(&home);
        let result = read_hook_config(&path).and_then(|raw| hook_is_present(target, &raw));
        let status = match result {
            Ok(true)
                if target == ConcreteTarget::Antigravity
                    && !path.with_file_name("plugin.json").is_file() =>
            {
                ok = false;
                "plugin manifest missing"
            }
            Ok(true) => "configured on disk",
            Ok(false) => {
                ok = false;
                "AgentBell hook not found"
            }
            Err("missing") => {
                ok = false;
                "config file missing"
            }
            Err(message) => {
                ok = false;
                message
            }
        };
        println!("Hook ({}): {status}", target.display_name());
    }
    if !ok {
        println!("Run agentbell setup for the CLI you use, then reopen its session.");
    }
    Ok(ok)
}

fn read_hook_config(path: &Path) -> Result<String, &'static str> {
    const MAX_CONFIG_BYTES: u64 = 1024 * 1024;
    let file = fs::File::open(path).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            "missing"
        } else {
            "config could not be read"
        }
    })?;
    let mut raw = String::new();
    file.take(MAX_CONFIG_BYTES + 1)
        .read_to_string(&mut raw)
        .map_err(|_| "config could not be read")?;
    if raw.len() as u64 > MAX_CONFIG_BYTES {
        return Err("config too large to inspect");
    }
    Ok(raw)
}

fn hook_is_present(target: ConcreteTarget, raw: &str) -> Result<bool, &'static str> {
    match target {
        ConcreteTarget::Opencode => {
            Ok(raw.contains("AgentBellPlugin") && raw.contains("agentbell emit --agent opencode"))
        }
        ConcreteTarget::Codex => Ok(raw
            .lines()
            .take_while(|line| !line.trim_start().starts_with('['))
            .any(|line| {
                line.trim()
                    .strip_prefix("notify")
                    .and_then(|rest| rest.trim_start().strip_prefix('='))
                    .is_some_and(|command| {
                        let command = command.split('#').next().unwrap_or("");
                        command.contains(r#""agentbell""#) && command.contains(r#""codex-notify""#)
                    })
            })),
        _ if raw.trim().is_empty() => Ok(false),
        _ => {
            let original: Value = serde_json::from_str(raw).map_err(|_| "invalid JSON config")?;
            if !original.is_object() {
                return Err("invalid JSON config");
            }
            if target == ConcreteTarget::Antigravity {
                return Ok(["PreInvocation", "Stop"].into_iter().any(|event| {
                    original
                        .get("agentbell")
                        .and_then(|config| config.get(event))
                        .and_then(Value::as_array)
                        .is_some_and(|commands| {
                            commands.iter().any(|item| {
                                item.get("command")
                                    .and_then(Value::as_str)
                                    .is_some_and(|command| {
                                        command.starts_with(
                                            "agentbell emit --cli-only --agent antigravity ",
                                        )
                                    })
                            })
                        })
                }));
            }
            let mut edited = original.clone();
            let remove = if target == ConcreteTarget::Claude {
                remove_claude_hooks
            } else {
                remove_gemini_hooks
            };
            remove(&mut edited).map_err(|_| "invalid hooks config")?;
            Ok(edited != original)
        }
    }
}

fn resolve_home_dir() -> Result<PathBuf, String> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .ok_or_else(|| "could not determine home directory (HOME/USERPROFILE unset)".to_string())
}

fn resolve_targets(home: &Path, target: SetupTarget) -> Vec<ConcreteTarget> {
    match target {
        SetupTarget::Antigravity => vec![ConcreteTarget::Antigravity],
        SetupTarget::Claude => vec![ConcreteTarget::Claude],
        SetupTarget::Gemini => vec![ConcreteTarget::Gemini],
        SetupTarget::Opencode => vec![ConcreteTarget::Opencode],
        SetupTarget::Codex => vec![ConcreteTarget::Codex],
        SetupTarget::Auto => [
            ConcreteTarget::Antigravity,
            ConcreteTarget::Claude,
            ConcreteTarget::Gemini,
            ConcreteTarget::Opencode,
            ConcreteTarget::Codex,
        ]
        .into_iter()
        .filter(|t| t.is_detected(home))
        .collect(),
    }
}

fn backup_file(path: &Path, ext_prefix: &str) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let backup = path.with_extension(format!("{ext_prefix}.{ts}.agentbell.bak"));
    fs::copy(path, &backup)
        .map_err(|e| format!("backup {} -> {}: {e}", path.display(), backup.display()))?;
    Ok(())
}

fn apply_to_file(target: ConcreteTarget, path: &Path, uninstall: bool) -> Result<(), String> {
    match target {
        ConcreteTarget::Opencode => return apply_opencode_plugin(path, uninstall),
        ConcreteTarget::Codex => return apply_codex_config(path, uninstall),
        ConcreteTarget::Antigravity | ConcreteTarget::Claude | ConcreteTarget::Gemini => {}
    }

    let mut root: Value = if path.exists() {
        let raw = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        if raw.trim().is_empty() {
            Value::Object(Map::new())
        } else {
            serde_json::from_str(&raw).map_err(|e| format!("parse {}: {e}", path.display()))?
        }
    } else {
        if uninstall {
            return Ok(());
        }
        Value::Object(Map::new())
    };

    match target {
        ConcreteTarget::Antigravity => {
            if uninstall {
                if let Some(plugin_dir) = path.parent() {
                    if plugin_dir.exists() {
                        fs::remove_dir_all(plugin_dir).map_err(|e| {
                            format!("remove plugin dir {}: {e}", plugin_dir.display())
                        })?;
                    }
                }
                return Ok(());
            } else {
                if let Some(plugin_dir) = path.parent() {
                    fs::create_dir_all(plugin_dir)
                        .map_err(|e| format!("create dir {}: {e}", plugin_dir.display()))?;
                    let manifest_path = plugin_dir.join("plugin.json");
                    let manifest = serde_json::to_string_pretty(&json!({
                        "name": "agentbell",
                        "description": "Rings the AgentBell floating overlay when prompts start and finish.",
                        "repository": "https://github.com/KahfiSmith/agentbell"
                    }))
                    .map_err(|e| format!("serialize plugin.json: {e}"))?;
                    fs::write(&manifest_path, format!("{manifest}\n"))
                        .map_err(|e| format!("write {}: {e}", manifest_path.display()))?;
                }
                merge_antigravity_hook(&mut root)?;
            }
        }
        ConcreteTarget::Claude => {
            if uninstall {
                remove_claude_hooks(&mut root)?;
            } else {
                merge_claude_hooks(&mut root)?;
            }
        }
        ConcreteTarget::Gemini => {
            if uninstall {
                remove_gemini_hooks(&mut root)?;
            } else {
                merge_gemini_hooks(&mut root)?;
            }
        }
        ConcreteTarget::Opencode | ConcreteTarget::Codex => unreachable!(),
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create dir {}: {e}", parent.display()))?;
    }

    backup_file(path, "json")?;

    let pretty = serde_json::to_string_pretty(&root).map_err(|e| format!("serialize JSON: {e}"))?;
    fs::write(path, format!("{pretty}\n")).map_err(|e| format!("write {}: {e}", path.display()))?;

    Ok(())
}

const OPENCODE_PLUGIN_JS: &str = r#"// Installed by `agentbell setup --target opencode`
export const AgentBellPlugin = async ({ $ }) => {
  return {
    event: async ({ event }) => {
      try {
        if (event.type === "session.idle") {
          await $`agentbell emit --agent opencode --session opencode --state done --message "Prompt finished"`.quiet().nothrow();
        } else if (event.type === "permission.asked") {
          await $`agentbell emit --agent opencode --session opencode --state needs_input --message "Awaiting input"`.quiet().nothrow();
        } else if (event.type === "session.error") {
          await $`agentbell emit --agent opencode --session opencode --state error --message "Session error"`.quiet().nothrow();
        }
      } catch {
        // Never interrupt OpenCode if AgentBell is unavailable.
      }
    },
  };
};
"#;

fn apply_opencode_plugin(path: &Path, uninstall: bool) -> Result<(), String> {
    if uninstall {
        if path.exists() {
            fs::remove_file(path).map_err(|e| format!("remove {}: {e}", path.display()))?;
        }
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create dir {}: {e}", parent.display()))?;
    }
    fs::write(path, OPENCODE_PLUGIN_JS).map_err(|e| format!("write {}: {e}", path.display()))?;
    Ok(())
}

const CODEX_NOTIFY_LINE: &str = r#"notify = ["agentbell", "codex-notify"]"#;

fn merge_codex_toml(raw: &str) -> Result<String, String> {
    let mut lines: Vec<String> = raw.lines().map(str::to_string).collect();
    let first_table_idx = lines
        .iter()
        .position(|line| line.trim_start().starts_with('['))
        .unwrap_or(lines.len());

    if let Some(idx) = lines[..first_table_idx].iter().position(|line| {
        let trimmed = line.trim_start();
        !trimmed.starts_with('#')
            && trimmed
                .strip_prefix("notify")
                .is_some_and(|rest| rest.trim_start().starts_with('='))
    }) {
        if lines[idx].contains("agentbell") {
            lines[idx] = CODEX_NOTIFY_LINE.to_string();
        } else {
            return Err(
                "~/.codex/config.toml already has a custom top-level `notify` entry; remove or chain it manually to avoid overwriting"
                    .to_string(),
            );
        }
    } else {
        lines.insert(first_table_idx, CODEX_NOTIFY_LINE.to_string());
        if first_table_idx < lines.len().saturating_sub(1)
            && !lines[first_table_idx + 1].trim().is_empty()
        {
            lines.insert(first_table_idx + 1, String::new());
        }
    }

    Ok(format!("{}\n", lines.join("\n")))
}

fn remove_codex_toml(raw: &str) -> String {
    let first_table_idx = raw
        .lines()
        .position(|line| line.trim_start().starts_with('['))
        .unwrap_or(usize::MAX);

    let lines: Vec<&str> = raw
        .lines()
        .enumerate()
        .filter(|(idx, line)| {
            if *idx >= first_table_idx {
                return true;
            }
            let trimmed = line.trim_start();
            let is_notify = !trimmed.starts_with('#')
                && trimmed
                    .strip_prefix("notify")
                    .is_some_and(|rest| rest.trim_start().starts_with('='));
            !(is_notify && trimmed.contains("agentbell"))
        })
        .map(|(_, line)| line)
        .collect();

    if lines.is_empty() {
        String::new()
    } else {
        format!("{}\n", lines.join("\n"))
    }
}

fn apply_codex_config(path: &Path, uninstall: bool) -> Result<(), String> {
    let raw = if path.exists() {
        fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?
    } else {
        if uninstall {
            return Ok(());
        }
        String::new()
    };

    let updated = if uninstall {
        remove_codex_toml(&raw)
    } else {
        merge_codex_toml(&raw)?
    };

    if updated == raw {
        return Ok(());
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create dir {}: {e}", parent.display()))?;
    }
    backup_file(path, "toml")?;
    fs::write(path, updated).map_err(|e| format!("write {}: {e}", path.display()))?;
    Ok(())
}

fn merge_antigravity_hook(root: &mut Value) -> Result<(), String> {
    let obj = root
        .as_object_mut()
        .ok_or_else(|| "hooks.json root must be a JSON object".to_string())?;

    obj.insert(
        "agentbell".to_string(),
        json!({
            "PreInvocation": [
                {
                    "type": "command",
                    "command": "agentbell emit --cli-only --agent antigravity --session antigravity --state running --message \"Generating...\" && echo {}",
                    "timeout": 5
                }
            ],
            "Stop": [
                {
                    "type": "command",
                    "command": "agentbell emit --cli-only --agent antigravity --session antigravity --state done --message \"Prompt finished\" && echo {}",
                    "timeout": 5
                }
            ]
        }),
    );
    Ok(())
}

#[cfg(test)]
fn remove_antigravity_hook(root: &mut Value) -> Result<(), String> {
    let obj = root
        .as_object_mut()
        .ok_or_else(|| "hooks.json root must be a JSON object".to_string())?;
    obj.remove("agentbell");
    Ok(())
}

const CLAUDE_DONE_CMD: &str =
    "agentbell emit --agent claude --session \"claude-$PPID\" --state done --message \"Prompt finished\"";
const CLAUDE_INPUT_CMD: &str =
    "agentbell emit --agent claude --session \"claude-$PPID\" --state needs_input --message \"Awaiting input\"";

fn remove_agentbell_hook_commands(groups: &mut Vec<Value>, prefix: &str) {
    groups.retain_mut(|group| {
        let Some(commands) = group.get_mut("hooks").and_then(Value::as_array_mut) else {
            return true;
        };
        let original_len = commands.len();
        commands.retain(|item| {
            let Some(command) = item.get("command").and_then(Value::as_str) else {
                return true;
            };
            !command
                .trim_start()
                .strip_prefix(prefix)
                .is_some_and(|suffix| suffix.is_empty() || suffix.starts_with(char::is_whitespace))
        });
        !commands.is_empty() || original_len == 0
    });
}

fn merge_claude_hooks(root: &mut Value) -> Result<(), String> {
    let obj = root
        .as_object_mut()
        .ok_or_else(|| "settings.json root must be a JSON object".to_string())?;
    let hooks = obj
        .entry("hooks")
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or_else(|| "'hooks' in settings.json must be a JSON object".to_string())?;

    for (event, cmd) in [
        ("Stop", CLAUDE_DONE_CMD),
        ("Notification", CLAUDE_INPUT_CMD),
    ] {
        let list = hooks
            .entry(event)
            .or_insert_with(|| Value::Array(Vec::new()))
            .as_array_mut()
            .ok_or_else(|| format!("'hooks.{event}' must be a JSON array"))?;

        remove_agentbell_hook_commands(list, "agentbell emit --agent claude");
        list.push(json!({
            "hooks": [
                {
                    "type": "command",
                    "command": cmd
                }
            ]
        }));
    }
    Ok(())
}

fn remove_claude_hooks(root: &mut Value) -> Result<(), String> {
    let Some(hooks) = root.get_mut("hooks").and_then(|h| h.as_object_mut()) else {
        return Ok(());
    };
    for event in ["Stop", "Notification"] {
        if let Some(list) = hooks.get_mut(event).and_then(|v| v.as_array_mut()) {
            remove_agentbell_hook_commands(list, "agentbell emit --agent claude");
        }
    }
    Ok(())
}

// Gemini CLI expects valid JSON on stdout from command hooks and timeouts in milliseconds.
const GEMINI_RUNNING_CMD: &str =
    "agentbell emit --agent gemini --session \"gemini-$PPID\" --state running --message \"Generating...\" && echo {}";
const GEMINI_DONE_CMD: &str =
    "agentbell emit --agent gemini --session \"gemini-$PPID\" --state done --message \"Prompt finished\" && echo {}";
const GEMINI_INPUT_CMD: &str =
    "agentbell emit --agent gemini --session \"gemini-$PPID\" --state needs_input --message \"Awaiting input\" && echo {}";

fn merge_gemini_hooks(root: &mut Value) -> Result<(), String> {
    let obj = root
        .as_object_mut()
        .ok_or_else(|| "settings.json root must be a JSON object".to_string())?;
    let hooks = obj
        .entry("hooks")
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or_else(|| "'hooks' in settings.json must be a JSON object".to_string())?;

    for (event, name, cmd) in [
        ("BeforeAgent", "agentbell-running", GEMINI_RUNNING_CMD),
        ("AfterAgent", "agentbell-done", GEMINI_DONE_CMD),
        ("Notification", "agentbell-input", GEMINI_INPUT_CMD),
    ] {
        let list = hooks
            .entry(event)
            .or_insert_with(|| Value::Array(Vec::new()))
            .as_array_mut()
            .ok_or_else(|| format!("'hooks.{event}' must be a JSON array"))?;

        remove_agentbell_hook_commands(list, "agentbell emit --agent gemini");
        list.push(json!({
            "hooks": [
                {
                    "name": name,
                    "type": "command",
                    "command": cmd,
                    "timeout": 5000
                }
            ]
        }));
    }
    Ok(())
}

fn remove_gemini_hooks(root: &mut Value) -> Result<(), String> {
    let Some(hooks) = root.get_mut("hooks").and_then(|h| h.as_object_mut()) else {
        return Ok(());
    };
    for event in ["BeforeAgent", "AfterAgent", "Notification"] {
        if let Some(list) = hooks.get_mut(event).and_then(|v| v.as_array_mut()) {
            remove_agentbell_hook_commands(list, "agentbell emit --agent gemini");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doctor_recognizes_generated_hooks_and_ignores_unrelated_content() {
        for (target, merge) in [
            (
                ConcreteTarget::Antigravity,
                merge_antigravity_hook as fn(&mut Value) -> Result<(), String>,
            ),
            (ConcreteTarget::Claude, merge_claude_hooks),
            (ConcreteTarget::Gemini, merge_gemini_hooks),
        ] {
            let mut config = json!({"unrelated": "agentbell emit"});
            assert_eq!(hook_is_present(target, &config.to_string()), Ok(false));
            merge(&mut config).unwrap();
            assert_eq!(hook_is_present(target, &config.to_string()), Ok(true));
            assert!(hook_is_present(target, "{broken").is_err());
        }
        assert_eq!(
            hook_is_present(ConcreteTarget::Codex, CODEX_NOTIFY_LINE),
            Ok(true)
        );
        assert_eq!(
            hook_is_present(ConcreteTarget::Codex, &format!("# {CODEX_NOTIFY_LINE}")),
            Ok(false)
        );
        assert_eq!(
            hook_is_present(ConcreteTarget::Opencode, OPENCODE_PLUGIN_JS),
            Ok(true)
        );
    }

    #[test]
    fn merges_and_removes_antigravity_hook_preserving_existing() {
        let mut root = json!({
            "existing-hook": {
                "Stop": [{ "type": "command", "command": "echo '{}'" }]
            }
        });

        merge_antigravity_hook(&mut root).unwrap();
        merge_antigravity_hook(&mut root).unwrap();
        assert!(root.get("existing-hook").is_some());
        assert!(root.get("agentbell").is_some());

        remove_antigravity_hook(&mut root).unwrap();
        assert!(root.get("existing-hook").is_some());
        assert!(root.get("agentbell").is_none());
    }

    #[test]
    fn merges_and_removes_claude_hooks_idempotently() {
        let custom_group = json!({
            "matcher": "permission_prompt",
            "hooks": [
                { "type": "command", "command": "echo custom" },
                { "type": "command", "command": "echo agentbell emit --agent claude" }
            ]
        });
        let mut mixed_group = custom_group.clone();
        mixed_group["hooks"]
            .as_array_mut()
            .unwrap()
            .insert(1, json!({ "type": "command", "command": CLAUDE_INPUT_CMD }));
        let mut root = json!({
            "hooks": { "Notification": [mixed_group] }
        });

        let mut uninstall_only = root.clone();
        remove_claude_hooks(&mut uninstall_only).unwrap();
        assert_eq!(
            uninstall_only["hooks"]["Notification"],
            json!([custom_group])
        );

        merge_claude_hooks(&mut root).unwrap();
        merge_claude_hooks(&mut root).unwrap();
        let notifications = root["hooks"]["Notification"].as_array().unwrap();
        assert_eq!(notifications.len(), 2);
        assert_eq!(notifications[0], custom_group);

        remove_claude_hooks(&mut root).unwrap();
        assert_eq!(root["hooks"]["Notification"], json!([custom_group]));
        assert_eq!(root["hooks"]["Stop"], json!([]));
    }

    #[test]
    fn merges_and_removes_gemini_hooks_idempotently() {
        let mut root = json!({});
        merge_gemini_hooks(&mut root).unwrap();
        merge_gemini_hooks(&mut root).unwrap();

        assert_eq!(root["hooks"]["BeforeAgent"].as_array().unwrap().len(), 1);
        assert_eq!(root["hooks"]["AfterAgent"].as_array().unwrap().len(), 1);
        assert_eq!(root["hooks"]["Notification"].as_array().unwrap().len(), 1);

        remove_gemini_hooks(&mut root).unwrap();
        assert_eq!(root["hooks"]["BeforeAgent"], json!([]));
        assert_eq!(root["hooks"]["AfterAgent"], json!([]));
        assert_eq!(root["hooks"]["Notification"], json!([]));
    }

    #[test]
    fn merges_and_removes_codex_notify_preserving_tables() {
        let original = "model = \"gpt-5\"\n\n[tui]\ntheme = \"dark\"\n";
        let merged = merge_codex_toml(original).unwrap();
        let expected_prefix = "model = \"gpt-5\"\n\nnotify = [\"agentbell\", \"codex-notify\"]\n\n[tui]\ntheme = \"dark\"\n";
        assert_eq!(merged, expected_prefix);

        // Idempotent second run
        assert_eq!(merge_codex_toml(&merged).unwrap(), expected_prefix);

        // Uninstall restores cleanly without touching [tui]
        let removed = remove_codex_toml(&merged);
        assert!(!removed.contains("agentbell"));
        assert!(removed.contains("[tui]"));
        assert!(removed.contains("theme = \"dark\""));
    }

    #[test]
    fn codex_merge_refuses_to_overwrite_custom_notify() {
        let custom = "notify = [\"/usr/local/bin/my-hook\"]\n";
        assert!(merge_codex_toml(custom).is_err());
    }
}
