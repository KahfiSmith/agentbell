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
INSTALL_DIR="$(cd "$INSTALL_DIR" && pwd -P)"
STAGING_DIR="$(mktemp -d "$INSTALL_DIR/.agentbell.XXXXXX")"
trap 'rm -rf -- "$STAGING_DIR"' EXIT
for binary in agentbell agentbell-overlay; do
  install -m 755 "target/release/$binary" "$STAGING_DIR/$binary"
done
for binary in agentbell agentbell-overlay; do
  mv -f -- "$STAGING_DIR/$binary" "$INSTALL_DIR/$binary"
done

DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
ICON_DIR="$DATA_DIR/icons/hicolor/128x128/apps"
mkdir -p "$ICON_DIR"
cp apps/overlay/src-tauri/icons/icon.png "$ICON_DIR/agentbell.png"

APPS_DIR="$DATA_DIR/applications"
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

# Match the installed executable, including a process still using the previous binary.
overlay="$INSTALL_DIR/agentbell-overlay"
for exe in /proc/[0-9]*/exe; do
  running="$(readlink "$exe" 2>/dev/null)" || continue
  case "$running" in
    "$overlay"|"$overlay (deleted)")
      pid=${exe#/proc/}
      kill "${pid%/exe}" 2>/dev/null || true
      for attempt in 1 2 3 4 5 6 7 8 9 10; do
        [ "$(readlink "$exe" 2>/dev/null || true)" = "$running" ] || break
        sleep 0.2
      done
      if [ "$(readlink "$exe" 2>/dev/null || true)" = "$running" ]; then
        echo "[agentbell] Files installed, but the previous overlay did not stop." >&2
        exit 1
      fi
      ;;
  esac
done

nohup env GDK_BACKEND=x11 WEBKIT_DISABLE_COMPOSITING_MODE=1 "$overlay" </dev/null >/dev/null 2>&1 &
overlay_pid=$!
for attempt in 1 2 3 4 5 6 7 8 9 10; do
  if [ "$(readlink "/proc/$overlay_pid/exe" 2>/dev/null || true)" = "$overlay" ] &&
     "$INSTALL_DIR/agentbell" status >/dev/null 2>&1 &&
     [ "$(readlink "/proc/$overlay_pid/exe" 2>/dev/null || true)" = "$overlay" ]; then
    echo "[agentbell] Started AgentBell in the background (check your top bar / system tray)."
    break
  fi
  if [ "$attempt" = 10 ] || ! kill -0 "$overlay_pid" 2>/dev/null; then
    echo "[agentbell] Files installed, but the new overlay did not become ready (check the desktop session and port)." >&2
    exit 1
  fi
  sleep 0.2
done

echo "[agentbell] Next: run 'agentbell setup' to connect your AI CLIs."
