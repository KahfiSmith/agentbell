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
// Keep in sync with MAX_HOVER_PAUSE_MS in src-tauri/src/lib.rs.
const MAX_HOVER_PAUSE_MS = 8000;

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
      return "Prompt finished";
    case "needs_input":
      return "Input needed";
    case "running":
      return "Generating...";
    case "error":
      return "Action failed";
    case "idle":
      return "AgentBell";
  }
}

export function ToastApp() {
  const [toast, setToast] = useState<SessionSnapshot | null>(null);
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [customMedia, setCustomMedia] = useState<CustomMediaMap>({
    dir: "",
    slots: {},
  });
  const [toastKey, setToastKey] = useState(0);
  const [hovered, setHovered] = useState(false);
  const [poked, setPoked] = useState(false);
  const settingsRef = useRef(settings);
  const hoverTimeout = useRef<ReturnType<typeof setTimeout> | null>(null);
  settingsRef.current = settings;

  useEffect(() => {
    if (!isTauriRuntime()) return;

    let unlistenToast: (() => void) | undefined;
    let unlistenSettings: (() => void) | undefined;
    let unlistenMedia: (() => void) | undefined;

    void invoke<AppSettings>("get_settings").then(setSettings);
    void invoke<CustomMediaMap>("get_custom_media")
      .then(setCustomMedia)
      .catch(() => {});

    void listen<SessionSnapshot>(TOAST_EVENT, (event) => {
      const next = event.payload;
      setToast(next);
      if (hoverTimeout.current !== null) clearTimeout(hoverTimeout.current);
      setHovered(false);
      setToastKey((k) => k + 1);
      if (
        !settingsRef.current.muted &&
        (next.state === "done" || next.state === "needs_input" || next.state === "error")
      ) {
        playStateChime(
          next.state,
          settingsRef.current.sound_preset,
          settingsRef.current.volume,
        );
      }
    }).then((fn) => {
      unlistenToast = fn;
    });

    void listen<AppSettings>(SETTINGS_EVENT, (event) => {
      setSettings(event.payload);
      setToastKey((k) => k + 1);
    }).then((fn) => {
      unlistenSettings = fn;
    });

    void listen<CustomMediaMap>(MEDIA_EVENT, (event) => {
      setCustomMedia(event.payload);
    }).then((fn) => {
      unlistenMedia = fn;
    });

    return () => {
      if (hoverTimeout.current !== null) clearTimeout(hoverTimeout.current);
      unlistenToast?.();
      unlistenSettings?.();
      unlistenMedia?.();
    };
  }, []);

  const state = toast?.state ?? "done";
  const { theme } = settings;
  const isMinimal = theme === "minimal";
  const customSrc = customMedia.slots[state];
  const showProgress =
    settings.auto_hide_secs > 0 && state !== "running" && toast !== null;

  const handleMouseEnter = () => {
    if (hoverTimeout.current !== null) clearTimeout(hoverTimeout.current);
    setHovered(true);
    hoverTimeout.current = setTimeout(() => {
      setHovered(false);
      hoverTimeout.current = null;
    }, MAX_HOVER_PAUSE_MS);
    if (isTauriRuntime()) {
      void invoke("set_hover", { hovered: true });
    }
  };

  const handleMouseLeave = () => {
    if (hoverTimeout.current !== null) clearTimeout(hoverTimeout.current);
    hoverTimeout.current = null;
    setHovered(false);
    if (isTauriRuntime()) {
      void invoke("set_hover", { hovered: false });
    }
  };

  const handleDismiss = () => {
    if (hoverTimeout.current !== null) clearTimeout(hoverTimeout.current);
    hoverTimeout.current = null;
    setHovered(false);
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
      className={`toast toast--${state}${isMinimal ? " toast--minimal" : ""}`}
      title="Click to dismiss"
      onClick={handleDismiss}
      onMouseEnter={handleMouseEnter}
      onMouseLeave={handleMouseLeave}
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
          <div className="toast-top">
            <span className="toast-agent">{toast?.agent ?? "agentbell"}</span>
            {toast?.label && <span className="toast-tag">{toast.label}</span>}
          </div>
          <p className="toast-title">{stateTitle(state)}</p>
          {toast?.message && <p className="toast-msg">{toast.message}</p>}
        </div>

        <button
          type="button"
          className="toast-close"
          title="Dismiss"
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

      {showProgress && (
        <div className="toast-progress-track">
          <div
            key={toastKey}
            className={`toast-progress-bar toast-progress-bar--${state} ${hovered ? "toast-progress-bar--paused" : ""}`}
            style={{ animationDuration: `${settings.auto_hide_secs}s` }}
          />
        </div>
      )}
    </main>
  );
}
