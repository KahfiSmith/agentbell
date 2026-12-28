#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BUNDLE="${1:?usage: package-macos-launcher.sh <output-directory> [rust-target]}/AgentBell.app"
BUILD_ARGS=(--edition=2021 -C opt-level=s)
if [ -n "${2:-}" ]; then
  BUILD_ARGS+=(--target "$2")
fi

mkdir -p "$BUNDLE/Contents/MacOS" "$BUNDLE/Contents/Resources"
cp "$SCRIPT_DIR/macos/Info.plist" "$BUNDLE/Contents/Info.plist"
cp "$SCRIPT_DIR/macos/AgentBell.icns" "$BUNDLE/Contents/Resources/AgentBell.icns"
rustc "${BUILD_ARGS[@]}" "$SCRIPT_DIR/macos/launcher.rs" -o "$BUNDLE/Contents/MacOS/agentbell-launcher"
