# 01 — Notification Reliability

AgentBell must report startup failures on macOS, diagnose existing installations without changing them, and preserve bursts of notifications while maintaining accurate toast progress. The volume control should persist a completed adjustment rather than saving on every slider event.

Acceptance requires actionable installer failures, read-only diagnostics, a bounded queue with session coalescing and input priority, and a single Rust clock for expiration and UI progress. Local HTTP routes and hook formats stay compatible. Diagnostics print no config content.
