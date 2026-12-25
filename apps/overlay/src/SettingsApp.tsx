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

interface UpdateCheck {
  current: string;
  latest: string;
  available: boolean;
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

const SOUND_PRESET_OPTIONS: { value: SoundPreset; label: string }[] = [
  { value: "soft_bell", label: "Soft Bell" },
  { value: "classic_ding", label: "Classic Ding" },
  { value: "arcade_pop", label: "Arcade Pop" },
  { value: "subtle_tick", label: "Subtle Tick" },
];

const DURATION_OPTIONS: { value: number; label: string }[] = [
  { value: 3, label: "3 seconds" },
  { value: 4, label: "4 seconds" },
  { value: 7, label: "7 seconds" },
  { value: 0, label: "Never" },
];

const THEME_OPTIONS: { value: BuiltinTheme; label: string }[] = [
  { value: "bell_buddy", label: "Bell Buddy" },
  { value: "mochi_cat", label: "Mochi Cat" },
  { value: "minimal", label: "Minimal" },
];

const POSITION_OPTIONS: { value: OverlayPosition; label: string }[] = [
  { value: "top_center", label: "Top center" },
  { value: "top_right", label: "Top right" },
  { value: "bottom_right", label: "Bottom right" },
];

const NOTIFICATION_STATES: { key: AgentState; label: string }[] = [
  { key: "done", label: "Finished" },
  { key: "needs_input", label: "Needs input" },
  { key: "running", label: "Working" },
  { key: "error", label: "Failed" },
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
  const [appVersion, setAppVersion] = useState<string | null>(null);
  const [release, setRelease] = useState<string | null>(null);
  const [updateActivity, setUpdateActivity] = useState<"checking" | "installing" | null>(null);
  const [updateMessage, setUpdateMessage] = useState<string | null>(null);
  const [updateError, setUpdateError] = useState<string | null>(null);

  useEffect(() => {
    if (!isTauriRuntime()) return;

    let unlistenSettings: (() => void) | undefined;
    let unlistenMedia: (() => void) | undefined;

    void invoke<AppSettings>("get_settings").then(setSettings);
    void invoke<string>("get_app_version").then(setAppVersion).catch(() => {});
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

  const checkForUpdate = async () => {
    setUpdateActivity("checking");
    setRelease(null);
    setUpdateMessage(null);
    setUpdateError(null);
    try {
      const check = await invoke<UpdateCheck>("check_for_update");
      if (check.available) setRelease(check.latest);
      else setUpdateMessage("AgentBell is up to date.");
    } catch (error) {
      setUpdateError(String(error));
    } finally {
      setUpdateActivity(null);
    }
  };

  const installUpdate = async () => {
    setUpdateActivity("installing");
    setUpdateError(null);
    try {
      await invoke("install_update");
      setUpdateMessage("Restarting AgentBell…");
    } catch (error) {
      setUpdateError(String(error));
      setUpdateActivity(null);
    }
  };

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
        setStatusMsg("Custom media saved.");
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
        <div className="settings-heading">
          <h1>Settings</h1>
          {appVersion && <span className="app-version">v{appVersion}</span>}
        </div>
        <div className="settings-actions">
          <button type="button" className="action-btn" onClick={() => handleTest("done")}>
            Test alert
          </button>
          <button type="button" className="action-btn" disabled={updateActivity !== null || !isTauriRuntime()}
            onClick={() => void checkForUpdate()}>
            {updateActivity === "checking" ? "Checking…" : "Check for updates"}
          </button>
        </div>
      </header>

      {(release || updateError || updateMessage) && (
        <div className="update-panel" aria-busy={updateActivity === "installing"}>
          <div className="update-copy">
            {release && <p className="update-title">AgentBell {release}</p>}
            {updateError && <p className="update-error" role="alert">{updateError}</p>}
            {updateMessage && <p role="status">{updateMessage}</p>}
          </div>
          {release && (
            <button type="button" className="action-btn update-install" disabled={updateActivity !== null}
              onClick={() => void installUpdate()}>
              {updateActivity === "installing" ? "Installing…" : "Update and restart"}
            </button>
          )}
        </div>
      )}

      <section className="settings-section" aria-labelledby="notifications-heading">
        <h2 id="notifications-heading">Notifications</h2>
        <label className="setting-row select-row">
          <span>Dismiss after</span>
          <select value={settings.auto_hide_secs} onChange={(event) => void save({ auto_hide_secs: Number(event.target.value) })}>
            {DURATION_OPTIONS.map(({ value, label }) => <option key={value} value={value}>{label}</option>)}
          </select>
        </label>
        <label className="setting-row select-row">
          <span>Screen position</span>
          <select value={settings.position} onChange={(event) => void save({ position: event.target.value as OverlayPosition })}>
            {POSITION_OPTIONS.map(({ value, label }) => <option key={value} value={value}>{label}</option>)}
          </select>
        </label>
        <div className="setting-row">
          <span id="running-label">Show while working</span>
          <button type="button" role="switch" aria-labelledby="running-label" aria-checked={settings.show_running}
            className="switch" onClick={() => void save({ show_running: !settings.show_running })}>
            <span className="switch-thumb" />
          </button>
        </div>
        <div className="setting-row">
          <span id="autostart-label">Start on login</span>
          <button type="button" role="switch" aria-labelledby="autostart-label" aria-checked={autostart}
            className="switch" onClick={() => void handleToggleAutostart()}>
            <span className="switch-thumb" />
          </button>
        </div>
      </section>

      <section className="settings-section" aria-labelledby="sound-heading">
        <h2 id="sound-heading">Sound</h2>
        <div className="setting-row">
          <span id="mute-label">Mute chime</span>
          <button type="button" role="switch" aria-labelledby="mute-label" aria-checked={settings.muted}
            className="switch" onClick={() => void save({ muted: !settings.muted })}>
            <span className="switch-thumb" />
          </button>
        </div>
        <label className="setting-row select-row">
          <span>Chime</span>
          <select value={settings.sound_preset} disabled={settings.muted} onChange={(event) => {
            const sound_preset = event.target.value as SoundPreset;
            void save({ sound_preset });
            playStateChime("done", sound_preset, settings.volume);
          }}>
            {SOUND_PRESET_OPTIONS.map(({ value, label }) => <option key={value} value={value}>{label}</option>)}
          </select>
        </label>
        <div className="setting-row">
          <label htmlFor="chime-volume">Volume</label>
          <div className="volume-control">
            <input
              id="chime-volume"
              type="range"
              className="volume-slider"
              min={10}
              max={100}
              step={5}
              disabled={settings.muted}
              value={volumeDraft ?? settings.volume}
              aria-valuetext={`${volumeDraft ?? settings.volume}%`}
              onChange={(event) => {
                const volume = event.currentTarget.valueAsNumber;
                pendingVolume.current = volume;
                setVolumeDraft(volume);
              }}
              onPointerDown={(event) => event.currentTarget.setPointerCapture(event.pointerId)}
              onPointerUp={commitVolume}
              onLostPointerCapture={commitVolume}
              onPointerCancel={commitVolume}
              onKeyUp={commitVolume}
              onBlur={commitVolume}
            />
            <span className="slider-value">{volumeDraft ?? settings.volume}%</span>
          </div>
        </div>
      </section>

      <section className="settings-section" aria-labelledby="appearance-heading">
        <h2 id="appearance-heading">Appearance</h2>
        <label className="setting-row select-row">
          <span>Theme</span>
          <select value={theme} onChange={(event) => void save({ theme: event.target.value as BuiltinTheme })}>
            {THEME_OPTIONS.map(({ value, label }) => <option key={value} value={value}>{label}</option>)}
          </select>
        </label>
        <div className="appearance-preview" aria-label="Notification previews">
          {NOTIFICATION_STATES.map(({ key, label }) => (
            <button key={key} type="button" className="preview-state" aria-label={`Test ${label.toLowerCase()} notification`}
              title={`Test ${label.toLowerCase()} notification`}
              onClick={() => handleTest(key)}>
              {isMinimal ? <StatusIcon state={key} /> : (
                <CartoonStage state={key} theme={theme} customSrc={customMedia.slots[key]} poked={false} />
              )}
              <span>{label}</span>
            </button>
          ))}
        </div>
        {!isMinimal && (
          <details className="media-settings">
            <summary>Custom media</summary>
            {NOTIFICATION_STATES.map(({ key, label }) => (
              <div key={key} className="setting-row media-row">
                <span>{label}</span>
                <div className="media-actions">
                  <label className="action-btn upload-btn">
                    {customMedia.slots[key] ? "Change" : "Choose file"}
                    <input
                      type="file"
                      aria-label={`Choose ${label.toLowerCase()} media`}
                      accept="image/gif,image/webp,image/png,image/apng,image/jpeg"
                      onChange={(event) => void handleUploadGif(key, event)}
                    />
                  </label>
                  {customMedia.slots[key] && (
                    <button type="button" className="action-btn" aria-label={`Reset ${label.toLowerCase()} media`}
                      onClick={() => void handleClearSlot(key)}>Reset</button>
                  )}
                </div>
              </div>
            ))}
          </details>
        )}
      </section>

      {statusMsg && <p className="settings-note" role="status">{statusMsg}</p>}
    </main>
  );
}
