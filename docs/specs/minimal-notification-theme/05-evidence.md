# 05 — Evidence

| Command or check | Result |
|---|---|
| `bun run verify:fast` | Passed Rust formatting, 24 workspace tests, and documentation link validation. |
| `bun run verify:all` | Passed the fast suite, Clippy with warnings denied, TypeScript checking, and a Vite production build. |
| Headless Chrome smoke test with mocked Tauri IPC | Passed Settings selection, rendering for all four statuses at 360 × 84, countdown rules, and custom media after returning to Mochi Cat. |

The settings persistence test saves `minimal` and reads it back from disk. The existing unsupported theme test still rejects unknown theme values, and the failed-write test confirms the active settings survive a disk write failure.

The theme only adds a local settings value and local rendering. The loopback binding and existing event validation and size cap still apply. The theme adds no logging or writes to external CLI configuration. The protocol and architecture references reflect the new option.

Native Tauri window rendering was not exercised in the browser smoke test.
