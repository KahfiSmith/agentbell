import { useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { playStateChime } from "./sound";
import type { AgentState, SessionSnapshot } from "./types";

const SESSIONS_EVENT = "agentbell://sessions";

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

function getHeadlineState(sessions: SessionSnapshot[]): AgentState | "idle" {
  if (sessions.some((s) => s.state === "needs_input")) return "needs_input";
  if (sessions.some((s) => s.state === "done")) return "done";
  if (sessions.some((s) => s.state === "error")) return "error";
  if (sessions.some((s) => s.state === "running")) return "running";
  return "idle";
}

function stateLabel(state: AgentState | "idle"): string {
  switch (state) {
    case "running":
      return "Agent working";
    case "needs_input":
      return "Needs your input";
    case "done":
      return "Prompt finished";
    case "error":
      return "Agent error";
    case "idle":
      return "Listening";
  }
}

export function App() {
  const [sessions, setSessions] = useState<SessionSnapshot[]>([]);
  const [muted, setMuted] = useState(false);
  const [expanded, setExpanded] = useState(true);
  const prevStatesRef = useRef<Map<string, AgentState>>(new Map());
  const mutedRef = useRef(muted);
  mutedRef.current = muted;

  const applySessions = (next: SessionSnapshot[]) => {
    const prev = prevStatesRef.current;
    for (const s of next) {
      const oldState = prev.get(s.session_id);
      if (
        !mutedRef.current &&
        oldState !== s.state &&
        (s.state === "done" || s.state === "needs_input" || s.state === "error")
      ) {
        playStateChime(s.state);
      }
    }
    prevStatesRef.current = new Map(next.map((s) => [s.session_id, s.state]));
    setSessions(next);
  };

  useEffect(() => {
    if (!isTauriRuntime()) return;

    let unlisten: (() => void) | undefined;
    void invoke<SessionSnapshot[]>("get_sessions").then(applySessions);
    void listen<SessionSnapshot[]>(SESSIONS_EVENT, (event) => {
      applySessions(event.payload);
    }).then((fn) => {
      unlisten = fn;
    });

    return () => {
      unlisten?.();
    };
  }, []);

  const headline = useMemo(() => getHeadlineState(sessions), [sessions]);
  const hasCompleted = useMemo(
    () => sessions.some((s) => s.state === "done" || s.state === "error"),
    [sessions],
  );

  const handleDismiss = async (sessionId: string) => {
    if (isTauriRuntime()) {
      const next = await invoke<SessionSnapshot[]>("dismiss_session", {
        sessionId,
      });
      applySessions(next);
    } else {
      applySessions(sessions.filter((s) => s.session_id !== sessionId));
    }
  };

  const handleClearDone = async () => {
    if (isTauriRuntime()) {
      const next = await invoke<SessionSnapshot[]>("clear_done");
      applySessions(next);
    } else {
      applySessions(
        sessions.filter((s) => s.state !== "done" && s.state !== "error"),
      );
    }
  };

  return (
    <main className="overlay-shell">
      <section className={`pill pill--${headline}`}>
        <header className="pill-header" data-tauri-drag-region>
          <div className="pill-title" data-tauri-drag-region>
            <span className={`bell-wrap bell-wrap--${headline}`} aria-hidden="true">
              <svg
                className="bell-svg"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
              >
                <path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9" />
                <path d="M13.73 21a2 2 0 0 1-3.46 0" />
              </svg>
            </span>
            <div className="pill-heading" data-tauri-drag-region>
              <span className="pill-brand" data-tauri-drag-region>
                AgentBell
              </span>
              <span className="pill-status" data-tauri-drag-region>
                {stateLabel(headline)}
                {sessions.length > 0 ? ` · ${sessions.length}` : ""}
              </span>
            </div>
          </div>

          <div className="pill-actions">
            {hasCompleted && (
              <button
                type="button"
                className="icon-btn"
                title="Clear completed"
                onClick={() => void handleClearDone()}
              >
                ✓
              </button>
            )}
            <button
              type="button"
              className="icon-btn"
              title={muted ? "Unmute chime" : "Mute chime"}
              onClick={() => setMuted((m) => !m)}
            >
              {muted ? "🔇" : "🔔"}
            </button>
            <button
              type="button"
              className="icon-btn"
              title={expanded ? "Collapse" : "Expand"}
              onClick={() => setExpanded((e) => !e)}
            >
              {expanded ? "–" : "+"}
            </button>
          </div>
        </header>

        {expanded && sessions.length > 0 && (
          <ul className="session-list">
            {sessions.map((session) => (
              <li
                key={session.session_id}
                className={`session-item session-item--${session.state}`}
              >
                <span className={`dot dot--${session.state}`} />
                <div className="session-body">
                  <div className="session-top">
                    <span className="session-agent">{session.agent}</span>
                    {session.label && (
                      <span className="session-label">{session.label}</span>
                    )}
                  </div>
                  {session.message && (
                    <p className="session-msg">{session.message}</p>
                  )}
                </div>
                <button
                  type="button"
                  className="dismiss-btn"
                  title="Dismiss"
                  onClick={() => void handleDismiss(session.session_id)}
                >
                  ×
                </button>
              </li>
            ))}
          </ul>
        )}
      </section>
    </main>
  );
}
