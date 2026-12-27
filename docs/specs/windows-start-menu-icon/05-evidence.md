# 05 — Evidence

- `bun run verify:all` passed on Fedora, including Rust tests, Clippy, docs validation, UI typecheck, and the production build.
- PowerShell 7.6 parsed both complete installer scripts. A temporary fake Windows Script Host verified the shortcut path, target executable, working directory, and icon source with paths containing spaces. Reinstall reused the same shortcut, and a simulated COM failure emitted a warning.
- Downloaded the official Windows v0.1.8 archive and inspected the overlay executable's PE resources with `objdump -x`. It is a GUI executable and contains an icon group.
- `git diff --check` passed.

The installers write the new shortcut under the current user's Programs folder and use the locally installed overlay as the target. No new network request, external hook change, or elevation is required. Windows COM and Start Search indexing were not exercised on a live Windows desktop.
