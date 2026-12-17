# 05 — Evidence: <Feature Name>

Completed **after** implementation (`Code`) on the exact final revision.

## Verification Commands
| Command | Result | Notes |
|---|---|---|
| `bun run verify:fast` (`cargo fmt --check`, `cargo test`, `docs:check`) | PASS / FAIL | |
| `bun run rust:clippy` | PASS / FAIL | |
| `bun run ui:typecheck` | PASS / FAIL | |
| `bun run ui:build` | PASS / FAIL | |
| `bun run verify:all` | PASS / FAIL | |

## Behavioral Evidence
- **Happy path:** <test name or CLI/overlay runtime output summary>
- **Error / edge path:** <validation error / 400 / 404 / 413 / daemon-offline evidence>

## Security Sign-Off
- [ ] Local HTTP server binds strictly to `127.0.0.1`
- [ ] All event payloads validated via `crates/protocol` with 8 KB size cap
- [ ] No prompt contents, terminal output, or secrets stored or logged
- [ ] External CLI configs are not silently modified
- [ ] Reference docs synchronized

## Residual Risks / Follow-ups
- <None, or list known limits/follow-ups>
