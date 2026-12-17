# AGENTS.md — AgentBell

Rules for AI agents and contributors working in `agentbell` (Rust Cargo workspace + Tauri v2 overlay + React/TypeScript UI).

## Source of Truth (Read First)
- Documentation index: `docs/README.md`
- Architecture & decisions: `docs/architecture.md`, `docs/adr/README.md`
- Local HTTP protocol & event contract: `docs/protocol.md`
- CLI adapter integration guide: `docs/adapters.md`
- Security rules (mandatory): `docs/security.md`
- Coding & verification: `docs/conventions.md`

## Spec-Driven Development Workflow (Required)
For any non-trivial feature, protocol change, CLI adapter, or overlay behavior change, create `docs/specs/<feature-slug>/` from `docs/specs/_template/` and follow all 6 stages in order:

1. **Spec (`01-spec.md`)** — Define problem, scope, acceptance criteria, protocol/UI impact, and security requirements.
2. **Clarify (`02-clarify.md`)** — Resolve ambiguities, edge cases, and OS/compositor assumptions. Ask the user before proceeding on high-risk or unclear requirements.
3. **Plan (`03-plan.md`)** — Design minimal file-level changes, security mitigations, and verification plan.
4. **Task (`04-tasks.md`)** — Break the plan into ordered atomic tasks.
5. **Code (`crates/`, `apps/overlay/`)** — Implement strictly per plan & tasks while following `docs/security.md` and `docs/conventions.md`.
6. **Evidence (`05-evidence.md`)** — Record real verification outputs (`bun run verify:all`), behavioral proof (happy + error paths), and security sign-off.

**Fast-track:** Trivial changes (typos, single-file non-security bug fixes) may skip `docs/specs/` and go directly to **Code + Evidence** in the final response.

## Architecture & Boundaries
- `crates/protocol` — Pure shared domain types, validation, and protocol constants. Must have **no** dependency on `crates/cli` or `apps/overlay`.
- `crates/cli` — Lightweight CLI binary (`agentbell`) depending only on `crates/protocol` and minimal crates so hook startup latency stays under 20ms.
- `apps/overlay/src-tauri` — Tauri v2 desktop daemon, local HTTP server, and session store. Depends on `crates/protocol`.
- `apps/overlay/src` — React + TypeScript floating overlay UI. Communicates with Rust via Tauri events/commands only.
- Do not introduce heavy runtime dependencies into `crates/cli` (keep hook invocations instant).

## Security Non-Negotiables
- Local HTTP server MUST bind strictly to `127.0.0.1` (never `0.0.0.0`).
- Enforce payload size limits and strict field validation in `crates/protocol` before storing or emitting events.
- Never log prompt contents, terminal output, environment variables, or secrets.
- Never silently mutate a user's external CLI config files without explicit user action and backup.
- No telemetry or outbound network requests.

## Branching & Git Workflow
- Default branch is `master`.
- Do not develop new features or fixes directly on `master`; create a dedicated branch per task (e.g. `feat/<slug>`, `fix/<slug>`, `docs/<slug>`, `chore/<slug>`), verify it, then merge into `master`.

## Verification Gate
Run before handoff:
- `bun run verify:fast` (`cargo fmt --check`, `cargo test --workspace`, `docs:check`)
- `bun run verify:all` (adds `cargo clippy --workspace --all-targets -- -D warnings`, `ui:typecheck`, `ui:build`)
- Update reference docs (`docs/protocol.md`, `docs/adapters.md`, `docs/architecture.md`, `docs/security.md`) whenever durable system behavior changes.

## Handoff Format
Report concisely in this order:
1. Result summary
2. Files changed (including `docs/specs/<slug>/` if applicable)
3. Exact verification commands run & outcomes
4. Residual risks or unverified items
