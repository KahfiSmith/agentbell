# 03 — Plan

Add a native launcher source file, Info.plist, and ICNS. Package a launcher for the same target as the overlay whenever the macOS archive or source installer builds. Install the bundle with the resolved binary directory in a resource. Keep the regular CLI and overlay paths so existing updaters and LaunchAgents continue to work.

Verify shell syntax, bundle metadata, icon content, and packaging and install paths with fixtures that do not compile binaries.
