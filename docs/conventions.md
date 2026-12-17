# Conventions & Development

## Coding Standards

### Rust (`crates/`, `apps/overlay/src-tauri`)
- Follow `cargo fmt` and zero-warning `cargo clippy --workspace --all-targets -- -D warnings`.
- Keep `crates/protocol` pure and dependency-light (`serde`, `serde_json` only).
- Keep `crates/cli` fast to start (avoid heavy async runtimes).
- Return explicit `Result<T, E>` errors with context; never `unwrap()` on untrusted input or network I/O outside tests.

### Frontend (`apps/overlay/src`)
- TypeScript strict mode (`tsc --noEmit` must pass with zero errors).
- Keep UI animations GPU-friendly (`transform`, `opacity`) and respect `prefers-reduced-motion`.
- Mirror `crates/protocol` field names exactly (`session_id`, `agent`, `state`, `label`, `message`, `updated_at_ms`).

## Testing
- Unit tests live beside the Rust modules (`#[cfg(test)] mod tests`) covering happy paths, validation errors, store eviction, and HTTP error paths.
- Run `cargo test --workspace` after every Rust change.

## Git & Branching

- Default branch: `master`.
- Develop every new feature, fix, or docs update on a dedicated branch (`feat/<slug>`, `fix/<slug>`, `docs/<slug>`, `chore/<slug>`) and merge into `master` after verification passes.
- Use Conventional Commits (`feat(...)`, `fix(...)`, `docs:`, `chore:`, `ci:`).

## Setup & Verification Commands

```bash
# Install overlay UI deps
bun run ui:install

# Run Linux overlay (Wayland/XWayland safe)
./scripts/run-linux.sh

# Verification harness
bun run docs:check   # Validate docs links, paths, and SDD template
bun run verify:fast  # cargo fmt --check + cargo test + docs:check
bun run verify:all   # verify:fast + clippy + UI typecheck + UI build
```
