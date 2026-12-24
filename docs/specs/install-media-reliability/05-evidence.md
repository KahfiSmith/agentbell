# 05 — Evidence

- `bun run verify:all` passed. The gate ran formatting, 37 Rust tests, docs validation, Clippy, UI typecheck and UI build.
- `sh -n scripts/install.sh`, `bash -n scripts/install-linux.sh`, and `git diff --check` passed.
- Isolated Linux source and release installer runs replaced the running executable in an install path with spaces, reported successful startup, and left a separate install running. The release run used a local archive fixture.
- An isolated `agentbell update --yes` run used a local archive fixture and observed the announced version at the new process's loopback health endpoint.
- `failed_replacement_preserves_old_image` covers preservation on failed publication, replacement with another extension, and replacement with the same extension. Existing settings persistence tests passed.

The changes do not add an HTTP endpoint, widen HTTP binding, or alter external CLI hook files. Process termination matches the executable at the selected install path. The native Tauri startup path was not exercised on a live desktop. macOS and Windows packaging was not tested or changed.
