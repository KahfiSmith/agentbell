import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { CartoonStage } from "./CartoonStage";
import { StatusIcon } from "./StatusIcon";
import { playStateChime } from "./sound";
import type {
  AppSettings,
  CustomMediaMap,
  SessionSnapshot,
  VisualState,
} from "./types";

const TOAST_EVENT = "agentbell://toast";
const SETTINGS_EVENT = "agentbell://settings";
const MEDIA_EVENT = "agentbell://media";
const PROGRESS_EVENT = "agentbell://toast-progress";

interface PresentedToast {
  snapshot: SessionSnapshot;
  progress: number | null;
  chime: boolean;
}

const DEFAULT_SETTINGS: AppSettings = {
  auto_hide_secs: 4,
  show_running: false,
  position: "top_center",
  muted: false,
  sound_preset: "soft_bell",
  volume: 80,
  theme: "bell_buddy",
};

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

function stateTitle(state: VisualState): string {
  switch (state) {
    case "done":
      return "Finished";
    case "needs_input":
      return "Input needed";
    case "running":
      return "Working";
    case "error":
      return "Action failed";
    case "idle":
      return "AgentBell";
  }
}

function agentName(agent: string | undefined): string {
  switch (agent?.toLowerCase()) {
    case "codex":
      return "Codex";
    case "claude":
      return "Claude Code";
    case "gemini":
      return "Gemini";
    case "antigravity":
      return "Antigravity";
    case "opencode":
      return "OpenCode";
    default:
      return agent || "AgentBell";
  }
}

export function ToastApp() {
  const [toast, setToast] = useState<SessionSnapshot | null>(null);
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [customMedia, setCustomMedia] = useState<CustomMediaMap>({
    dir: "",
    slots: {},
  });
  const [progress, setProgress] = useState<number | null>(null);
  const [poked, setPoked] = useState(false);
  const [toastInstance, setToastInstance] = useState(0);
  const settingsRef = useRef(settings);
  const notification = useRef<HTMLElement>(null);

  settingsRef.current = settings;

  useEffect(() => {
    if (!isTauriRuntime()) return;

    let cancelled = false;
    const cleanups: (() => void)[] = [];
    const subscribe = <T,>(name: string, effect: (payload: T) => void) => {
      return listen<T>(name, (event) => {
        if (!cancelled) effect(event.payload);
      }).then((stop) => {
        if (cancelled) stop();
        else cleanups.push(stop);
      }).catch(() => {});
    };

    void invoke<AppSettings>("get_settings").then(setSettings);
    void invoke<CustomMediaMap>("get_custom_media")
      .then(setCustomMedia)
      .catch(() => {});

    const onToast = ({ snapshot, progress, chime }: PresentedToast) => {
      setToast(snapshot);
      setProgress(progress);
      if (chime) setToastInstance((instance) => instance + 1);
      if (chime && notification.current?.matches(":hover")) {
        void invoke("set_hover", { hovered: true });
      }
      if (chime && !settingsRef.current.muted && snapshot.state !== "running") {
        playStateChime(
          snapshot.state,
          settingsRef.current.sound_preset,
          settingsRef.current.volume,
        );
      }
    };

    let receivedToast = false;
    void Promise.all([
      subscribe<PresentedToast>(TOAST_EVENT, (toast) => {
        receivedToast = true;
        onToast(toast);
      }),
      subscribe<number>(PROGRESS_EVENT, setProgress),
    ]).then(async () => {
      if (cancelled || receivedToast) return;
      const current = await invoke<PresentedToast | null>("get_current_toast");
      if (!cancelled && !receivedToast && current) onToast(current);
    }).catch(() => {});

    void subscribe<AppSettings>(SETTINGS_EVENT, setSettings);
    void subscribe<CustomMediaMap>(MEDIA_EVENT, setCustomMedia);

    return () => {
      cancelled = true;
      cleanups.forEach((stop) => stop());
    };
  }, []);

  const state = toast?.state ?? "done";
  const { theme } = settings;
  const isMinimal = theme === "minimal";
  const customSrc = customMedia.slots[state];
  const setHovered = (hovered: boolean) => {
    if (isTauriRuntime()) {
      void invoke("set_hover", { hovered });
    }
  };

  const handleDismiss = () => {
    if (isTauriRuntime()) {
      void invoke("hide_overlay");
    }
  };

  const handlePoke = () => {
    setPoked(true);
    window.setTimeout(() => setPoked(false), 300);
    handleDismiss();
  };

  return (
    <main
      ref={notification}
      className={`toast toast--${state}`}
      title="Click to dismiss"
      onClick={handleDismiss}
      onMouseEnter={() => setHovered(true)}
      onMouseLeave={() => setHovered(false)}
    >
      <div className="toast-inner">
        {isMinimal ? (
          <StatusIcon state={state} />
        ) : (
          <CartoonStage
            state={state}
            theme={theme}
            customSrc={customSrc}
            poked={poked}
            onPoke={handlePoke}
          />
        )}

        <div className="toast-body">
          <p className="toast-title">{stateTitle(state)}</p>
          <p className="toast-agent">{agentName(toast?.agent)}</p>
        </div>

        <button
          type="button"
          className="toast-close"
          aria-label="Dismiss notification"
          title="Dismiss notification"
          onClick={(e) => {
            e.stopPropagation();
            handleDismiss();
          }}
        >
          <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2.2"
            strokeLinecap="round"
            strokeLinejoin="round"
          >
            <path d="M18 6 6 18M6 6l12 12" />
          </svg>
        </button>
      </div>

      {progress !== null && (
        <div className="toast-progress-track">
          <div
            key={toastInstance}
            className="toast-progress-bar"
            style={{ transform: `scaleX(${progress})` }}
          />
        </div>
      )}
    </main>
  );
}
