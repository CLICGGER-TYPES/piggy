#!/usr/bin/env bash
# 24h soak runner. Usage: ./run-24h-soak.sh [duration_s] [sample_s] [action_s] [out_dir]
# Defaults: 86400 600 30 ./run-<timestamp>
set -euo pipefail
DURATION=${1:-86400}
SAMPLE_EVERY=${2:-600}
ACTION_EVERY=${3:-30}
OUT=${4:-$(cd "$(dirname "$0")" && pwd)/run-$(date +%Y%m%d-%H%M%S)}

PIGGY_BIN=${PIGGY_BIN:-/home/piggy/m152/bin/piggy-panel}
PIGGY_SAVE_DIR=${PIGGY_SAVE_DIR:-$OUT/save}
DISPLAY=${DISPLAY:-:99}
export DISPLAY
export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/1000}
if [ -z "${DBUS_SESSION_BUS_ADDRESS:-}" ] && [ -S "$XDG_RUNTIME_DIR/bus" ]; then
    export DBUS_SESSION_BUS_ADDRESS="unix:path=$XDG_RUNTIME_DIR/bus"
fi

mkdir -p "$OUT" "$PIGGY_SAVE_DIR"
if [ ! -x "$PIGGY_BIN" ]; then
    echo "panel binary not executable: $PIGGY_BIN" >&2
    exit 2
fi

# Start the X11 display only when the requested one is absent. This is a
# convenience for the VM; an existing desktop display is left untouched.
if ! xdpyinfo -display "$DISPLAY" >/dev/null 2>&1; then
    Xvfb "$DISPLAY" -screen 0 1280x800x24 -dpi 96 -fakescreenfps 60 -nolisten tcp \
        >"$OUT/xvfb.log" 2>&1 &
    sleep 1
    openbox >"$OUT/openbox.log" 2>&1 &
    sleep 1
fi

cleanup_panel() {
    local p
    for p in $(pgrep -x piggy-panel 2>/dev/null || true); do
        kill -9 "$p" 2>/dev/null || true
    done
    find "$PIGGY_SAVE_DIR" -name 'piggy.panel.lock' -delete 2>/dev/null || true
    find "$PIGGY_SAVE_DIR" -name 'piggy.panel.guard' -delete 2>/dev/null || true
}
cleanup_panel
rm -f "$OUT/panel-frames.csv" "$OUT/rss.csv" "$OUT/actions.log" "$OUT/checkpoints.log" "$OUT/summary.txt"

# The panel writes the frame CSV when its own frame window ends. Give it a few
# seconds of grace after the harness duration so it can flush and exit.
FRAME_SECONDS=$((DURATION + 5))
PIGGY_SAVE_DIR="$PIGGY_SAVE_DIR" \
PIGGY_FRAME_LOG="$OUT/panel-frames.csv" \
PIGGY_FRAME_SECONDS="$FRAME_SECONDS" \
PIGGY_FRAME_WARMUP_SECS=2 \
"$PIGGY_BIN" >"$OUT/panel.log" 2>&1 &
PANEL_PID=$!
echo "PID=$PANEL_PID" >"$OUT/pid.txt"
echo "start=$(date -Is) duration=$DURATION sample=$SAMPLE_EVERY action=$ACTION_EVERY" >"$OUT/runner.txt"

for _ in $(seq 1 30); do
    if ! kill -0 "$PANEL_PID" 2>/dev/null; then
        echo "panel exited before window appeared" >&2
        exit 1
    fi
    if xwininfo -root -tree 2>/dev/null | grep '"piggy-panel"' >/dev/null; then
        break
    fi
    sleep 1
done
if ! xwininfo -root -tree 2>/dev/null | grep '"piggy-panel"' >/dev/null; then
    echo "panel window not found" >&2
    kill -9 "$PANEL_PID" 2>/dev/null || true
    exit 1
fi

python3 "$(dirname "$0")/soak-automation.py" \
    --pid "$PANEL_PID" --duration "$DURATION" --sample-every "$SAMPLE_EVERY" \
    --action-every "$ACTION_EVERY" --out "$OUT" || echo "automation exit=$?" >>"$OUT/runner.txt"

# Let the panel reach its own frame deadline and write panel-frames.csv.
for _ in $(seq 1 60); do
    kill -0 "$PANEL_PID" 2>/dev/null || break
    sleep 1
done
if kill -0 "$PANEL_PID" 2>/dev/null; then
    echo "panel still alive; killing" >>"$OUT/runner.txt"
    kill -9 "$PANEL_PID" 2>/dev/null || true
fi
wait "$PANEL_PID" 2>/dev/null || true
echo "done=$(date -Is)" >>"$OUT/runner.txt"

python3 "$(dirname "$0")/process-soak.py" --out "$OUT" --duration "$DURATION" || true
HARNESS_DIR=$(cd "$(dirname "$0")" && pwd)
python3 "$HARNESS_DIR/compare.py" --current "$OUT" \
    --two-hour "${PIGGY_TWO_HOUR:-$HARNESS_DIR/baseline/two-hour}" \
    --baseline "${PIGGY_BASELINE:-$HARNESS_DIR/baseline}" \
    --out "$OUT/comparison.md" || true
echo "artifacts: $OUT"
