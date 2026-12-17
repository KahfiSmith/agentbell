import { useEffect, useState, type ChangeEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { CartoonStage } from "./CartoonStage";
import type {
  AgentState,
  AppSettings,
  BuiltinTheme,
  CustomMediaMap,
  OverlayPosition,
  VisualState,
} from "./types";

const SETTINGS_EVENT = "agentbell://settings";
const MEDIA_EVENT = "agentbell://media";

const DEFAULT_SETTINGS: AppSettings = {
  auto_hide_secs: 4,
  show_running: false,
  position: "top_center",
  muted: false,
  theme: "bell_buddy",
};

const DURATION_OPTIONS: { value: number; label: string }[] = [
  { value: 3, label: "3 detik" },
  { value: 4, label: "4 detik" },
  { value: 7, label: "7 detik" },
  { value: 0, label: "Tetap nempel" },
];

const POSITION_OPTIONS: { value: OverlayPosition; label: string }[] = [
  { value: "top_center", label: "Atas Tengah" },
  { value: "top_right", label: "Kanan Atas" },
  { value: "bottom_right", label: "Kanan Bawah" },
];

const CUSTOM_SLOTS: { key: VisualState; label: string }[] = [
  { key: "done", label: "Selesai (Done)" },
  { key: "needs_input", label: "Butuh Input" },
  { key: "running", label: "Lagi Generate" },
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
  const [statusMsg, setStatusMsg] = useState<string | null>(null);

  useEffect(() => {
    if (!isTauriRuntime()) return;

    let unlistenSettings: (() => void) | undefined;
    let unlistenMedia: (() => void) | undefined;

    void invoke<AppSettings>("get_settings").then(setSettings);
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
      }
    }
  };

  const handleTest = (state: AgentState) => {
    if (isTauriRuntime()) {
      void invoke("test_notification", { state });
    }
  };

  const handleUploadGif = async (
    slot: VisualState,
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
        setStatusMsg(`GIF custom untuk "${slot}" tersimpan!`);
      }
    } catch (err) {
      setStatusMsg(String(err));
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
      setStatusMsg(String(err));
    }
  };

  return (
    <main className="settings-page">
      <header className="settings-header">
        <div className="settings-brand">
          <CartoonStage
            state="done"
            theme={settings.theme}
            customSrc={customMedia.slots.done}
            poked={false}
            onPoke={() => handleTest("done")}
          />
          <div>
            <h1>AgentBell Settings</h1>
            <p>Atur notifikasi pop-up, posisi layar, suara, & GIF custom.</p>
          </div>
        </div>
        <button
          type="button"
          className="primary-btn"
          onClick={() => handleTest("done")}
        >
          Tes Notif
        </button>
      </header>

      <section className="settings-section">
        <h2>Notifikasi Pop-up</h2>

        <div className="field">
          <span className="field-label">Durasi tampil (ala WhatsApp)</span>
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
          <span className="field-label">Posisi muncul</span>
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
            <span className="toggle-title">Tampilkan saat sedang generate</span>
            <span className="toggle-sub">
              Kalau mati, notif hanya muncul sekali pas selesai / butuh input.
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
            <span className="toggle-title">Bisukan suara chime</span>
            <span className="toggle-sub">Notif tetap muncul tanpa suara.</span>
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
      </section>

      <section className="settings-section">
        <h2>Karakter Kartun & Custom GIF</h2>

        <div className="field">
          <span className="field-label">Karakter bawaan</span>
          <div className="seg-group">
            {(
              [
                { value: "bell_buddy", label: "Bell Buddy" },
                { value: "mochi_cat", label: "Mochi Cat" },
              ] as { value: BuiltinTheme; label: string }[]
            ).map((opt) => (
              <button
                key={opt.value}
                type="button"
                className={`seg-btn ${settings.theme === opt.value ? "seg-btn--on" : ""}`}
                onClick={() => void save({ theme: opt.value })}
              >
                {opt.label}
              </button>
            ))}
          </div>
        </div>

        <div className="slot-grid">
          {CUSTOM_SLOTS.map(({ key, label }) => {
            const hasCustom = Boolean(customMedia.slots[key]);
            return (
              <div key={key} className="slot-item">
                <span className="slot-name">{label}</span>
                <div className="slot-btns">
                  <label className="upload-btn">
                    {hasCustom ? "Ganti GIF" : "Pilih GIF"}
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
                      title="Kembalikan ke kartun bawaan"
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

        {statusMsg && <p className="settings-note">{statusMsg}</p>}
      </section>
    </main>
  );
}
