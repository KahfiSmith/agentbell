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

ICON_DIR="$HOME/.local/share/icons/hicolor/128x128/apps"
mkdir -p "$ICON_DIR"
cp apps/overlay/src-tauri/icons/icon.png "$ICON_DIR/agentbell.png"

APPS_DIR="$HOME/.local/share/applications"
mkdir -p "$APPS_DIR"
cat > "$APPS_DIR/agentbell.desktop" <<EOF
[Desktop Entry]
Type=Application
Version=1.0
Name=AgentBell
Comment=Animated desktop notification companion for terminal AI agents
Exec=env GDK_BACKEND=x11 WEBKIT_DISABLE_COMPOSITING_MODE=1 "$INSTALL_DIR/agentbell-overlay"
Icon=agentbell
Terminal=false
Categories=Development;Utility;
EOF

AUTOSTART_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/autostart"
mkdir -p "$AUTOSTART_DIR"
cat > "$AUTOSTART_DIR/agentbell.desktop" <<EOF
[Desktop Entry]
Type=Application
Version=1.0
Name=AgentBell
Comment=Animated desktop notification companion for terminal AI agents
Exec=env GDK_BACKEND=x11 WEBKIT_DISABLE_COMPOSITING_MODE=1 "$INSTALL_DIR/agentbell-overlay"
Icon=agentbell
Terminal=false
X-GNOME-Autostart-enabled=true
EOF

echo "[agentbell] Installed binaries to $INSTALL_DIR."
echo "[agentbell] Installed icon and launcher to $APPS_DIR/agentbell.desktop."
echo "[agentbell] Enabled login autostart at $AUTOSTART_DIR/agentbell.desktop."

# Start AgentBell immediately in the background if not already running
if ! pgrep -x agentbell-overlay >/dev/null 2>&1; then
  nohup env GDK_BACKEND=x11 WEBKIT_DISABLE_COMPOSITING_MODE=1 "$INSTALL_DIR/agentbell-overlay" >/dev/null 2>&1 &
  echo "[agentbell] Started AgentBell in the background (check your top bar / system tray)."
else
  echo "[agentbell] AgentBell is already running in the background."
fi

echo "[agentbell] Next: run 'agentbell setup' to connect your AI CLIs."
