export type AgentState = "running" | "needs_input" | "done" | "error";

export type VisualState = AgentState | "idle";

export type BuiltinTheme = "bell_buddy" | "mochi_cat" | "minimal";

export type OverlayPosition = "top_center" | "top_right" | "bottom_right";

export type SoundPreset = "soft_bell" | "classic_ding" | "arcade_pop" | "subtle_tick";

export interface AppSettings {
  auto_hide_secs: number;
  show_running: boolean;
  position: OverlayPosition;
  muted: boolean;
  sound_preset: SoundPreset;
  volume: number;
  theme: BuiltinTheme;
}

export interface SessionSnapshot {
  session_id: string;
  agent: string;
  state: AgentState;
  label?: string;
  message?: string;
  updated_at_ms: number;
}

export interface CustomMediaMap {
  dir: string;
  slots: Partial<Record<VisualState, string>>;
}
