import type { AgentState, SoundPreset } from "./types";

let sharedCtx: AudioContext | null = null;

function getAudioContext(): AudioContext | null {
  if (typeof window === "undefined") return null;
  const Ctx = window.AudioContext;
  if (!Ctx) return null;
  if (!sharedCtx) {
    sharedCtx = new Ctx();
  }
  if (sharedCtx.state === "suspended") {
    void sharedCtx.resume();
  }
  return sharedCtx;
}

function playTone(
  ctx: AudioContext,
  freq: number,
  startOffset: number,
  duration: number,
  gainPeak: number,
  type: OscillatorType = "sine",
) {
  const now = ctx.currentTime + startOffset;
  const osc = ctx.createOscillator();
  const gain = ctx.createGain();

  osc.type = type;
  osc.frequency.setValueAtTime(freq, now);

  gain.gain.setValueAtTime(0.0001, now);
  gain.gain.exponentialRampToValueAtTime(Math.max(0.0002, gainPeak), now + 0.014);
  gain.gain.exponentialRampToValueAtTime(0.0001, now + duration);

  osc.connect(gain);
  gain.connect(ctx.destination);

  osc.start(now);
  osc.stop(now + duration + 0.02);
}

export function playStateChime(
  state: AgentState,
  preset: SoundPreset = "soft_bell",
  volume = 80,
) {
  const ctx = getAudioContext();
  if (!ctx) return;

  const scale = Math.min(1, Math.max(0.1, volume / 100));

  if (state === "error") {
    playTone(ctx, 440, 0.0, 0.16, 0.13 * scale, "triangle");
    playTone(ctx, 329.63, 0.12, 0.24, 0.12 * scale, "triangle");
    return;
  }

  if (state === "needs_input") {
    playTone(ctx, 880, 0.0, 0.15, 0.12 * scale, "sine");
    playTone(ctx, 987.77, 0.13, 0.19, 0.12 * scale, "sine");
    return;
  }

  if (state !== "done") return;

  switch (preset) {
    case "classic_ding":
      playTone(ctx, 1318.51, 0.0, 0.55, 0.16 * scale, "sine");
      playTone(ctx, 2637.02, 0.0, 0.25, 0.06 * scale, "triangle");
      break;
    case "arcade_pop":
      playTone(ctx, 587.33, 0.0, 0.1, 0.12 * scale, "triangle");
      playTone(ctx, 880.0, 0.07, 0.11, 0.13 * scale, "triangle");
      playTone(ctx, 1174.66, 0.14, 0.24, 0.14 * scale, "sine");
      break;
    case "subtle_tick":
      playTone(ctx, 1200, 0.0, 0.06, 0.09 * scale, "sine");
      playTone(ctx, 1600, 0.06, 0.09, 0.07 * scale, "sine");
      break;
    case "soft_bell":
    default:
      playTone(ctx, 1046.5, 0.0, 0.28, 0.15 * scale, "sine");
      playTone(ctx, 1567.98, 0.09, 0.42, 0.13 * scale, "triangle");
      break;
  }
}
