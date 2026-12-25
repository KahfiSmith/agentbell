# 05 — Evidence

- `bun run verify:all` passed on Fedora with 37 Rust tests, Clippy, docs validation, and the UI checks.
- `sh -n scripts/install.sh` and `git diff --check` passed.
- Local installer fixtures for Darwin arm64 and x86_64 selected the expected archive, checked its checksum, installed the executable and LaunchAgent plist, and reported a useful error for a missing archive. These fixtures do not exercise launchd.
- GitHub Actions run 51711564831 did not acquire an Apple Silicon runner. Release builds now use Intel macOS runners for both architectures. The release workflow checks both Mach-O architectures and runs the Intel CLI's version command. Running the Apple Silicon binaries requires an ARM64 Mac.
- [Preview run 51714033029](https://github.com/KahfiSmith/agentbell/actions/runs/51714033029) passed all four build jobs. Both macOS archives were downloaded and inspected. Each contained executable CLI and overlay binaries with the expected Mach-O architecture. No GUI session was exercised.
- The first branch run revealed that slashes in branch names put archives outside the upload glob. Preview filenames now use the commit hash. Tagged archives retain their version names.

No daemon, local HTTP protocol, or hook configuration changed.
