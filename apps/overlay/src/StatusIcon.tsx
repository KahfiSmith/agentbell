import type { AgentState } from "./types";

const STATUS_SYMBOLS: Record<AgentState, string> = {
  done: "✓",
  needs_input: "!",
  error: "×",
  running: "•••",
};

export function StatusIcon({ state }: { state: AgentState }) {
  return (
    <span className={`status-icon status-icon--${state}`} aria-hidden="true">
      {STATUS_SYMBOLS[state]}
    </span>
  );
}
