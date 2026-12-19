# 02 — Clarification: Daemon, Settings, and Toast Reliability

Resolve ambiguities and edge cases **before** writing `03-plan.md`.
If there are no open questions, record key assumptions explicitly.

## Open Questions & Decisions
| # | Question / Ambiguity | Decision | Rationale |
|---|---|---|---|
| Q1 | Handler limit? | 32 active handlers, then 503. | Bound application threads while allowing ordinary concurrent hooks. |
| Q2 | Supported settings? | Match UI: duration 0/3/4/7, volume 10–100, known sound and theme. | Avoid invalid timer values and unsupported UI states. |
| Q3 | Hover pause? | Eight seconds maximum. | Preserve Rust timing and align the visual indicator. |

## Edge Cases
- `tiny_http` does not expose a socket read timeout; a blocked body can retain one handler indefinitely. The handler cap bounds application resource use.
- A failed settings write or rename must preserve the prior in-memory value.

## Assumptions
- Invalid saved settings fall back to defaults on load.
