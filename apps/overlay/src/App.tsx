import {
  useEffect,
  useMemo,
  useRef,
  useState,
  type ChangeEvent,
  type MouseEvent,
} from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { CartoonStage } from "./CartoonStage";
import { playStateChime } from "./sound";
import type {
  AgentState,
  BuiltinTheme,
  CustomMediaMap,
  OverlayMode,
  SessionSnapshot,
  VisualState,
} from "./types";

const SESSIONS_EVENT = "agentbell://sessions";
const MODE_EVENT = "agentbell://mode";
const MODE_STORAGE_KEY = "agentbell.overlay.mode";
const THEME_STORAGE_KEY = "agentbell.overlay.theme";

const MODE_ORDER: OverlayMode[] = ["smart", "always_on", "notify_only"];
const CUSTOM_SLOTS: { key: VisualState; label: string }[] = [
  { key: "running", label: "Working" },
  { key: "done", label: "Finished" },
  { key: "needs_input", label: "Input" },
  { key: "error", label: "Error" },
  { key: "idle", label: "Idle" },
];

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

function readStoredMode(): OverlayMode {
  if (typeof window === "undefined") return "smart";
  const raw = window.localStorage.getItem(MODE_STORAGE_KEY);
  if (raw === "smart" || raw === "always_on" || raw === "notify_only") {
    return raw;
  }
  return "smart";
}

function readStoredTheme(): BuiltinTheme {
  if (typeof window === "undefined") return "bell_buddy";
  const raw = window.localStorage.getItem(THEME_STORAGE_KEY);
  return raw === "mochi_cat" ? "mochi_cat" : "bell_buddy";
}

function modeShortLabel(mode: OverlayMode): string {
  switch (mode) {
    case "smart":
      return "Smart";
    case "always_on":
      return "Pinned";
    case "notify_only":
      return "Alerts";
  }
}

function getHeadlineState(sessions: SessionSnapshot[]): VisualState {
  if (sessions.some((s) => s.state === "needs_input")) return "needs_input";
  if (sessions.some((s) => s.state === "done")) return "done";
  if (sessions.some((s) => s.state === "error")) return "error";
  if (sessions.some((s) => s.state === "running")) return "running";
  return "idle";
}

function hasAttentionSession(sessions: SessionSnapshot[]): boolean {
  return sessions.some(
    (s) => s.state === "done" || s.state === "needs_input" || s.state === "error",
  );
}

function stateLabel(state: VisualState): string {
  switch (state) {
    case "running":
      return "Working...";
    case "needs_input":
      return "Need your input!";
    case "done":
      return "All done!";
    case "error":
      return "Oops, error!";
    case "idle":
      return "Ready to ring";
  }
}

export function App() {
  const [sessions, setSessions] = useState<SessionSnapshot[]>([]);
  const [mode, setMode] = useState<OverlayMode>(readStoredMode);
  const [theme, setTheme] = useState<BuiltinTheme>(readStoredTheme);
  const [customMedia, setCustomMedia] = useState<CustomMediaMap>({
    dir: "~/.config/agentbell/custom",
    slots: {},
  });
  const [muted, setMuted] = useState(false);
  const [expanded, setExpanded] = useState(false);
  const [customizerOpen, setCustomizerOpen] = useState(false);
  const [poked, setPoked] = useState(false);
  const [uploadError, setUploadError] = useState<string | null>(null);

  const prevStatesRef = useRef<Map<string, AgentState>>(new Map());
  const mutedRef = useRef(muted);
  mutedRef.current = muted;

  const syncHeight = (nextExpanded: boolean, nextCustomizer: boolean, count: number) => {
    if (!isTauriRuntime()) return;
    const heightMode = nextCustomizer
      ? "customizer"
      : nextExpanded && count > 0
        ? "expanded"
        : "compact";
    void invoke("set_window_height", { mode: heightMode });
  };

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
    const shouldExpand = hasAttentionSession(next);
    setExpanded(shouldExpand);
    syncHeight(shouldExpand, customizerOpen, next.length);
  };

  useEffect(() => {
    if (!isTauriRuntime()) return;

    let unlistenSessions: (() => void) | undefined;
    let unlistenMode: (() => void) | undefined;

    const initialMode = readStoredMode();
    void invoke<OverlayMode>("set_mode", { mode: initialMode }).then(setMode);
    void invoke<SessionSnapshot[]>("get_sessions").then(applySessions);
    void invoke<CustomMediaMap>("get_custom_media")
      .then(setCustomMedia)
      .catch(() => {});

    void listen<SessionSnapshot[]>(SESSIONS_EVENT, (event) => {
      applySessions(event.payload);
    }).then((fn) => {
      unlistenSessions = fn;
    });

    void listen<OverlayMode>(MODE_EVENT, (event) => {
      setMode(event.payload);
      window.localStorage.setItem(MODE_STORAGE_KEY, event.payload);
    }).then((fn) => {
      unlistenMode = fn;
    });

    return () => {
      unlistenSessions?.();
      unlistenMode?.();
    };
  }, []);

  const headline = useMemo(() => getHeadlineState(sessions), [sessions]);
  const hasCompleted = useMemo(
    () => sessions.some((s) => s.state === "done" || s.state === "error"),
    [sessions],
  );
  const activeCustomSrc = customMedia.slots[headline];

  const handleToggleCustomizer = () => {
    const next = !customizerOpen;
    setCustomizerOpen(next);
    setUploadError(null);
    syncHeight(expanded, next, sessions.length);
  };

  const handleToggleExpanded = () => {
    const next = !expanded;
    setExpanded(next);
    setCustomizerOpen(false);
    syncHeight(next, false, sessions.length);
  };

  const handleCycleMode = async () => {
    const idx = MODE_ORDER.indexOf(mode);
    const nextMode = MODE_ORDER[(idx + 1) % MODE_ORDER.length];
    setMode(nextMode);
    window.localStorage.setItem(MODE_STORAGE_KEY, nextMode);
    if (isTauriRuntime()) {
      await invoke<OverlayMode>("set_mode", { mode: nextMode });
    }
  };

  const handleSelectTheme = (nextTheme: BuiltinTheme) => {
    setTheme(nextTheme);
    window.localStorage.setItem(THEME_STORAGE_KEY, nextTheme);
  };

  const handleUploadGif = async (
    slot: VisualState,
    event: ChangeEvent<HTMLInputElement>,
  ) => {
    const file = event.target.files?.[0];
    event.target.value = "";
    if (!file) return;

    const ext = file.name.split(".").pop()?.toLowerCase() ?? "gif";
    setUploadError(null);

    try {
      const buf = await file.arrayBuffer();
      const bytes = Array.from(new Uint8Array(buf));
      if (isTauriRuntime()) {
        const updated = await invoke<CustomMediaMap>("save_custom_media", {
          state: slot,
          ext,
          bytes,
        });
        setCustomMedia(updated);
      }
    } catch (err) {
      setUploadError(String(err));
    }
  };

  const handleClearSlot = async (slot: VisualState) => {
    if (!isTauriRuntime()) return;
    try {
      const updated = await invoke<CustomMediaMap>("clear_custom_media", {
        state: slot,
      });
      setCustomMedia(updated);
    } catch (err) {
      setUploadError(String(err));
    }
  };

  const handlePoke = () => {
    setPoked(true);
    window.setTimeout(() => setPoked(false), 320);
    if (!muted) {
      playStateChime(headline === "error" ? "error" : "done");
    }
  };

  const handleDismiss = async (sessionId: string) => {
    if (isTauriRuntime()) {
      const next = await invoke<SessionSnapshot[]>("dismiss_session", {
        sessionId,
      });
      applySessions(next);
    }
  };

  const handleClearDone = async () => {
    if (isTauriRuntime()) {
      const next = await invoke<SessionSnapshot[]>("clear_done");
      applySessions(next);
    }
  };

  const handleHide = () => {
    if (isTauriRuntime()) {
      void invoke("hide_overlay");
    }
  };

  const handleStartDrag = (event: MouseEvent<HTMLElement>) => {
    if (event.button !== 0) return;
    if ((event.target as HTMLElement).closest("button, label, input")) return;
    if (isTauriRuntime()) {
      void getCurrentWindow().startDragging();
    }
  };

  return (
    <main className="overlay-shell">
      <section className={`card card--${headline}`}>
        <header
          className="card-header"
          data-tauri-drag-region
          onMouseDown={handleStartDrag}
        >
          <div className="card-left">
            <CartoonStage
              state={headline}
              theme={theme}
              customSrc={activeCustomSrc}
              poked={poked}
              onPoke={handlePoke}
            />

            <div className="card-meta">
              <span className="card-title">{stateLabel(headline)}</span>
              <span className="card-sub">
                {sessions.length === 0
                  ? "AgentBell"
                  : sessions.length === 1
                    ? `${sessions[0].agent}${sessions[0].label ? ` · ${sessions[0].label}` : ""}`
                    : `${sessions.length} active agents`}
              </span>
            </div>
          </div>

          <div className="card-actions">
            <button
              type="button"
              className="pill-btn"
              title="Switch overlay visibility mode"
              onClick={() => void handleCycleMode()}
            >
              {modeShortLabel(mode)}
            </button>

            <button
              type="button"
              className={`tool-btn ${customizerOpen ? "tool-btn--active" : ""}`}
              title="Customize cartoon / GIFs"
              onClick={handleToggleCustomizer}
            >
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                <circle cx="13.5" cy="6.5" r="0.5" fill="currentColor" />
                <circle cx="17.5" cy="10.5" r="0.5" fill="currentColor" />
                <circle cx="8.5" cy="7.5" r="0.5" fill="currentColor" />
                <circle cx="6.5" cy="12.5" r="0.5" fill="currentColor" />
                <path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.9 0 1.6-.7 1.6-1.6 0-.4-.2-.8-.4-1.1-.3-.3-.4-.7-.4-1.1 0-.9.7-1.6 1.6-1.6H16c3.3 0 6-2.7 6-6 0-4.9-4.5-8.6-10-8.6Z" />
              </svg>
            </button>

            {hasCompleted && (
              <button
                type="button"
                className="tool-btn tool-btn--done"
                title="Clear finished"
                onClick={() => void handleClearDone()}
              >
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round">
                  <path d="M20 6 9 17l-5-5" />
                </svg>
              </button>
            )}

            <button
              type="button"
              className="tool-btn"
              title={muted ? "Unmute" : "Mute"}
              onClick={() => setMuted((m) => !m)}
            >
              {muted ? (
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                  <path d="M11 5 6 9H2v6h4l5 4V5Z" />
                  <path d="m22 9-6 6M16 9l6 6" />
                </svg>
              ) : (
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                  <path d="M11 5 6 9H2v6h4l5 4V5Z" />
                  <path d="M15.5 8.5a5 5 0 0 1 0 7" />
                </svg>
              )}
            </button>

            {sessions.length > 0 ? (
              <button
                type="button"
                className="tool-btn"
                title={expanded ? "Collapse" : "Expand"}
                onClick={handleToggleExpanded}
              >
                <svg
                  className={expanded ? "rot-180" : ""}
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  strokeWidth="2.2"
                  strokeLinecap="round"
                  strokeLinejoin="round"
                >
                  <path d="m6 9 6 6 6-6" />
                </svg>
              </button>
            ) : (
              mode !== "always_on" && (
                <button
                  type="button"
                  className="tool-btn"
                  title="Hide overlay"
                  onClick={handleHide}
                >
                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round">
                    <path d="M18 6 6 18M6 6l12 12" />
                  </svg>
                </button>
              )
            )}
          </div>
        </header>

        {customizerOpen && (
          <section className="drawer">
            <div className="drawer-row">
              <span className="drawer-label">Built-in buddy</span>
              <div className="theme-tabs">
                <button
                  type="button"
                  className={`tab-btn ${theme === "bell_buddy" ? "tab-btn--on" : ""}`}
                  onClick={() => handleSelectTheme("bell_buddy")}
                >
                  Bell Buddy
                </button>
                <button
                  type="button"
                  className={`tab-btn ${theme === "mochi_cat" ? "tab-btn--on" : ""}`}
                  onClick={() => handleSelectTheme("mochi_cat")}
                >
                  Mochi Cat
                </button>
              </div>
            </div>

            <p className="drawer-hint">
              Custom GIF / WebP / PNG per state (saved in <code>~/.config/agentbell/custom</code>):
            </p>

            <div className="slot-grid">
              {CUSTOM_SLOTS.map(({ key, label }) => {
                const hasCustom = Boolean(customMedia.slots[key]);
                return (
                  <div key={key} className="slot-item">
                    <span className="slot-name">{label}</span>
                    <div className="slot-btns">
                      <label className="upload-btn">
                        {hasCustom ? "Change" : "Pick GIF"}
                        <input
                          type="file"
                          accept="image/gif,image/webp,image/png,image/apng"
                          onChange={(e) => void handleUploadGif(key, e)}
                        />
                      </label>
                      {hasCustom && (
                        <button
                          type="button"
                          className="reset-btn"
                          title="Reset to built-in cartoon"
                          onClick={() => void handleClearSlot(key)}
                        >
                          ×
                        </button>
                      )}
                    </div>
                  </div>
                );
              })}
            </div>

            {uploadError && <p className="drawer-error">{uploadError}</p>}
          </section>
        )}

        {!customizerOpen && expanded && sessions.length > 0 && (
          <ul className="session-list">
            {sessions.map((session) => (
              <li key={session.session_id} className="session-item">
                <span className={`badge badge--${session.state}`} />
                <div className="session-info">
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
                  className="tool-btn"
                  title="Dismiss"
                  onClick={() => void handleDismiss(session.session_id)}
                >
                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round">
                    <path d="M18 6 6 18M6 6l12 12" />
                  </svg>
                </button>
              </li>
            ))}
          </ul>
        )}
      </section>
    </main>
  );
}
