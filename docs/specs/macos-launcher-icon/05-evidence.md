# 05 — Evidence

- `bun run docs:check`, `git diff --check`, shell syntax checks, and `rustfmt --edition 2021 --check scripts/macos/launcher.rs` passed.
- Parsed the Finder Info.plist and decoded the 128 px ICNS. Its embedded PNG matches the existing app icon byte for byte.
- Linux fixtures exercised macOS archive staging for arm64 and x86_64, release installation with an overridden binary directory, source installation, and a legacy archive without a launcher. Compilation, lipo, and launchd were stubbed. Launcher targets, icon files, permissions, and the existing LaunchAgent path were checked.
- The Linux launchers retain their hicolor icon and desktop entries. The Windows shortcut was verified separately in the Windows Start Menu Icon specs.

[GitHub Actions preview](https://github.com/KahfiSmith/agentbell/actions/runs/52289709009/attempts/2) built all four targets. Both macOS archives were inspected for the native launcher, matching Mach-O architecture, and embedded ICNS. The Apple Silicon job succeeded on retry after the first attempt could not acquire a runner. The Linux PNG and Windows executable icon resource were verified in their respective archives. The launcher was also tested on Fedora against mock CLI and overlay programs, including the running-daemon and stopped-daemon paths.

Finder rendering and app launch were not exercised on a live Mac. No HTTP, hook, or LaunchAgent contract changed.
