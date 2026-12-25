# Documentation

Lean, spec-driven documentation for `agentbell` (Rust CLI + Tauri v2 animated floating overlay).

## Reference Docs (Source of Truth)

- [Architecture](architecture.md) — System design, workspace boundaries, dependency direction, Linux Wayland/XWayland behavior.
- [ADRs](adr/README.md) — Architecture decision records.
- [Local Protocol](protocol.md) — Localhost HTTP API contract, event schema, states, and validation rules.
- [CLI Adapters](adapters.md) — Integrating Antigravity CLI, Claude Code, Gemini CLI, Codex, OpenCode, and `agentbell wrap`.
- [Security](security.md) — Threat model, loopback-only rules, input bounds, privacy, and hook safety.
- [Conventions](conventions.md) — Rust & TypeScript standards, testing, and verification commands.

## Spec-Driven Development (`docs/specs/`)

Every non-trivial feature, protocol change, or CLI adapter follows the 6-stage SDD workflow inside `docs/specs/<feature-slug>/` (copied from `docs/specs/_template/`):

1. `01-spec.md` — Problem, scope, acceptance criteria, protocol/UI impact, security requirements.
2. `02-clarify.md` — Ambiguities, edge cases, OS/compositor assumptions, and resolved decisions.
3. `03-plan.md` — Technical design, touched files, security mitigations, verification plan.
4. `04-tasks.md` — Ordered atomic implementation checklist.
5. **Code** — Implementation in `crates/` and `apps/overlay/` matching the plan.
6. `05-evidence.md` — Verification outputs (`bun run verify:all`), test evidence, and security sign-off.

Trivial changes (typos, single-file non-security bug fixes) may fast-track directly to **Code + Evidence** in the handoff summary.

### Implemented Specs
- [Settings Dropdowns and Toast Timing](specs/settings-dropdown-toast/01-spec.md) — Themed menus, more room for custom media, and uninterrupted countdowns.
- [Settings Updates](specs/settings-updates/01-spec.md) — Update from Settings, green accents, and a smooth countdown.
- [Desktop UI Refresh](specs/desktop-ui-refresh/01-spec.md) — Status-first alerts and grouped desktop preferences.
- [Linux Desktop Icons](specs/linux-desktop-icons/01-spec.md) — Package and install the AgentBell icon for Linux application and autostart launchers.
- [Settings Reopen and Focus](specs/settings-reopen-focus/01-spec.md) — Reuse the Settings window and present it in front when reopened from the tray or CLI.
- [Larger Desktop Tray Icon](specs/larger-tray-icon/01-spec.md) — A transparent bell mark sized for the desktop panel.
- [Repository Audit Fixes](specs/audit-regressions/01-spec.md) — Hooks, session status, toast duration, and monitor positioning regressions.
- [Minimal Notification Theme](specs/minimal-notification-theme/01-spec.md) — Icon-based toast theme selectable alongside Bell Buddy and Mochi Cat.
- [Core MVP (Protocol, CLI, Animated Overlay)](specs/core-mvp/01-spec.md) — **Verified (Linux MVP)** (Loopback event API, `agentbell` CLI, Tauri v2 floating bell overlay for Linux-first cross-platform use).
- [Smart Overlay Modes](specs/smart-overlay-modes/01-spec.md) — **Verified** (Dynamic Island `smart` / `always_on` / `notify_only` modes, native window show/hide & dynamic sizing, `agentbell show`).
- [WhatsApp-Style Toast & Standalone Settings](specs/toast-and-settings/01-spec.md) — **Verified** (Clean auto-hiding toast, separate Settings window via `agentbell settings`, persistent `~/.config/agentbell/settings.json`).
- [Cross-Platform Autostart, CI Matrix & Release](specs/cross-platform-release/01-spec.md) — **Verified** (Linux/macOS/Windows login autostart, 3-OS GitHub Actions CI matrix, tag-triggered Release archives + SHA-256 checksums).
