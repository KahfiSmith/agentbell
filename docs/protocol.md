# Local Protocol & HTTP API

`agentbell` uses a minimal JSON-over-HTTP protocol bound strictly to loopback (`127.0.0.1`).

- **Default address:** `http://127.0.0.1:47821`
- **Port override:** `AGENTBELL_PORT` environment variable (1024–65535)

## Agent States

| State | Meaning | Overlay Visual | Audio |
|---|---|---|---|
| `running` | Agent is actively generating or running tools | Blue pulsing bell + soft orbit ring | Silent |
| `needs_input` | Agent paused waiting for user approval or answer | Amber bouncing bell + urgent pulse | Soft attention chime |
| `done` | Prompt turn completed | Emerald ringing bell + glow burst | Pleasant completion chime |
| `error` | Command or prompt failed | Red shaking bell | Low error tone |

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
Shows a quick preview toast notification on screen.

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

## Overlay Visibility Modes (`OverlayMode`)

| Mode | Idle | `running` | `needs_input` / `done` / `error` |
|---|---|---|---|
| `smart` (default) | Hidden | Compact mini pill | Expanded ringing pill (stays pinned until dismissed) |
| `always_on` | Compact pill | Compact mini pill | Expanded ringing pill |
| `notify_only` | Hidden | Hidden | Expanded ringing pill (stays pinned until dismissed) |
