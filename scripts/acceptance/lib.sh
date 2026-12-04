#!/usr/bin/env bash
# Shared helpers for the 222 manual-acceptance automation.
set -euo pipefail

ROOT=${PIGGY_ROOT:-}
PKG=${PIGGY_PKG:-${ROOT:+$ROOT/pkg-m149}}
TEMPLATE=${PIGGY_TEMPLATE:-${ROOT:+$ROOT/save-live-m197}}
HELPERS=${PIGGY_HELPERS:-}
SCRIPT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
OUT=${PIGGY_OUT:-${ROOT:+$ROOT/manual-accept-out}}
OUT=${OUT:-$SCRIPT_DIR/../../target/manual-accept}
WORK=${PIGGY_WORK_SAVE:-${ROOT:+$ROOT/save-manual-accept}}
WORK=${WORK:-$OUT/save}
PANEL_LOG=${PIGGY_PANEL_LOG:-$OUT/panel.log}

export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/1000}
export DISPLAY=${DISPLAY:-}
export XAUTHORITY=${XAUTHORITY:-$(ls /run/user/1000/.mutter-Xwaylandauth.* 2>/dev/null | head -1)}
export DBUS_SESSION_BUS_ADDRESS=${DBUS_SESSION_BUS_ADDRESS:-unix:path=/run/user/1000/bus}
export XDG_CURRENT_DESKTOP=${XDG_CURRENT_DESKTOP:-GNOME}
export PIGGY_SAVE_DIR="$WORK"
unset WAYLAND_DISPLAY

mkdir -p "$OUT"

x11_ready() {
    [ -n "${DISPLAY:-}" ] || return 1
    [ -n "${PKG:-}" ] && [ -x "$PKG/bin/run-panel.sh" ] || return 1
    [ -n "${TEMPLATE:-}" ] && [ -d "$TEMPLATE" ] || return 1
    [ -n "${HELPERS:-}" ] && [ -x "$HELPERS/vm-click-local.py" ] || return 1
    command -v wmctrl >/dev/null 2>&1 || return 1
    command -v gdbus >/dev/null 2>&1 || return 1
    command -v xwininfo >/dev/null 2>&1 || return 1
    return 0
}

skip_reason() {
    [ -n "${DISPLAY:-}" ] || { echo "DISPLAY is not set"; return; }
    [ -n "${PKG:-}" ] && [ -x "$PKG/bin/run-panel.sh" ] || { echo "PIGGY_PKG has no bin/run-panel.sh"; return; }
    [ -n "${TEMPLATE:-}" ] && [ -d "$TEMPLATE" ] || { echo "PIGGY_TEMPLATE is not a save directory"; return; }
    [ -n "${HELPERS:-}" ] && [ -x "$HELPERS/vm-click-local.py" ] || { echo "PIGGY_HELPERS has no vm-click-local.py"; return; }
    command -v wmctrl >/dev/null 2>&1 || { echo "wmctrl not found"; return; }
    command -v gdbus >/dev/null 2>&1 || { echo "gdbus not found"; return; }
    command -v xwininfo >/dev/null 2>&1 || { echo "xwininfo not found"; return; }
    echo "unknown"
}

fail() {
    echo "FAIL: $*" >&2
    exit 1
}

pass() {
    echo "PASS: $*"
}

panel_pid() {
    pgrep -x piggy-panel || pgrep -x piggy-panel-0.1 || true
}

kill_panel() {
    local p
    for p in $(panel_pid); do
        kill -9 "$p" 2>/dev/null || true
    done
    sleep 0.5
    find "$WORK" -name 'piggy.panel.lock' -delete 2>/dev/null || true
    find "$WORK" -name 'piggy.panel.guard' -delete 2>/dev/null || true
}

panel_id() {
    xwininfo -root -tree 2>/dev/null | awk '/"piggy-panel"/{print $1; exit}'
}

move_panel() {
    local id
    id=$(panel_id)
    [ -n "$id" ] || fail "panel window not found"
    wmctrl -i -r "$id" -e 0,"${1:-300}","${2:-100}",-1,-1 2>/dev/null || true
    sleep 0.4
}

click_local() {
    python3 "$HELPERS/vm-click-local.py" "$1" "$2" >/dev/null
}

type_time() {
    python3 "$HELPERS/vm-type-time.py" "$1" >/dev/null
}

backspace() {
    python3 "$HELPERS/vm-key.py" BackSpace "$1" >/dev/null
}

scroll() {
    python3 "$HELPERS/vm-wheel-at.py" 146 300 "$1" >/dev/null
}

json_get() {
    python3 - "$WORK/piggy.save.json" "$1" <<'PY'
import json, sys
p, key = sys.argv[1], sys.argv[2]
d = json.load(open(p))
cur = d
for part in key.split('.'):
    if isinstance(cur, dict):
        cur = cur.get(part)
    else:
        cur = None
        break
print('' if cur is None else cur)
PY
}

assert_json() {
    local key=$1 want=$2 got
    got=$(json_get "$key")
    [ "$got" = "$want" ] || fail "$key expected '$want', got '$got'"
    pass "$key=$want"
}

reset_save() {
    kill_panel
    rm -rf "$WORK"
    cp -r "$TEMPLATE" "$WORK"
    python3 - "$WORK/piggy.save.json" <<'PY'
import json, sys
p = sys.argv[1]
d = json.load(open(p))
d.setdefault('owner', {})['coins'] = 1263
pig = d.setdefault('pig', {})
pig.update({
    'name': '团子',
    'happiness': 70,
    'satiety': 80,
    'cleanliness': 80,
    'notifyEnabled': True,
    'notifyQuiet': '22:00-08:00',
    'notifyIntervalSecs': 300,
    'soundOn': False,
    'autoFish': False,
    'windowX': 300,
    'windowY': 100,
})
for key in list(pig):
    if key.startswith('pomodoro') or key.startswith('notify') or key.startswith('avatar'):
        pig.pop(key)
json.dump(d, open(p, 'w'), ensure_ascii=False, indent=2)
PY
    rm -rf "$WORK/updates" "$WORK/piggy.panel.lock" "$WORK/piggy.panel.guard" "$WORK/piggy.notify.log" "$WORK/piggy.notify-state.json"
}

start_panel() {
    local extra=${1:-}
    kill_panel
    ( cd "$PKG/bin" && env $extra ./run-panel.sh >"$PANEL_LOG" 2>&1 & )
    for _ in $(seq 1 30); do
        [ -n "$(panel_id)" ] && break
        sleep 0.2
    done
    [ -n "$(panel_id)" ] || { cat "$PANEL_LOG" >&2; fail "panel did not start"; }
    move_panel 300 100
}

open_settings() {
    click_local 157 387
    sleep 0.7
    click_local 142 248
    sleep 0.8
    python3 "$HELPERS/vm-scroll.py" 9 >/dev/null
    sleep 0.6
}
