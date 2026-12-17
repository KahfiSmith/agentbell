# 03 — Technical Plan: <Feature Name>

Design the minimal, clean implementation based on `01-spec.md` and `02-clarify.md`.

## Files to Create / Modify
| Action | Path | Purpose |
|---|---|---|
| Create | `crates/...` | ... |
| Modify | `apps/overlay/...` | ... |

## Data & Control Flow
<Short flow: CLI/Hook -> Local HTTP API -> SessionStore -> Tauri Event -> Overlay UI>

## Security Threat & Mitigation Check
- **Loopback & Port Binding:** <how verified>
- **Input Validation & Bounds:** <protocol validation + payload size cap>
- **Data Exposure & Logging:** <no prompt content or secrets logged>
- **Dotfile / System Safety:** <read-only or explicit backup>

## Verification Plan
- Unit / integration tests to add: <list `#[test]` cases covering happy and error paths>
- Commands: `bun run verify:all`
- Reference docs to sync: <`docs/protocol.md`, `docs/adapters.md`, `docs/architecture.md`, `docs/security.md`>
