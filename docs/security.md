# Security & Privacy

`agentbell` runs continuously on a developer's workstation alongside sensitive terminal sessions. Security and privacy are first-class requirements.

## Threat Model & Controls

1. **Loopback-Only Networking & Browser CSRF / DNS-Rebinding Guard**
   - The local HTTP server MUST bind strictly to `127.0.0.1` (`SocketAddr::from(([127, 0, 0, 1], port))`).
   - Never bind to `0.0.0.0` or expose the daemon on LAN interfaces.
   - Reject any request carrying an `Origin` header (`403 Forbidden`) so untrusted websites in a browser cannot trigger notifications or open Settings.
   - Reject non-loopback `Host` headers (`403 Forbidden`) to mitigate DNS rebinding.

2. **Strict Input Validation & Bounds**
   - All `POST /v1/events` payloads are capped at 8 KB and validated through `crates/protocol::AgentEvent::validate()`.
   - Reject malformed JSON (`400 Bad Request`), oversized payloads (`413 Payload Too Large`), and unknown routes (`404 Not Found`).
   - Session store caps maximum retained sessions (default `32`) to prevent unbounded memory growth.
   - HTTP request handling is capped at 32 concurrent handlers; excess requests receive `503 Service Unavailable`. A stalled body occupies one handler without blocking other requests. `tiny_http` does not expose a body read timeout, so 32 stalled local clients can still exhaust the handler pool until they disconnect.
   - Settings updates validate allowed values and replace the settings file before publishing the new in-memory state.

3. **Zero Prompt / Secret Capture**
   - Never read, store, or transmit prompt text, model responses, shell history, or environment variables.
   - Only short metadata (`session_id`, `agent`, `state`, optional `label` / short status `message`) is accepted.

4. **Safe Dotfile & Hook Handling**
   - `agentbell hook-snippet` is read-only and prints configuration for the user to inspect.
   - `agentbell setup` asks for explicit confirmation (unless `--yes` is passed), supports `--dry-run`, installs Antigravity as an isolated plugin, and writes a timestamped `.agentbell.bak` backup before modifying any existing config file.

5. **Offline & Zero Telemetry**
   - Notifications and hooks use loopback. AgentBell contacts GitHub only when the user requests an update check or installation.
   - The desktop updater can be invoked only from Settings. It runs the installed sibling CLI with fixed arguments. The CLI validates the selected release archive against the published SHA-256 checksum before replacing binaries.
   - Web Audio chimes are synthesized locally with no remote asset fetches.
