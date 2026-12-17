#!/usr/bin/env bash
set -euo pipefail

# On GNOME Wayland, transparent frameless always-on-top windows require
# XWayland (GDK_BACKEND=x11) so positioning and window-above hints work.
if [[ "${XDG_SESSION_TYPE:-}" == "wayland" ]]; then
  export GDK_BACKEND="${GDK_BACKEND:-x11}"
fi

# Work around occasional WebKitGTK DMABUF transparency glitches on Linux GPUs.
export WEBKIT_DISABLE_DMABUF_RENDERER="${WEBKIT_DISABLE_DMABUF_RENDERER:-1}"

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

if [[ ! -d "apps/overlay/dist" ]]; then
  echo "[agentbell] Building overlay frontend..."
  bun run ui:build
fi

exec cargo run --manifest-path Cargo.toml -p agentbell-overlay "$@"
