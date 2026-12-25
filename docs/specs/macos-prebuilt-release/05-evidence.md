# 05 — Evidence

- `bun run verify:all` passed on Fedora with 37 Rust tests, Clippy, docs validation, and the UI checks.
- `sh -n scripts/install.sh` and `git diff --check` passed.
- Local installer fixtures for Darwin arm64 and x86_64 selected the expected archive, checked its checksum, installed the executable and LaunchAgent plist, and reported a useful error for a missing archive. These fixtures do not exercise launchd.
- The release workflow checks each Mach-O architecture and runs the packaged CLI's version command on its native runner. The branch build will exercise those checks without publishing a release.
- The first branch run revealed that slashes in branch names put archives outside the upload glob. Preview filenames now use the commit hash. Tagged archives retain their version names.

No daemon, local HTTP protocol, or hook configuration changed.
