import type { AgentState } from "./types";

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
  gain.gain.exponentialRampToValueAtTime(gainPeak, now + 0.015);
  gain.gain.exponentialRampToValueAtTime(0.0001, now + duration);

  osc.connect(gain);
  gain.connect(ctx.destination);

  osc.start(now);
  osc.stop(now + duration + 0.02);
}

export function playStateChime(state: AgentState) {
  const ctx = getAudioContext();
  if (!ctx) return;

  if (state === "done") {
    // Bright two-note bell chime (C6 -> G6)
    playTone(ctx, 1046.5, 0.0, 0.28, 0.14, "sine");
    playTone(ctx, 1567.98, 0.09, 0.42, 0.12, "triangle");
  } else if (state === "needs_input") {
    // Gentle double tap (A5 -> A5)
    playTone(ctx, 880, 0.0, 0.16, 0.11, "sine");
    playTone(ctx, 987.77, 0.14, 0.2, 0.11, "sine");
  } else if (state === "error") {
    // Soft low descending cue
    playTone(ctx, 440, 0.0, 0.18, 0.11, "triangle");
    playTone(ctx, 329.63, 0.13, 0.26, 0.1, "triangle");
  }
}
