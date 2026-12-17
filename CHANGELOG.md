# Changelog

All notable changes to `agentbell` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial Rust Cargo workspace (`crates/protocol`, `crates/cli`, `apps/overlay/src-tauri`).
- Localhost-only HTTP event protocol (`POST /v1/events`, `GET /v1/sessions`, `DELETE /v1/sessions/:id`, `GET /v1/health`).
- `agentbell` CLI with `emit`, `status`, `dismiss`, `wrap`, and `hook-snippet` subcommands.
- Tauri v2 animated floating bell overlay (React + TypeScript) with multi-session pill, Web Audio chime, and Linux XWayland launcher script.
- Spec-Driven Development documentation suite (`docs/`, ADRs, and `docs/specs/core-mvp/`).
