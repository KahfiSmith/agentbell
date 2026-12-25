import { useEffect, useRef, useState, type ChangeEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { CartoonStage } from "./CartoonStage";
import { StatusIcon } from "./StatusIcon";
import { playStateChime } from "./sound";
import type {
  AgentState,
  AppSettings,
  BuiltinTheme,
  CustomMediaMap,
  OverlayPosition,
  SoundPreset,
} from "./types";

const SETTINGS_EVENT = "agentbell://settings";
const MEDIA_EVENT = "agentbell://media";

const DEFAULT_SETTINGS: AppSettings = {
  auto_hide_secs: 4,
  show_running: false,
  position: "top_center",
  muted: false,
  sound_preset: "soft_bell",
  volume: 80,
  theme: "bell_buddy",
};

const SOUND_PRESET_OPTIONS: { value: SoundPreset; label: string }[] = [
  { value: "soft_bell", label: "Soft Bell" },
  { value: "classic_ding", label: "Classic Ding" },
  { value: "arcade_pop", label: "Arcade Pop" },
  { value: "subtle_tick", label: "Subtle Tick" },
];

const DURATION_OPTIONS: { value: number; label: string }[] = [
  { value: 3, label: "3s" },
  { value: 4, label: "4s" },
  { value: 7, label: "7s" },
  { value: 0, label: "Stay pinned" },
];

const THEME_OPTIONS: { value: BuiltinTheme; label: string }[] = [
  { value: "bell_buddy", label: "Bell Buddy" },
  { value: "mochi_cat", label: "Mochi Cat" },
  { value: "minimal", label: "Minimal" },
];

const POSITION_OPTIONS: { value: OverlayPosition; label: string }[] = [
  { value: "top_center", label: "Top Center" },
  { value: "top_right", label: "Top Right" },
  { value: "bottom_right", label: "Bottom Right" },
];

const NOTIFICATION_STATES: { key: AgentState; label: string }[] = [
  { key: "done", label: "Finished" },
  { key: "needs_input", label: "Input Needed" },
  { key: "running", label: "Generating" },
  { key: "error", label: "Error" },
];

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export function SettingsApp() {
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [customMedia, setCustomMedia] = useState<CustomMediaMap>({
    dir: "~/.config/agentbell/custom",
    slots: {},
  });
  const [autostart, setAutostart] = useState(false);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);
  const [volumeDraft, setVolumeDraft] = useState<number | null>(null);
  const pendingVolume = useRef<number | null>(null);

  useEffect(() => {
    if (!isTauriRuntime()) return;

    let unlistenSettings: (() => void) | undefined;
    let unlistenMedia: (() => void) | undefined;

    void invoke<AppSettings>("get_settings").then(setSettings);
    void invoke<boolean>("get_autostart").then(setAutostart).catch(() => {});
    void invoke<CustomMediaMap>("get_custom_media")
      .then(setCustomMedia)
      .catch(() => {});

    void listen<AppSettings>(SETTINGS_EVENT, (ev) => {
      setSettings(ev.payload);
    }).then((fn) => {
      unlistenSettings = fn;
    });

    void listen<CustomMediaMap>(MEDIA_EVENT, (ev) => {
      setCustomMedia(ev.payload);
    }).then((fn) => {
      unlistenMedia = fn;
    });

    return () => {
      unlistenSettings?.();
      unlistenMedia?.();
    };
  }, []);

  const save = async (patch: Partial<AppSettings>) => {
    const next = { ...settings, ...patch };
    setSettings(next);
    setStatusMsg(null);
    if (isTauriRuntime()) {
      try {
        await invoke<AppSettings>("update_settings", { next });
      } catch (err) {
        setStatusMsg(String(err));
        void invoke<AppSettings>("get_settings").then(setSettings);
      }
    }
  };

  const commitVolume = () => {
    const volume = pendingVolume.current;
    if (volume === null) return;
    pendingVolume.current = null;
    setVolumeDraft(null);
    if (volume !== settings.volume) void save({ volume });
    playStateChime("done", settings.sound_preset, volume);
  };

  const handleToggleAutostart = async () => {
    const next = !autostart;
    setStatusMsg(null);
    if (!isTauriRuntime()) {
      setAutostart(next);
      return;
    }
    try {
      const saved = await invoke<boolean>("set_autostart", { enabled: next });
      setAutostart(saved);
      setStatusMsg(
        saved
          ? "Autostart enabled — AgentBell will launch on login."
          : "Autostart disabled.",
      );
    } catch (err) {
      setStatusMsg(String(err));
    }
  };

  const handleTest = (state: AgentState) => {
    if (isTauriRuntime()) {
      void invoke("test_notification", { state });
    }
  };

  const handleUploadGif = async (
    slot: AgentState,
    event: ChangeEvent<HTMLInputElement>,
  ) => {
    const file = event.target.files?.[0];
    event.target.value = "";
    if (!file) return;

    const ext = file.name.split(".").pop()?.toLowerCase() ?? "gif";
    setStatusMsg(null);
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
        setStatusMsg(`Custom GIF saved for "${slot}".`);
      }
    } catch (err) {
      setStatusMsg(String(err));
    }
  };

  const handleClearSlot = async (slot: AgentState) => {
    if (!isTauriRuntime()) return;
    try {
      const updated = await invoke<CustomMediaMap>("clear_custom_media", {
        state: slot,
      });
      setCustomMedia(updated);
    } catch (err) {
      setStatusMsg(String(err));
    }
  };

  const { theme } = settings;
  const isMinimal = theme === "minimal";

  return (
    <main className="settings-page">
      <header className="settings-header">
        <div className="settings-brand">
          {isMinimal ? (
            <StatusIcon state="done" />
          ) : (
            <CartoonStage
              state="done"
              theme={theme}
              customSrc={customMedia.slots.done}
              poked={false}
              onPoke={() => handleTest("done")}
            />
          )}
          <div>
            <h1>AgentBell Settings</h1>
            <p>Configure pop-up alerts, screen position, sound, and custom GIFs.</p>
          </div>
        </div>
        <button
          type="button"
          className="primary-btn"
          onClick={() => handleTest("done")}
        >
          Test Alert
        </button>
      </header>

      <section className="settings-section">
        <h2>Pop-up Notifications</h2>

        <div className="field">
          <span className="field-label">Display duration</span>
          <div className="seg-group">
            {DURATION_OPTIONS.map((opt) => (
              <button
                key={opt.value}
                type="button"
                className={`seg-btn ${settings.auto_hide_secs === opt.value ? "seg-btn--on" : ""}`}
                onClick={() => void save({ auto_hide_secs: opt.value })}
              >
                {opt.label}
              </button>
            ))}
          </div>
        </div>

        <div className="field">
          <span className="field-label">Screen position</span>
          <div className="seg-group">
            {POSITION_OPTIONS.map((opt) => (
              <button
                key={opt.value}
                type="button"
                className={`seg-btn ${settings.position === opt.value ? "seg-btn--on" : ""}`}
                onClick={() => void save({ position: opt.value })}
              >
                {opt.label}
              </button>
            ))}
          </div>
        </div>

        <div className="toggle-row">
          <div>
            <span className="toggle-title">Show while generating</span>
            <span className="toggle-sub">
              When off, pop up only when finished or awaiting input.
            </span>
          </div>
          <button
            type="button"
            role="switch"
            aria-checked={settings.show_running}
            className={`switch ${settings.show_running ? "switch--on" : ""}`}
            onClick={() => void save({ show_running: !settings.show_running })}
          >
            <span className="switch-thumb" />
          </button>
        </div>

        <div className="toggle-row">
          <div>
            <span className="toggle-title">Mute chime sound</span>
            <span className="toggle-sub">Show notifications silently.</span>
          </div>
          <button
            type="button"
            role="switch"
            aria-checked={settings.muted}
            className={`switch ${settings.muted ? "switch--on" : ""}`}
            onClick={() => void save({ muted: !settings.muted })}
          >
            <span className="switch-thumb" />
          </button>
        </div>

        {!settings.muted && (
          <>
            <div className="field">
              <span className="field-label">Chime sound</span>
              <div className="seg-group">
                {SOUND_PRESET_OPTIONS.map((opt) => (
                  <button
                    key={opt.value}
                    type="button"
                    className={`seg-btn ${settings.sound_preset === opt.value ? "seg-btn--on" : ""}`}
                    onClick={() => {
                      void save({ sound_preset: opt.value });
                      playStateChime("done", opt.value, settings.volume);
                    }}
                  >
                    {opt.label}
                  </button>
                ))}
              </div>
            </div>

            <div className="field">
              <div className="slider-head">
                <span className="field-label">Volume</span>
                <span className="slider-val">{volumeDraft ?? settings.volume}%</span>
              </div>
              <input
                type="range"
                className="volume-slider"
                min={10}
                max={100}
                step={5}
                value={volumeDraft ?? settings.volume}
                onChange={(e) => {
                  const volume = e.currentTarget.valueAsNumber;
                  pendingVolume.current = volume;
                  setVolumeDraft(volume);
                }}
                onPointerDown={(e) => e.currentTarget.setPointerCapture(e.pointerId)}
                onPointerUp={commitVolume}
                onLostPointerCapture={commitVolume}
                onPointerCancel={commitVolume}
                onKeyUp={commitVolume}
                onBlur={commitVolume}
              />
            </div>
          </>
        )}

        <div className="toggle-row">
          <div>
            <span className="toggle-title">Start on login</span>
            <span className="toggle-sub">
              Automatically launch AgentBell in the background on startup.
            </span>
          </div>
          <button
            type="button"
            role="switch"
            aria-checked={autostart}
            className={`switch ${autostart ? "switch--on" : ""}`}
            onClick={() => void handleToggleAutostart()}
          >
            <span className="switch-thumb" />
          </button>
        </div>
      </section>

      <section className="settings-section">
        <h2>Notification Appearance</h2>

        <div className="field">
          <span className="field-label" id="notification-theme-label">
            Theme
          </span>
          <div
            className="seg-group"
            role="group"
            aria-labelledby="notification-theme-label"
          >
            {THEME_OPTIONS.map((opt) => (
              <button
                key={opt.value}
                type="button"
                className={`seg-btn ${theme === opt.value ? "seg-btn--on" : ""}`}
                aria-pressed={theme === opt.value}
                onClick={() => void save({ theme: opt.value })}
              >
                {opt.label}
              </button>
            ))}
          </div>
        </div>

        {isMinimal && (
          <p className="settings-note">
            Custom media appears with Bell Buddy and Mochi Cat.
          </p>
        )}

        <div className="slot-grid">
          {NOTIFICATION_STATES.map(({ key, label }) => {
            const customSrc = customMedia.slots[key];
            const hasCustom = Boolean(customSrc);
            return (
              <div key={key} className="slot-item">
                <div className="slot-left">
                  <div className="slot-thumb">
                    {isMinimal ? (
                      <button
                        type="button"
                        className="status-preview-btn"
                        aria-label={`Test ${label.toLowerCase()} notification`}
                        onClick={() => handleTest(key)}
                      >
                        <StatusIcon state={key} />
                      </button>
                    ) : (
                      <CartoonStage
                        state={key}
                        theme={theme}
                        customSrc={customSrc}
                        poked={false}
                        onPoke={() => handleTest(key)}
                      />
                    )}
                  </div>
                  <span className="slot-name">{label}</span>
                </div>
                {!isMinimal && (
                  <div className="slot-btns">
                    <label className="upload-btn">
                      {hasCustom ? "Change" : "Pick Media"}
                      <input
                        type="file"
                        accept="image/gif,image/webp,image/png,image/apng,image/jpeg"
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
                )}
              </div>
            );
          })}
        </div>

        {statusMsg && <p className="settings-note">{statusMsg}</p>}
      </section>
    </main>
  );
}
