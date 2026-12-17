export type AgentState = "running" | "needs_input" | "done" | "error";

export type OverlayMode = "smart" | "always_on" | "notify_only";

export type VisualState = AgentState | "idle";

export type BuiltinTheme = "bell_buddy" | "mochi_cat";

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
