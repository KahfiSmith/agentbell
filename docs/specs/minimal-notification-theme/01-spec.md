# 01 — Specification for the Minimal notification theme

- **Status** Verified

## Problem and goal

Users need a compact, icon-based alternative to the animated mascot toast.

## Scope and acceptance criteria

- [x] Settings offers Minimal beside Bell Buddy and Mochi Cat and saves the selection using the existing theme setting.
- [x] Minimal shows an icon and a color for each of the four notification states, with the agent, label, title, and message in the existing toast.
- [x] Minimal uses its icon for every state. Saved custom media is still available in Settings and applies when a cartoon theme is selected.
- [x] Bell Buddy remains the default. Current window size, placement, timing, dismiss behavior, and sound settings continue to apply.

The settings contract gains the `minimal` theme value. Event payloads, HTTP endpoints, and CLI commands keep their current contract. The theme adds no network calls or external configuration writes.
