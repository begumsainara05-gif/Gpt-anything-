#!/usr/bin/env bash
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"
export DISPLAY=:1
export LIBGL_ALWAYS_SOFTWARE=1
export WGPU_BACKEND=gl

if ! command -v Xvfb >/dev/null || ! command -v x11vnc >/dev/null || ! command -v websockify >/dev/null; then
  echo "Missing cloud desktop packages. Rebuild the Codespace container from .devcontainer/."
  exit 1
fi

Xvfb :1 -screen 0 1440x900x24 -ac +extension GLX +render -noreset \
  >/tmp/gpt-anything-xvfb.log 2>&1 &
XVFB_PID=$!
openbox-session >/tmp/gpt-anything-openbox.log 2>&1 &
OPENBOX_PID=$!
x11vnc -display :1 -forever -shared -nopw -localhost -rfbport 5900 \
  >/tmp/gpt-anything-x11vnc.log 2>&1 &
VNC_PID=$!
websockify --web=/usr/share/novnc --heartbeat=30 6080 127.0.0.1:5900 \
  >/tmp/gpt-anything-novnc.log 2>&1 &
WEBSOCKIFY_PID=$!

cleanup() {
  kill "$WEBSOCKIFY_PID" "$VNC_PID" "$OPENBOX_PID" "$XVFB_PID" 2>/dev/null || true
}
trap cleanup EXIT INT TERM

sleep 2
if ! kill -0 "$XVFB_PID" 2>/dev/null || ! kill -0 "$WEBSOCKIFY_PID" 2>/dev/null; then
  echo "The remote desktop failed to start. Logs: /tmp/gpt-anything-*.log"
  exit 1
fi

echo "GPT Anything desktop is starting."
echo "In Codespaces, open the forwarded port 6080 in your browser."
echo "The first Rust build may take several minutes."
cargo run -p craft-anything -- "$@"
