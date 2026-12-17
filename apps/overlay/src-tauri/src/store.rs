use agentbell_protocol::{
    AgentEvent, AgentState, OverlayMode, SessionSnapshot, MAX_STORED_SESSIONS,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Default)]
pub struct SessionStore {
    inner: Arc<Mutex<HashMap<String, SessionSnapshot>>>,
    mode: Arc<Mutex<OverlayMode>>,
}

impl SessionStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn mode(&self) -> OverlayMode {
        *self.mode.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn set_mode(&self, mode: OverlayMode) -> OverlayMode {
        let mut guard = self.mode.lock().unwrap_or_else(|e| e.into_inner());
        *guard = mode;
        *guard
    }

    pub fn upsert(&self, event: AgentEvent) -> SessionSnapshot {
        let now_ms = current_time_ms();
        let snapshot = SessionSnapshot {
            session_id: event.session_id.clone(),
            agent: event.agent,
            state: event.state,
            label: event.label,
            message: event.message,
            updated_at_ms: now_ms,
        };

        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        guard.insert(event.session_id, snapshot.clone());

        if guard.len() > MAX_STORED_SESSIONS {
            if let Some(oldest_key) = guard
                .iter()
                .min_by_key(|(_, v)| v.updated_at_ms)
                .map(|(k, _)| k.clone())
            {
                guard.remove(&oldest_key);
            }
        }

        snapshot
    }

    pub fn list(&self) -> Vec<SessionSnapshot> {
        let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let mut items: Vec<SessionSnapshot> = guard.values().cloned().collect();
        items.sort_by(|a, b| {
            b.updated_at_ms
                .cmp(&a.updated_at_ms)
                .then_with(|| a.session_id.cmp(&b.session_id))
        });
        items
    }

    pub fn dismiss(&self, session_id: &str) -> bool {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        guard.remove(session_id).is_some()
    }

    pub fn clear_done(&self) -> usize {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let before = guard.len();
        guard.retain(|_, s| s.state != AgentState::Done && s.state != AgentState::Error);
        before.saturating_sub(guard.len())
    }

    pub fn len(&self) -> usize {
        let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        guard.len()
    }
}

fn current_time_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_event(id: &str, state: AgentState) -> AgentEvent {
        AgentEvent {
            session_id: id.into(),
            agent: "antigravity".into(),
            state,
            label: Some("repo".into()),
            message: None,
        }
    }

    #[test]
    fn upserts_lists_and_dismisses_sessions() {
        let store = SessionStore::new();
        store.upsert(sample_event("s1", AgentState::Running));
        store.upsert(sample_event("s2", AgentState::Done));
        assert_eq!(store.len(), 2);

        assert!(store.dismiss("s1"));
        assert!(!store.dismiss("s1"));
        assert_eq!(store.len(), 1);
    }

    #[test]
    fn clears_completed_and_error_sessions_only() {
        let store = SessionStore::new();
        store.upsert(sample_event("run", AgentState::Running));
        store.upsert(sample_event("wait", AgentState::NeedsInput));
        store.upsert(sample_event("ok", AgentState::Done));
        store.upsert(sample_event("err", AgentState::Error));

        let removed = store.clear_done();
        assert_eq!(removed, 2);
        let remaining: Vec<String> = store.list().into_iter().map(|s| s.session_id).collect();
        assert!(remaining.contains(&"run".to_string()));
        assert!(remaining.contains(&"wait".to_string()));
    }

    #[test]
    fn enforces_max_session_cap() {
        let store = SessionStore::new();
        for i in 0..(MAX_STORED_SESSIONS + 5) {
            store.upsert(sample_event(&format!("s-{i}"), AgentState::Running));
        }
        assert_eq!(store.len(), MAX_STORED_SESSIONS);
    }
}
