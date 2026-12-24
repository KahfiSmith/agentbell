use clap::ValueEnum;
use serde_json::{json, Map, Value};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SetupTarget {
    Auto,
    Antigravity,
    Claude,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConcreteTarget {
    Antigravity,
    Claude,
}

impl ConcreteTarget {
    fn display_name(self) -> &'static str {
        match self {
            Self::Antigravity => "Antigravity CLI",
            Self::Claude => "Claude Code",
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
        }
    }

    fn detect_dir(self, home: &Path) -> PathBuf {
        match self {
            Self::Antigravity => home.join(".gemini").join("config"),
            Self::Claude => home.join(".claude"),
        }
    }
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
            "Tip: pass --target antigravity or --target claude, or use `agentbell wrap -- <cmd>`."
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
        SetupTarget::Auto => [ConcreteTarget::Antigravity, ConcreteTarget::Claude]
            .into_iter()
            .filter(|t| t.detect_dir(home).exists())
            .collect(),
    }
}

fn apply_to_file(target: ConcreteTarget, path: &Path, uninstall: bool) -> Result<(), String> {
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
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create dir {}: {e}", parent.display()))?;
    }

    if path.exists() {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let backup = path.with_extension(format!("json.{ts}.agentbell.bak"));
        fs::copy(path, &backup)
            .map_err(|e| format!("backup {} -> {}: {e}", path.display(), backup.display()))?;
    }

    let pretty = serde_json::to_string_pretty(&root).map_err(|e| format!("serialize JSON: {e}"))?;
    fs::write(path, format!("{pretty}\n")).map_err(|e| format!("write {}: {e}", path.display()))?;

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

fn remove_agentbell_claude_commands(groups: &mut Vec<Value>) {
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
                .strip_prefix("agentbell emit --agent claude")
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

        remove_agentbell_claude_commands(list);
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
            remove_agentbell_claude_commands(list);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
