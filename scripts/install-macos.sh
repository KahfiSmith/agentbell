#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

echo "[agentbell] Building frontend..."
bun run ui:build

echo "[agentbell] Building release binaries (agentbell + agentbell-overlay)..."
cargo build --release -p agentbell-cli
cargo build --release -p agentbell-overlay --features tauri/custom-protocol

INSTALL_DIR="$HOME/.local/bin"
mkdir -p "$INSTALL_DIR"
cp target/release/agentbell "$INSTALL_DIR/agentbell"
cp target/release/agentbell-overlay "$INSTALL_DIR/agentbell-overlay"
chmod +x "$INSTALL_DIR/agentbell" "$INSTALL_DIR/agentbell-overlay"

# Escape XML special characters for the LaunchAgent plist
EXE_ESCAPED="$(printf '%s' "$INSTALL_DIR/agentbell-overlay" | sed -e 's/&/\&amp;/g' -e 's/</\&lt;/g' -e 's/>/\&gt;/g')"

LAUNCH_AGENTS_DIR="$HOME/Library/LaunchAgents"
PLIST_PATH="$LAUNCH_AGENTS_DIR/dev.agentbell.overlay.plist"
mkdir -p "$LAUNCH_AGENTS_DIR"
cat > "$PLIST_PATH" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>dev.agentbell.overlay</string>
  <key>ProgramArguments</key>
  <array>
    <string>${EXE_ESCAPED}</string>
  </array>
  <key>RunAtLoad</key>
  <true/>
  <key>KeepAlive</key>
  <false/>
</dict>
</plist>
EOF

echo "[agentbell] Installed binaries to $INSTALL_DIR."
echo "[agentbell] Enabled login autostart at $PLIST_PATH."
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *)
    echo "[agentbell] Note: add $INSTALL_DIR to your PATH (e.g. export PATH=\"\$HOME/.local/bin:\$PATH\")."
    ;;
esac
echo "[agentbell] To start now: launchctl load -w \"$PLIST_PATH\""
echo "[agentbell] Next: once AgentBell is running in your menu bar, run 'agentbell setup' to connect your AI CLIs."
