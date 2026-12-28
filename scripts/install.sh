#!/usr/bin/env sh
set -eu

REPO="KahfiSmith/agentbell"
INSTALL_DIR="${AGENTBELL_INSTALL_DIR:-$HOME/.local/bin}"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Linux)
    case "$ARCH" in
      x86_64|amd64) TARGET="linux-x86_64" ;;
      *) echo "[agentbell] Unsupported Linux architecture: $ARCH" >&2; exit 1 ;;
    esac
    ;;
  Darwin)
    case "$ARCH" in
      arm64|aarch64) TARGET="macos-arm64" ;;
      x86_64) TARGET="macos-x86_64" ;;
      *) echo "[agentbell] Unsupported macOS architecture: $ARCH" >&2; exit 1 ;;
    esac
    ;;
  *)
    echo "[agentbell] Unsupported OS: $OS" >&2
    exit 1
    ;;
esac

if ! command -v curl >/dev/null 2>&1; then
  echo "[agentbell] curl is required to install AgentBell." >&2
  exit 1
fi

echo "[agentbell] Checking latest release for $TARGET..."
RELEASE_JSON="$(curl -fsSL -H "Accept: application/vnd.github+json" "https://api.github.com/repos/$REPO/releases/latest")" || {
  echo "[agentbell] Could not fetch latest release from GitHub." >&2
  echo "[agentbell] If no release is published yet, build from source with ./scripts/install-linux.sh or ./scripts/install-macos.sh." >&2
  exit 1
}

TAG="$(printf '%s' "$RELEASE_JSON" | tr -d '\n' | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p')"
if [ -z "$TAG" ]; then
  echo "[agentbell] Could not determine latest release tag." >&2
  exit 1
fi

ARCHIVE="agentbell-${TAG}-${TARGET}.tar.gz"
BASE_URL="https://github.com/$REPO/releases/download/$TAG"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "[agentbell] Downloading $ARCHIVE..."
if ! curl -fSL -o "$TMP_DIR/$ARCHIVE" "$BASE_URL/$ARCHIVE"; then
  echo "[agentbell] Could not download $ARCHIVE. If the release has no build for $TARGET, use the source installer." >&2
  exit 1
fi
curl -fsSL -o "$TMP_DIR/SHA256SUMS.txt" "$BASE_URL/SHA256SUMS.txt"

echo "[agentbell] Verifying SHA-256 checksum..."
EXPECTED="$(awk -v f="$ARCHIVE" '{ name=$2; sub(/^\*/, "", name); if (name == f) print tolower($1) }' "$TMP_DIR/SHA256SUMS.txt")"
if [ -z "$EXPECTED" ]; then
  echo "[agentbell] $ARCHIVE not found in SHA256SUMS.txt." >&2
  exit 1
fi

if command -v sha256sum >/dev/null 2>&1; then
  ACTUAL="$(sha256sum "$TMP_DIR/$ARCHIVE" | awk '{print tolower($1)}')"
elif command -v shasum >/dev/null 2>&1; then
  ACTUAL="$(shasum -a 256 "$TMP_DIR/$ARCHIVE" | awk '{print tolower($1)}')"
else
  echo "[agentbell] sha256sum or shasum is required to verify download." >&2
  exit 1
fi

if [ "$ACTUAL" != "$EXPECTED" ]; then
  echo "[agentbell] SHA-256 mismatch! Expected $EXPECTED, got $ACTUAL" >&2
  exit 1
fi

tar -xzf "$TMP_DIR/$ARCHIVE" -C "$TMP_DIR"
SRC_DIR="$TMP_DIR/agentbell-${TAG}-${TARGET}"
if [ ! -f "$SRC_DIR/agentbell" ] || [ ! -f "$SRC_DIR/agentbell-overlay" ]; then
  echo "[agentbell] Downloaded archive is missing expected binaries." >&2
  exit 1
fi

mkdir -p "$INSTALL_DIR"
INSTALL_DIR="$(cd "$INSTALL_DIR" && pwd -P)"
# Replace atomically so overwriting a running binary on Linux never fails with "Text file busy"
cp "$SRC_DIR/agentbell" "$INSTALL_DIR/agentbell.tmp"
chmod +x "$INSTALL_DIR/agentbell.tmp"
mv -f "$INSTALL_DIR/agentbell.tmp" "$INSTALL_DIR/agentbell"

cp "$SRC_DIR/agentbell-overlay" "$INSTALL_DIR/agentbell-overlay.tmp"
chmod +x "$INSTALL_DIR/agentbell-overlay.tmp"
mv -f "$INSTALL_DIR/agentbell-overlay.tmp" "$INSTALL_DIR/agentbell-overlay"

if [ "$OS" = "Linux" ]; then
  AUTOSTART_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/autostart"
  DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
  APPS_DIR="$DATA_DIR/applications"
  ICON_DIR="$DATA_DIR/icons/hicolor/128x128/apps"
  mkdir -p "$AUTOSTART_DIR" "$APPS_DIR" "$ICON_DIR"
  if [ -f "$SRC_DIR/agentbell.png" ]; then
    cp "$SRC_DIR/agentbell.png" "$ICON_DIR/agentbell.png"
  else
    echo "[agentbell] This release archive has no icon asset; the desktop may show a generic icon." >&2
  fi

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
elif [ "$OS" = "Darwin" ]; then
  if [ -d "$SRC_DIR/AgentBell.app" ]; then
    APP_BUNDLE="$HOME/Applications/AgentBell.app"
    mkdir -p "$HOME/Applications"
    ditto "$SRC_DIR/AgentBell.app" "$APP_BUNDLE"
    printf '%s' "$INSTALL_DIR" > "$APP_BUNDLE/Contents/Resources/bin-dir"
    echo "[agentbell] Added AgentBell to $HOME/Applications."
  fi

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
fi

echo "[agentbell] Installed $TAG to $INSTALL_DIR."
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *) echo "[agentbell] Add $INSTALL_DIR to your PATH (e.g. export PATH=\"\$HOME/.local/bin:\$PATH\")." ;;
esac
echo "[agentbell] Next: run 'agentbell setup' to connect your AI CLIs."
