# 05 — Evidence

- `bun run docs:check`, `git diff --check`, shell syntax checks, and `rustfmt --edition 2021 --check scripts/macos/launcher.rs` passed.
- Parsed the Finder Info.plist and decoded the 128 px ICNS. Its embedded PNG matches the existing app icon byte for byte.
- Linux fixtures exercised macOS archive staging for arm64 and x86_64, release installation with an overridden binary directory, source installation, and a legacy archive without a launcher. Compilation, lipo, and launchd were stubbed. Launcher targets, icon files, permissions, and the existing LaunchAgent path were checked.
- The Linux launchers retain their hicolor icon and desktop entries. The Windows shortcut was verified separately in the Windows Start Menu Icon specs.

Native compilation, Finder rendering and launch behavior, and the full build gate are deferred at the user's request. No HTTP, hook, or LaunchAgent contract changed.
