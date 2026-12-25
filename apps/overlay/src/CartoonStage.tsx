import type { BuiltinTheme, VisualState } from "./types";

interface CartoonStageProps {
  state: VisualState;
  theme: Exclude<BuiltinTheme, "minimal">;
  customSrc?: string;
  poked: boolean;
  onPoke?: () => void;
}

export function CartoonStage({
  state,
  theme,
  customSrc,
  poked,
  onPoke,
}: CartoonStageProps) {
  const className = `mascot-stage mascot-stage--${state} ${poked ? "mascot-stage--poked" : ""}`;
  const artwork = customSrc ? (
    <img className="mascot-gif" src={customSrc} alt="" draggable={false} />
  ) : theme === "mochi_cat" ? (
    <MochiCat state={state} />
  ) : (
    <BellBuddy state={state} />
  );

  return onPoke ? (
    <button type="button" className={className} aria-label="Dismiss notification from mascot"
      onClick={(event) => {
        event.stopPropagation();
        onPoke();
      }}>
      {artwork}
    </button>
  ) : (
    <span className={className} aria-hidden="true">{artwork}</span>
  );
}

const BELL_COLOR: Record<VisualState, string> = {
  idle: "#b9aafa",
  running: "#8bc9f7",
  needs_input: "#f4c475",
  done: "#79d8ab",
  error: "#ff929c",
};

const BELL_FACE: Record<VisualState, string> = {
  idle: "M24 32v2m16-2v2m-11 4q3 3 6 0",
  running: "M24 32v2m16-2v2m-11 5h6",
  needs_input: "M24 31v3m16-3v3m-6 6a2 2 0 1 1-4 0 2 2 0 1 1 4 0Z",
  done: "M21 34q3-5 6 0m10 0q3-5 6 0m-15 3q4 5 8 0",
  error: "M21 31l5 3-5 2m22-5-5 3 5 2m-14 4q3-3 6 0",
};

function BellBuddy({ state }: { state: VisualState }) {
  const color = BELL_COLOR[state];

  return (
    <svg
      aria-hidden="true"
      className={`cartoon-svg cartoon-svg--${state}`}
      viewBox="0 0 64 64"
      fill="none"
    >
      <circle cx="32" cy="13" r="5" fill={color} />
      <circle cx="32" cy="49" r="8" fill={color} />
      <path
        d="M13 36v-4a19 19 0 0 1 38 0v4c0 5 3 8 5 12a3 3 0 0 1-3 4H11a3 3 0 0 1-3-4c2-4 5-7 5-12Z"
        fill={color}
        stroke="#151924"
        strokeWidth="2"
      />
      <path d="M10 47h44l2 2a3 3 0 0 1-3 3H11a3 3 0 0 1-3-3Z" fill="#151924" opacity=".18" />
      <path d="M19 29c1-5 4-8 8-10" stroke="#f4f7f9" strokeWidth="2.5" strokeLinecap="round" opacity=".65" />
      <path d="M18 40h3m22 0h3" stroke="#151924" strokeWidth="3" strokeLinecap="round" opacity=".2" />
      <path d={BELL_FACE[state]} stroke="#151924" strokeWidth="2.8" strokeLinecap="round" strokeLinejoin="round" />
      {state === "done" && <path d="M53 9v8m-4-4h8" stroke="#f4c475" strokeWidth="2.5" strokeLinecap="round" />}
      {state === "needs_input" && <path d="M54 9v5m0 4h.01" stroke="#f4c475" strokeWidth="3" strokeLinecap="round" />}
    </svg>
  );
}

const CAT_FACE: Record<VisualState, string> = {
  idle: "M23 32v2m18-2v2m-14 6q2 4 5 0 3 4 5 0",
  running: "M23 30v3m18-3v3m-13 7h8",
  needs_input: "M23 31v3m18-3v3m-7 8a2 2 0 1 1-4 0 2 2 0 1 1 4 0Z",
  done: "M20 34q3-5 6 0m12 0q3-5 6 0m-17 6q2 4 5 0 3 4 5 0",
  error: "M20 31l6 3-6 2m24-5-6 3 6 2m-15 7q3-4 6 0",
};

function MochiCat({ state }: { state: VisualState }) {
  return (
    <svg
      aria-hidden="true"
      className={`cartoon-svg cartoon-svg--${state}`}
      viewBox="0 0 64 64"
      fill="none"
    >
      <path
        d="M11 30 10 13a3 3 0 0 1 5-3l11 10a23 23 0 0 1 12 0l11-10a3 3 0 0 1 5 3l-1 17c4 5 5 10 3 15-3 8-12 12-24 12S11 53 8 45c-2-5-1-10 3-15Z"
        fill="#fff2dc"
        stroke="#151924"
        strokeWidth="2"
        strokeLinejoin="round"
      />
      <path d="m15 17 7 6-6 5Zm34 0-7 6 6 5Z" fill="#eea0ad" />
      <path d="M30 22v5m5-5v3" stroke="#cda9ad" strokeWidth="2" strokeLinecap="round" />
      <path d="M11 45c5 6 12 8 21 8s16-2 21-8c-3 7-11 10-21 10s-18-3-21-10Z" fill="#eacdb5" />
      <path d="M14 40h5m26 0h5" stroke="#eea0ad" strokeWidth="3.5" strokeLinecap="round" />
      <path d="M31 37h2" stroke="#b36f7a" strokeWidth="2.5" strokeLinecap="round" />
      <path d={CAT_FACE[state]} stroke="#322936" strokeWidth="2.6" strokeLinecap="round" strokeLinejoin="round" />
      {state === "done" && <path d="M57 17v8m-4-4h8" stroke="#79d8ab" strokeWidth="2.5" strokeLinecap="round" />}
      {state === "needs_input" && <path d="M58 15v5m0 4h.01" stroke="#f4c475" strokeWidth="3" strokeLinecap="round" />}
    </svg>
  );
}
