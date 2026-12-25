# 05 — Evidence

- `bun run verify:all` passed on Fedora with 41 Rust tests, Clippy, docs validation, UI typecheck and production build.
- `sh -n scripts/install.sh`, `bash -n scripts/install-macos.sh`, and `git diff --check` passed.
- Both macOS startup blocks passed five isolated cases with a stubbed launchctl. Cases covered first installation, restarting an existing job, missing GUI session, registration failure, and readiness timeout. The real macOS GUI session was not exercised.
- The built CLI ran against a loopback health fixture with temporary OpenCode and autostart paths. Doctor returned 0 when healthy and configured, and 1 for missing hooks and an offline daemon. It left the fixture config unchanged.
- Rust regressions cover session coalescing, input priority, queue capacity, dismissal, and an eight-second cumulative hover budget. Running and pinned toasts do not count down. Volume interaction was typechecked and built, but was not exercised in a live Tauri window.

HTTP routes and binding stay unchanged. Doctor only reports status and does not log config values or edit hook files.
