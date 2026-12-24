# 01 — Specification for the Minimal notification theme

- **Status** Verified

## Problem and goal

Users need a compact, icon-based alternative to the animated mascot toast.

## Scope and acceptance criteria

- [x] Settings offers Minimal beside Bell Buddy and Mochi Cat and saves the selection using the existing theme setting.
- [x] Minimal shows an icon and a color for each of the four notification states, with the agent, label, title, and message in the existing toast.
- [x] Minimal uses the same icons in the toast and the four Settings previews. Select a cartoon theme in Settings to preview and manage saved custom media.
- [x] Bell Buddy remains the default. Current window size, placement, timing, dismiss behavior, and sound settings continue to apply.

The settings contract gains the `minimal` theme value. Event payloads, HTTP endpoints, and CLI commands keep their current contract. The theme adds no network calls or external configuration writes.
