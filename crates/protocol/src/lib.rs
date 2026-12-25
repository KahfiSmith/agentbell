mod autostart;
pub use autostart::autostart_file_path;

use serde::{Deserialize, Serialize};
use std::fmt;

pub const DEFAULT_PORT: u16 = 47821;
pub const DEFAULT_HOST: &str = "127.0.0.1";
pub const MAX_BODY_BYTES: usize = 8192;
pub const MAX_SESSION_ID_LEN: usize = 128;
pub const MAX_AGENT_LEN: usize = 64;
pub const MAX_LABEL_LEN: usize = 96;
pub const MAX_MESSAGE_LEN: usize = 240;
pub const MAX_STORED_SESSIONS: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum OverlayPosition {
    #[default]
    TopCenter,
    TopRight,
    BottomRight,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    /// Seconds before a notification toast auto-hides (0 = stay pinned until dismissed)
    pub auto_hide_secs: u64,
    /// Whether to show a toast while an agent is still `running`
    pub show_running: bool,
    /// Screen corner/edge where notifications appear
    pub position: OverlayPosition,
    /// Mute synthesized chime sounds
    pub muted: bool,
    /// Chime sound preset (`soft_bell`, `classic_ding`, `arcade_pop`, `subtle_tick`)
    pub sound_preset: String,
    /// Chime volume percentage (10..=100)
    pub volume: u8,
    /// Notification theme (`bell_buddy`, `mochi_cat`, or `minimal`)
    pub theme: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            auto_hide_secs: 4,
            show_running: false,
            position: OverlayPosition::TopCenter,
            muted: false,
            sound_preset: "soft_bell".to_string(),
            volume: 80,
            theme: "bell_buddy".to_string(),
        }
    }
}

impl AppSettings {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !matches!(self.auto_hide_secs, 0 | 3 | 4 | 7) {
            return Err("auto_hide_secs must be 0, 3, 4, or 7");
        }
        if !(10..=100).contains(&self.volume) {
            return Err("volume must be between 10 and 100");
        }
        if !matches!(
            self.sound_preset.as_str(),
            "soft_bell" | "classic_ding" | "arcade_pop" | "subtle_tick"
        ) {
            return Err("unsupported sound_preset");
        }
        if !matches!(self.theme.as_str(), "bell_buddy" | "mochi_cat" | "minimal") {
            return Err("unsupported theme");
        }
        Ok(())
    }

    pub fn should_pop_for(&self, state: AgentState) -> bool {
        match state {
            AgentState::Running => self.show_running,
            AgentState::NeedsInput | AgentState::Done | AgentState::Error => true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentState {
    Running,
    NeedsInput,
    Done,
    Error,
}

impl fmt::Display for AgentState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Running => write!(f, "running"),
            Self::NeedsInput => write!(f, "needs_input"),
            Self::Done => write!(f, "done"),
            Self::Error => write!(f, "error"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentEvent {
    pub session_id: String,
    pub agent: String,
    pub state: AgentState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionSnapshot {
    pub session_id: String,
    pub agent: String,
    pub state: AgentState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    pub updated_at_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub active_sessions: usize,
}

/// Result of the local CLI-to-Settings release check.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheck {
    pub current: String,
    pub latest: String,
    pub available: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    EmptyField(&'static str),
    TooLong { field: &'static str, max: usize },
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyField(field) => write!(f, "field '{field}' must not be empty"),
            Self::TooLong { field, max } => {
                write!(f, "field '{field}' exceeds maximum length of {max} chars")
            }
        }
    }
}

impl std::error::Error for ValidationError {}

impl AgentEvent {
    pub fn normalized(mut self) -> Result<Self, ValidationError> {
        self.session_id = self.session_id.trim().to_string();
        self.agent = self.agent.trim().to_string();
        self.label = self
            .label
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        self.message = self
            .message
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        self.validate()?;
        Ok(self)
    }

    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.session_id.trim().is_empty() {
            return Err(ValidationError::EmptyField("session_id"));
        }
        if self.session_id.chars().count() > MAX_SESSION_ID_LEN {
            return Err(ValidationError::TooLong {
                field: "session_id",
                max: MAX_SESSION_ID_LEN,
            });
        }
        if self.agent.trim().is_empty() {
            return Err(ValidationError::EmptyField("agent"));
        }
        if self.agent.chars().count() > MAX_AGENT_LEN {
            return Err(ValidationError::TooLong {
                field: "agent",
                max: MAX_AGENT_LEN,
            });
        }
        if let Some(label) = &self.label {
            if label.chars().count() > MAX_LABEL_LEN {
                return Err(ValidationError::TooLong {
                    field: "label",
                    max: MAX_LABEL_LEN,
                });
            }
        }
        if let Some(message) = &self.message {
            if message.chars().count() > MAX_MESSAGE_LEN {
                return Err(ValidationError::TooLong {
                    field: "message",
                    max: MAX_MESSAGE_LEN,
                });
            }
        }
        Ok(())
    }
}

pub fn resolve_port() -> u16 {
    std::env::var("AGENTBELL_PORT")
        .ok()
        .and_then(|v| v.parse::<u16>().ok())
        .filter(|&p| p >= 1024)
        .unwrap_or(DEFAULT_PORT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_normalizes_event() {
        let ev = AgentEvent {
            session_id: "  term-1  ".into(),
            agent: " antigravity ".into(),
            state: AgentState::Done,
            label: Some("  api  ".into()),
            message: Some("   ".into()),
        };

        let normalized = ev.normalized().expect("valid event");
        assert_eq!(normalized.session_id, "term-1");
        assert_eq!(normalized.agent, "antigravity");
        assert_eq!(normalized.label.as_deref(), Some("api"));
        assert_eq!(normalized.message, None);
    }

    #[test]
    fn rejects_empty_session_id() {
        let ev = AgentEvent {
            session_id: "   ".into(),
            agent: "antigravity".into(),
            state: AgentState::Running,
            label: None,
            message: None,
        };
        assert_eq!(
            ev.validate(),
            Err(ValidationError::EmptyField("session_id"))
        );
    }

    #[test]
    fn rejects_oversized_message() {
        let ev = AgentEvent {
            session_id: "s1".into(),
            agent: "claude".into(),
            state: AgentState::NeedsInput,
            label: None,
            message: Some("x".repeat(MAX_MESSAGE_LEN + 1)),
        };
        assert_eq!(
            ev.validate(),
            Err(ValidationError::TooLong {
                field: "message",
                max: MAX_MESSAGE_LEN,
            })
        );
    }

    #[test]
    fn serializes_agent_state_snake_case() {
        let json = serde_json::to_string(&AgentState::NeedsInput).unwrap();
        assert_eq!(json, "\"needs_input\"");
    }

    #[test]
    fn evaluates_app_settings_pop_rules() {
        let defaults = AppSettings::default();
        assert!(!defaults.should_pop_for(AgentState::Running));
        assert!(defaults.should_pop_for(AgentState::Done));
        assert!(defaults.should_pop_for(AgentState::NeedsInput));
        assert!(defaults.should_pop_for(AgentState::Error));

        let with_running = AppSettings {
            show_running: true,
            ..AppSettings::default()
        };
        assert!(with_running.should_pop_for(AgentState::Running));
    }

    #[test]
    fn rejects_unsupported_settings() {
        let mut settings = AppSettings::default();
        assert!(settings.validate().is_ok());
        settings.auto_hide_secs = u64::MAX;
        assert!(settings.validate().is_err());
        settings.auto_hide_secs = 4;
        settings.volume = 0;
        assert!(settings.validate().is_err());
        settings.volume = 80;
        settings.sound_preset = "unknown".into();
        assert!(settings.validate().is_err());
        settings.sound_preset = "soft_bell".into();
        settings.theme = "unknown".into();
        assert!(settings.validate().is_err());
    }
}
