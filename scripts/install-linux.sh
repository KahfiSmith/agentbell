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

AUTOSTART_DIR="$HOME/.config/autostart"
mkdir -p "$AUTOSTART_DIR"
cat > "$AUTOSTART_DIR/agentbell.desktop" <<EOF
[Desktop Entry]
Type=Application
Version=1.0
Name=AgentBell
Comment=Animated desktop notification companion for terminal AI agents
Exec=env GDK_BACKEND=x11 WEBKIT_DISABLE_COMPOSITING_MODE=1 "$INSTALL_DIR/agentbell-overlay"
Terminal=false
X-GNOME-Autostart-enabled=true
EOF

echo "[agentbell] Installed to $INSTALL_DIR and enabled autostart ($AUTOSTART_DIR/agentbell.desktop)."
echo "[agentbell] Run 'agentbell setup' to connect your AI CLIs."
