export type AgentState = "running" | "needs_input" | "done" | "error";

export interface SessionSnapshot {
  session_id: string;
  agent: string;
  state: AgentState;
  label?: string;
  message?: string;
  updated_at_ms: number;
}
