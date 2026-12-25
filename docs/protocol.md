# Local Protocol & HTTP API

`agentbell` uses a minimal JSON-over-HTTP protocol bound strictly to loopback (`127.0.0.1`).

- **Default address:** `http://127.0.0.1:47821`
- **Port override:** `AGENTBELL_PORT` environment variable (1024–65535)

## Agent States

| State | Meaning | Cartoon Toast Visual | Audio |
|---|---|---|---|
| `running` | Agent is actively generating or running tools (opt-in via `show_running`) | Sky-blue border + bobbing cartoon / custom `running` GIF | Silent |
| `needs_input` | Agent paused waiting for user approval or answer | Amber border + hopping cartoon / custom `needs_input` GIF + countdown bar | Soft attention chime |
| `done` | Prompt turn completed | Emerald border + celebrating cartoon / custom `done` GIF + countdown bar | Pleasant completion chime |
| `error` | Command or prompt failed | Rose-red border + shaking cartoon / custom `error` GIF + countdown bar | Low error tone |

The Minimal theme shows a blue ellipsis for `running`, an amber exclamation mark for `needs_input`, a green check mark for `done`, and a red cross for `error`. Countdown behavior follows the same settings as the cartoon themes.

## Endpoints

### `GET /v1/health`
Returns daemon liveness and active session count.

Response (`200 OK`):
```json
{
  "status": "ok",
  "version": "0.1.0",
  "active_sessions": 2
}
```

### `POST /v1/events`
Creates or updates a session in the overlay store.

Request body:
```json
{
  "session_id": "term-42",
  "agent": "antigravity",
  "state": "done",
  "label": "api-refactor",
  "message": "Finished generating migration"
}
```

Validation rules (enforced in `crates/protocol`):
- Body size limit: `8192` bytes max (`413 Payload Too Large` if exceeded).
- `session_id`: required, 1–128 chars, trimmed, non-empty.
- `agent`: required, 1–64 chars, trimmed, non-empty.
- `state`: required, one of `running | needs_input | done | error`.
- `label`: optional, max 96 chars.
- `message`: optional, max 240 chars.

The daemon processes up to 32 HTTP requests concurrently. When all handlers are occupied, it returns `503 Service Unavailable`; clients may retry.

Response (`200 OK`): returns the updated `SessionSnapshot`.

### `GET /v1/sessions`
Returns all current sessions sorted by most recently updated first.

Response (`200 OK`):
```json
[
  {
    "session_id": "term-42",
    "agent": "antigravity",
    "state": "done",
    "label": "api-refactor",
    "message": "Finished generating migration",
    "updated_at_ms": 1765960000000
  }
]
```

### `DELETE /v1/sessions/:session_id`
Dismisses a session from the overlay.

- Returns `200 OK` with `{"dismissed": true}` if found.
- Returns `404 Not Found` if `session_id` does not exist.

### `POST /v1/show`
Queues or shows a preview toast notification.

Response (`200 OK`):
```json
{
  "shown": true
}
```

### `POST /v1/settings`
Opens and focuses the standalone **AgentBell Settings** window (which hides on close so the daemon keeps running in the background).

Response (`200 OK`):
```json
{
  "opened": true
}
```

## Toast Presentation

The toast shows the status and the agent name. Session labels and messages remain available in the event contract and session queries.

The webview interpolates the countdown between daemon samples. The Rust clock controls pause and expiration.

The overlay displays one toast at a time. Up to eight important notifications wait for the visible toast to expire or be dismissed. Queued events for the same session coalesce, and `needs_input` is shown first among queued events. A running toast gives way to important events and does not wait in the queue. Dismissing a session removes its pending toast and advances the queue if the toast was visible. Changing the display duration affects subsequent toasts.

## Persistent Settings (`~/.config/agentbell/settings.json`)

Configured via the standalone **AgentBell Settings** window (System Tray → *Open Settings* or `agentbell settings`):

| Field | Default | Description |
|---|---|---|
| `auto_hide_secs` | `4` | Seconds before a `done`, `needs_input`, or `error` toast auto-hides (`3`, `4`, `7`, or `0` = stay pinned). Hover pauses it for up to eight seconds total per toast. A visible `running` toast has no countdown. |
| `show_running` | `false` | When `false`, pop-up appears only on `done`, `needs_input`, or `error` (WhatsApp-style single alert). |
| `position` | `top_center` | Screen placement: `top_center`, `top_right`, or `bottom_right`. |
| `muted` | `false` | Silence synthesized Web Audio chimes. |
| `sound_preset` | `soft_bell` | Synthesized chime preset: `soft_bell`, `classic_ding`, `arcade_pop`, or `subtle_tick`. |
| `volume` | `80` | Chime volume percentage (`10`–`100`). |
| `theme` | `bell_buddy` | Theme options are `bell_buddy`, `mochi_cat`, and `minimal`. Custom `.gif`/`.webp`/`.png`/`.apng`/`.jpg` files in `~/.config/agentbell/custom/` override the cartoon buddies per state. Minimal always uses status icons. |

The daemon rejects unsupported durations, volumes, sound presets, and themes when settings are updated. A failed save leaves the active settings unchanged.
