use clap::ValueEnum;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum HookTarget {
    Antigravity,
    Claude,
    Gemini,
    Opencode,
    Codex,
    Generic,
}

pub fn render_snippet(target: HookTarget) -> &'static str {
    match target {
        HookTarget::Antigravity => {
            r#"// Add to ~/.gemini/config/plugins/agentbell/hooks.json (or run `agentbell setup --target antigravity`):
{
  "agentbell": {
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
  }
}"#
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
            r#"// Add to ~/.gemini/settings.json under "hooks" (or run `agentbell setup --target gemini`):
{
  "hooks": {
    "BeforeAgent": [
      {
        "hooks": [
          {
            "name": "agentbell-running",
            "type": "command",
            "command": "agentbell emit --agent gemini --session \"gemini-$PPID\" --state running --message \"Generating...\" && echo {}",
            "timeout": 5000
          }
        ]
      }
    ],
    "AfterAgent": [
      {
        "hooks": [
          {
            "name": "agentbell-done",
            "type": "command",
            "command": "agentbell emit --agent gemini --session \"gemini-$PPID\" --state done --message \"Prompt finished\" && echo {}",
            "timeout": 5000
          }
        ]
      }
    ],
    "Notification": [
      {
        "hooks": [
          {
            "name": "agentbell-input",
            "type": "command",
            "command": "agentbell emit --agent gemini --session \"gemini-$PPID\" --state needs_input --message \"Awaiting input\" && echo {}",
            "timeout": 5000
          }
        ]
      }
    ]
  }
}"#
        }
        HookTarget::Opencode => {
            r#"// Save to ~/.config/opencode/plugins/agentbell.js (or run `agentbell setup --target opencode`):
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
      } catch {}
    },
  };
};"#
        }
        HookTarget::Codex => {
            r#"# Add to top level of ~/.codex/config.toml (or run `agentbell setup --target codex`):
notify = ["agentbell", "codex-notify"]"#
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
