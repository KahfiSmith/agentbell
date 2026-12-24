import type { BuiltinTheme, VisualState } from "./types";

interface CartoonStageProps {
  state: VisualState;
  theme: Exclude<BuiltinTheme, "minimal">;
  customSrc?: string;
  poked: boolean;
  onPoke: () => void;
}

export function CartoonStage({
  state,
  theme,
  customSrc,
  poked,
  onPoke,
}: CartoonStageProps) {
  return (
    <button
      type="button"
      className={`mascot-stage mascot-stage--${state} ${poked ? "mascot-stage--poked" : ""}`}
      title="Click character!"
      onClick={onPoke}
    >
      {customSrc ? (
        <img
          className="mascot-gif"
          src={customSrc}
          alt={`AgentBell ${state}`}
          draggable={false}
        />
      ) : theme === "mochi_cat" ? (
        <MochiCat state={state} />
      ) : (
        <BellBuddy state={state} />
      )}
    </button>
  );
}

function BellBuddy({ state }: { state: VisualState }) {
  const bodyFill =
    state === "done"
      ? "#4ade80"
      : state === "needs_input"
        ? "#fbbf24"
        : state === "error"
          ? "#fb7185"
          : state === "running"
            ? "#38bdf8"
            : "#a78bfa";

  const cheekFill = state === "error" ? "#fda4af" : "#f472b6";

  return (
    <svg
      className={`cartoon-svg cartoon-svg--${state}`}
      viewBox="0 0 64 64"
      fill="none"
    >
      {/* Sparkles on done */}
      {state === "done" && (
        <g className="sparkles">
          <path d="M10 14l2-4 2 4 4 2-4 2-2 4-2-4-4-2 4-2z" fill="#fde047" />
          <path d="M52 10l1.5-3 1.5 3 3 1.5-3 1.5-1.5 3-1.5-3-3-1.5 3-1.5z" fill="#6ee7b7" />
        </g>
      )}
      {/* Exclamation on needs_input */}
      {state === "needs_input" && (
        <g className="exclaim">
          <rect x="51" y="8" width="4" height="11" rx="2" fill="#fde047" />
          <circle cx="53" cy="23" r="2.3" fill="#fde047" />
        </g>
      )}
      {/* Top knob */}
      <circle cx="32" cy="11" r="4.5" fill={bodyFill} stroke="#111827" strokeWidth="2.8" />
      {/* Bell body (cute rounded cartoon dome) */}
      <path
        d="M14 42C14 25 20 14 32 14C44 14 50 25 50 42C52 44.5 53 47 51 49H13C11 47 12 44.5 14 42Z"
        fill={bodyFill}
        stroke="#111827"
        strokeWidth="2.8"
        strokeLinejoin="round"
      />
      {/* Highlight */}
      <path
        d="M21 23C22.5 19.5 25.5 17.8 29 17.5"
        stroke="rgba(255,255,255,0.65)"
        strokeWidth="3"
        strokeLinecap="round"
      />
      {/* Clapper */}
      <circle
        className="clapper"
        cx="32"
        cy="53"
        r="4.5"
        fill="#fde047"
        stroke="#111827"
        strokeWidth="2.6"
      />
      {/* Cheeks */}
      <ellipse cx="21" cy="38" rx="3.2" ry="2" fill={cheekFill} opacity="0.65" />
      <ellipse cx="43" cy="38" rx="3.2" ry="2" fill={cheekFill} opacity="0.65" />

      {/* Face per state */}
      {state === "done" ? (
        <g stroke="#111827" strokeWidth="2.6" strokeLinecap="round" fill="none">
          <path d="M21 33c1.5-2.5 4.5-2.5 6 0" />
          <path d="M37 33c1.5-2.5 4.5-2.5 6 0" />
          <path d="M27 39c2.5 3 7.5 3 10 0" />
        </g>
      ) : state === "error" ? (
        <g stroke="#111827" strokeWidth="2.6" strokeLinecap="round" fill="none">
          <path d="M22 30l5 5M27 30l-5 5" />
          <path d="M37 30l5 5M42 30l-5 5" />
          <path d="M27 42c2-2 8-2 10 0" />
        </g>
      ) : state === "needs_input" ? (
        <g>
          <circle cx="24" cy="32" r="3.2" fill="#111827" />
          <circle cx="40" cy="32" r="3.2" fill="#111827" />
          <circle cx="25" cy="31" r="1.1" fill="#ffffff" />
          <circle cx="41" cy="31" r="1.1" fill="#ffffff" />
          <circle cx="32" cy="40" r="3" fill="#111827" />
        </g>
      ) : (
        <g className="eyes-blink">
          <circle cx="24" cy="33" r="3" fill="#111827" />
          <circle cx="40" cy="33" r="3" fill="#111827" />
          <circle cx="25" cy="32" r="1" fill="#ffffff" />
          <circle cx="41" cy="32" r="1" fill="#ffffff" />
          <path
            d={state === "running" ? "M29 39h6" : "M28 39c2 1.8 6 1.8 8 0"}
            stroke="#111827"
            strokeWidth="2.5"
            strokeLinecap="round"
          />
        </g>
      )}
    </svg>
  );
}

function MochiCat({ state }: { state: VisualState }) {
  const fur =
    state === "done"
      ? "#fef08a"
      : state === "needs_input"
        ? "#fed7aa"
        : state === "error"
          ? "#fecdd3"
          : "#f8fafc";

  return (
    <svg
      className={`cartoon-svg cartoon-svg--${state}`}
      viewBox="0 0 64 64"
      fill="none"
    >
      {state === "done" && (
        <g className="sparkles">
          <path d="M8 15l2-4 2 4 4 2-4 2-2 4-2-4-4-2 4-2z" fill="#4ade80" />
          <path d="M53 11l1.5-3 1.5 3 3 1.5-3 1.5-1.5 3-1.5-3-3-1.5 3-1.5z" fill="#fde047" />
        </g>
      )}
      {/* Ears */}
      <path
        d="M15 26L14 11L27 19Z"
        fill={fur}
        stroke="#111827"
        strokeWidth="2.8"
        strokeLinejoin="round"
      />
      <path
        d="M49 26L50 11L37 19Z"
        fill={fur}
        stroke="#111827"
        strokeWidth="2.8"
        strokeLinejoin="round"
      />
      <path d="M17 22L17 15L23 19Z" fill="#f9a8d4" />
      <path d="M47 22L47 15L41 19Z" fill="#f9a8d4" />
      {/* Round mochi body */}
      <ellipse
        cx="32"
        cy="37"
        rx="21"
        ry="18"
        fill={fur}
        stroke="#111827"
        strokeWidth="2.8"
      />
      {/* Cheeks */}
      <ellipse cx="19" cy="40" rx="3.4" ry="2.1" fill="#f472b6" opacity="0.65" />
      <ellipse cx="45" cy="40" rx="3.4" ry="2.1" fill="#f472b6" opacity="0.65" />

      {state === "done" ? (
        <g stroke="#111827" strokeWidth="2.6" strokeLinecap="round" fill="none">
          <path d="M21 35c1.5-2.5 4.5-2.5 6 0" />
          <path d="M37 35c1.5-2.5 4.5-2.5 6 0" />
          <path d="M28 40c1.5 2 2.5 2 4 0c1.5 2 2.5 2 4 0" />
        </g>
      ) : state === "error" ? (
        <g stroke="#111827" strokeWidth="2.6" strokeLinecap="round" fill="none">
          <path d="M22 33l4.5 4.5M26.5 33L22 37.5" />
          <path d="M37.5 33l4.5 4.5M42 33l-4.5 4.5" />
          <path d="M28 43c2-2 6-2 8 0" />
        </g>
      ) : (
        <g className="eyes-blink">
          <circle cx="24" cy="35" r="3" fill="#111827" />
          <circle cx="40" cy="35" r="3" fill="#111827" />
          <circle cx="25" cy="34" r="1" fill="#ffffff" />
          <circle cx="41" cy="34" r="1" fill="#ffffff" />
          <path
            d="M28.5 40c1.3 1.5 2.2 1.5 3.5 0c1.3 1.5 2.2 1.5 3.5 0"
            stroke="#111827"
            strokeWidth="2.3"
            strokeLinecap="round"
            fill="none"
          />
        </g>
      )}
    </svg>
  );
}
