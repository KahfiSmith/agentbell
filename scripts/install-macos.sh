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
STAGING_DIR="$(mktemp -d "$INSTALL_DIR/.agentbell.XXXXXX")"
trap 'rm -rf -- "$STAGING_DIR"' EXIT
for binary in agentbell agentbell-overlay; do
  install -m 755 "target/release/$binary" "$STAGING_DIR/$binary"
done
./scripts/package-macos-launcher.sh "$STAGING_DIR"
for binary in agentbell agentbell-overlay; do
  mv -f -- "$STAGING_DIR/$binary" "$INSTALL_DIR/$binary"
done

APP_BUNDLE="$HOME/Applications/AgentBell.app"
mkdir -p "$HOME/Applications"
ditto "$STAGING_DIR/AgentBell.app" "$APP_BUNDLE"
printf '%s' "$INSTALL_DIR" > "$APP_BUNDLE/Contents/Resources/bin-dir"
echo "[agentbell] Added AgentBell to $HOME/Applications."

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

# Register in the signed-in user's desktop session and restart an existing install.
domain="gui/$(id -u)"
service="$domain/dev.agentbell.overlay"
if ! launchctl print "$domain" >/dev/null 2>&1; then
  echo "[agentbell] Files installed, but no macOS desktop session is available. Run the installer from Terminal while signed in." >&2
  exit 1
fi
if launchctl print "$service" >/dev/null 2>&1; then
  if ! launchctl bootout "$service"; then
    echo "[agentbell] Files installed, but the previous LaunchAgent could not be stopped." >&2
    exit 1
  fi
fi
if ! launchctl enable "$service" || ! launchctl bootstrap "$domain" "$PLIST_PATH"; then
  echo "[agentbell] Files installed, but LaunchAgent registration failed. Check: launchctl print $service" >&2
  exit 1
fi
# A terminal override is not inherited by a LaunchAgent. Match launchd's port.
launch_port="$(launchctl getenv AGENTBELL_PORT || true)"
for attempt in 1 2 3 4 5 6 7 8 9 10; do
  if AGENTBELL_PORT="$launch_port" "$INSTALL_DIR/agentbell" status >/dev/null 2>&1; then
    echo "[agentbell] AgentBell is responding. Check the macOS menu bar."
    break
  fi
  if [ "$attempt" = 10 ]; then
    echo "[agentbell] LaunchAgent registered, but AgentBell did not respond. Check: launchctl print $service" >&2
    exit 1
  fi
  sleep 0.5
done

echo "[agentbell] Installed binaries to $INSTALL_DIR."
echo "[agentbell] Enabled login autostart at $PLIST_PATH."
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *)
    echo "[agentbell] Note: add $INSTALL_DIR to your PATH (e.g. export PATH=\"\$HOME/.local/bin:\$PATH\")."
    ;;
esac
echo "[agentbell] Next: once AgentBell is running in your menu bar, run 'agentbell setup' to connect your AI CLIs."
