use agentbell_protocol::{AgentState, SessionSnapshot};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const MAX_PENDING: usize = 8;
const HOVER_BUDGET: Duration = Duration::from_secs(8);

#[derive(Default)]
pub(crate) struct Queue {
    pub(crate) active: Option<SessionSnapshot>,
    pending: VecDeque<SessionSnapshot>,
    clock: Option<Clock>,
}

pub(crate) enum Offer {
    Show(SessionSnapshot),
    Refresh(SessionSnapshot),
    Wait,
}

impl Queue {
    pub(crate) fn offer(&mut self, event: SessionSnapshot) -> Offer {
        if let Some(active) = &mut self.active {
            if active.session_id == event.session_id && active.state == event.state {
                let changed = active.agent != event.agent
                    || active.label != event.label
                    || active.message != event.message;
                *active = event.clone();
                return if changed {
                    Offer::Refresh(event)
                } else {
                    Offer::Wait
                };
            }
            if event.state == AgentState::Running && active.state != AgentState::Running {
                self.clear_queued_input(&event.session_id);
                return Offer::Wait;
            }

            if active.session_id == event.session_id
                || (active.state == AgentState::Running && event.state != AgentState::Running)
            {
                self.pending
                    .retain(|queued| queued.session_id != event.session_id);
                return Offer::Show(event);
            }
        } else {
            return Offer::Show(event);
        }

        if event.state == AgentState::Running {
            return Offer::Wait;
        }

        if let Some(queued) = self
            .pending
            .iter_mut()
            .find(|queued| queued.session_id == event.session_id)
        {
            *queued = event;
            return Offer::Wait;
        }

        if self.pending.len() == MAX_PENDING {
            let ordinary = self
                .pending
                .iter()
                .position(|queued| queued.state != AgentState::NeedsInput);
            match ordinary {
                Some(index) => {
                    self.pending.remove(index);
                }
                None if event.state == AgentState::NeedsInput => {
                    self.pending.pop_front();
                }
                None => return Offer::Wait,
            }
        }
        self.pending.push_back(event);
        Offer::Wait
    }

    pub(crate) fn begin(&mut self, event: SessionSnapshot, duration: Duration, now: Instant) {
        self.clock = (event.state != AgentState::Running && !duration.is_zero())
            .then(|| Clock::new(duration, now));
        self.active = Some(event);
    }

    pub(crate) fn advance(&mut self) -> Option<SessionSnapshot> {
        self.active = None;
        self.clock = None;
        let next = self
            .pending
            .iter()
            .position(|queued| queued.state == AgentState::NeedsInput)
            .unwrap_or(0);
        self.pending.remove(next)
    }

    pub(crate) fn remove_pending(&mut self, session_id: &str) {
        self.pending
            .retain(|queued| queued.session_id != session_id);
    }

    pub(crate) fn clear_queued_input(&mut self, session_id: &str) {
        self.pending.retain(|queued| {
            queued.session_id != session_id || queued.state != AgentState::NeedsInput
        });
    }

    pub(crate) fn has_clock(&self) -> bool {
        self.clock.is_some()
    }

    pub(crate) fn progress(&mut self, now: Instant) -> Option<f64> {
        let clock = self.clock.as_mut()?;
        clock.update(now);
        Some(clock.remaining.as_secs_f64() / clock.duration.as_secs_f64())
    }

    pub(crate) fn hover(&mut self, hovered: bool, now: Instant) {
        if let Some(clock) = &mut self.clock {
            clock.update(now);
            clock.hovered = hovered;
        }
    }
}

struct Clock {
    last: Instant,
    duration: Duration,
    remaining: Duration,
    hover_remaining: Duration,
    hovered: bool,
}

impl Clock {
    fn new(duration: Duration, now: Instant) -> Self {
        Self {
            last: now,
            duration,
            remaining: duration,
            hover_remaining: HOVER_BUDGET,
            hovered: false,
        }
    }

    fn update(&mut self, now: Instant) {
        let elapsed = now.saturating_duration_since(self.last);
        self.last = now;
        let paused = if self.hovered {
            elapsed.min(self.hover_remaining)
        } else {
            Duration::ZERO
        };
        self.hover_remaining -= paused;
        self.remaining = self.remaining.saturating_sub(elapsed - paused);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(id: &str, state: AgentState) -> SessionSnapshot {
        SessionSnapshot {
            session_id: id.into(),
            agent: "test".into(),
            state,
            message: None,
            label: None,
            updated_at_ms: 0,
        }
    }

    #[test]
    fn preserves_distinct_sessions_and_prioritizes_latest_input() {
        let mut queue = Queue::default();
        queue.begin(
            event("visible", AgentState::Done),
            Duration::from_secs(4),
            Instant::now(),
        );
        assert!(matches!(
            queue.offer(event("visible", AgentState::Done)),
            Offer::Wait
        ));
        assert!(matches!(
            queue.offer(event("first", AgentState::Done)),
            Offer::Wait
        ));
        assert!(matches!(
            queue.offer(event("second", AgentState::Done)),
            Offer::Wait
        ));
        assert!(matches!(
            queue.offer(event("second", AgentState::NeedsInput)),
            Offer::Wait
        ));
        let next = queue.advance().unwrap();
        assert_eq!(
            (next.session_id.as_str(), next.state),
            ("second", AgentState::NeedsInput)
        );
        assert_eq!(queue.advance().unwrap().session_id, "first");
        assert!(queue.advance().is_none());
    }

    #[test]
    fn full_queue_keeps_requests_for_input_over_completion() {
        let mut queue = Queue::default();
        queue.begin(
            event("visible", AgentState::Done),
            Duration::ZERO,
            Instant::now(),
        );
        for index in 0..MAX_PENDING {
            queue.offer(event(&index.to_string(), AgentState::NeedsInput));
        }
        queue.offer(event("done", AgentState::Done));
        queue.offer(event("new-input", AgentState::NeedsInput));
        assert_eq!(queue.pending.len(), MAX_PENDING);
        assert!(queue
            .pending
            .iter()
            .all(|entry| entry.state == AgentState::NeedsInput));
        assert_eq!(queue.advance().unwrap().session_id, "1");
    }

    #[test]
    fn dismissed_and_resolved_items_do_not_reappear() {
        let mut queue = Queue::default();
        queue.begin(
            event("visible", AgentState::Done),
            Duration::from_secs(4),
            Instant::now(),
        );
        queue.offer(event("dismissed", AgentState::Done));
        queue.offer(event("resumed", AgentState::NeedsInput));
        queue.offer(event("next", AgentState::Error));
        queue.remove_pending("dismissed");
        queue.clear_queued_input("resumed");
        assert_eq!(queue.advance().unwrap().session_id, "next");
        assert!(queue.advance().is_none());
    }

    #[test]
    fn hover_budget_is_shared_across_entries_and_running_and_pinned_have_no_clock() {
        let now = Instant::now();
        let mut queue = Queue::default();
        queue.begin(event("a", AgentState::Done), Duration::from_secs(4), now);
        queue.hover(true, now);
        queue.hover(false, now + Duration::from_secs(5));
        queue.hover(true, now + Duration::from_secs(6));
        assert_eq!(queue.progress(now + Duration::from_secs(9)), Some(0.75));
        assert_eq!(queue.progress(now + Duration::from_secs(12)), Some(0.0));
        queue.begin(event("a", AgentState::Running), Duration::from_secs(4), now);
        assert!(!queue.has_clock());
        queue.begin(event("a", AgentState::Done), Duration::ZERO, now);
        assert!(!queue.has_clock());
    }
}
