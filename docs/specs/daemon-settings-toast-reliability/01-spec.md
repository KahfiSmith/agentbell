# 01 — Specification: Daemon, Settings, and Toast Reliability

- **Status:** Verified
- **Owner:** Codex
- **Date:** 2026-12-20

## Problem & Goal
One slow event body blocks the HTTP request loop. Failed settings writes leave memory and disk inconsistent. Toast progress can remain paused after the Rust timer resumes.

## Scope
- **In scope:** Bound concurrent HTTP handling, validate and safely persist settings, align toast hover progress with the timer.
- **Out of scope:** New endpoints, UI settings options, and replacing the HTTP library.

## Acceptance Criteria
- [x] AC-1: A stalled event body does not block a healthy request.
- [x] AC-2: Invalid settings are rejected and failed persistence leaves the prior in-memory value intact.
- [x] AC-3: Hover pause and visual progress share the same maximum duration.

## Contract Impact
- **Local Protocol / HTTP API:** No endpoint changes; requests beyond the handler limit receive 503.
- **CLI Interface:** None.
- **Overlay UI / Tauri IPC:** Invalid settings return an error; progress resumes after the hover pause limit.

## Security Requirements
- **Network Surface:** Preserve strict `127.0.0.1` binding and Host/Origin checks.
- **Input Validation:** Retain the 8 KB event cap and reject unsupported settings values.
- **Privacy & Dotfiles:** No new capture or external config mutation.
