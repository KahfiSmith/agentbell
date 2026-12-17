use clap::ValueEnum;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum HookTarget {
    Antigravity,
    Claude,
    Gemini,
    Generic,
}

pub fn render_snippet(target: HookTarget) -> &'static str {
    match target {
        HookTarget::Antigravity => {
            r#"# Antigravity CLI hook commands
# Emit when a prompt turn starts:
agentbell emit --agent antigravity --session "${AGENTBELL_SESSION:-antigravity}" --label "$(basename "$PWD")" --state running

# Emit when the agent pauses for input / approval:
agentbell emit --agent antigravity --session "${AGENTBELL_SESSION:-antigravity}" --label "$(basename "$PWD")" --state needs_input

# Emit when the prompt turn finishes:
agentbell emit --agent antigravity --session "${AGENTBELL_SESSION:-antigravity}" --label "$(basename "$PWD")" --state done"#
        }
        HookTarget::Claude => {
            r#"// Add to ~/.claude/settings.json under "hooks":
{
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "agentbell emit --agent claude --session \"claude-$PPID\" --label \"$(basename \"$PWD\")\" --state done"
          }
        ]
      }
    ],
    "Notification": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "agentbell emit --agent claude --session \"claude-$PPID\" --label \"$(basename \"$PWD\")\" --state needs_input"
          }
        ]
      }
    ]
  }
}"#
        }
        HookTarget::Gemini => {
            r#"# Gemini CLI hook snippet
# Trigger on agent turn completion:
agentbell emit --agent gemini --session "gemini-$PPID" --label "$(basename "$PWD")" --state done"#
        }
        HookTarget::Generic => {
            r#"# Universal wrapper for any AI CLI or long-running terminal command:
agentbell wrap --agent codex --label "$(basename "$PWD")" -- codex

# Optional shell helper for ~/.bashrc or ~/.zshrc:
ab() {
  agentbell wrap --agent "${1:-cli}" --label "$(basename "$PWD")" -- "$@"
}"#
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snippets_reference_agentbell_cli() {
        for target in [
            HookTarget::Antigravity,
            HookTarget::Claude,
            HookTarget::Gemini,
            HookTarget::Generic,
        ] {
            assert!(render_snippet(target).contains("agentbell"));
        }
    }
}
