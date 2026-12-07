#!/usr/bin/env bash
# M3.3b UI evidence: real room-serve + GPUI online page screenshots.
#
# Requires an X11 display with a compositor (DISPLAY, default :0).
# Uses a workspace-local xdotool when the host one is missing.
#
# Usage: scripts/m3.3b-evidence.sh [OUT_DIR]
# Default OUT_DIR: work/20261202-piggy-gpui/output/m3.3b-ui

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${1:-$REPO_ROOT/../output/m3.3b-ui}"
DISPLAY="${DISPLAY:-:0}"
PORT=47824
HEALTH_PORT=47825
ADDR="127.0.0.1:$PORT"
HEALTH_ADDR="127.0.0.1:$HEALTH_PORT"

command -v jq >/dev/null || { echo "jq required" >&2; exit 2; }
command -v curl >/dev/null || { echo "curl required" >&2; exit 2; }
command -v import >/dev/null || { echo "ImageMagick import required" >&2; exit 2; }
command -v magick >/dev/null || { echo "ImageMagick magick required" >&2; exit 2; }
if ! command -v xdotool >/dev/null; then
  XDO="/zyx/agents/opencode/work/20261204-ui-restyle-real-input/.tmp/pkg/root/usr/bin/xdotool"
  XDO_LIB="/zyx/agents/opencode/work/20261204-ui-restyle-real-input/.tmp/pkg/root/usr/lib"
  [[ -x "$XDO" ]] || { echo "xdotool required" >&2; exit 2; }
  export LD_LIBRARY_PATH="$XDO_LIB${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
else
  XDO="xdotool"
fi
export DISPLAY

mkdir -p "$OUT_DIR"
OUT_DIR="$(cd "$OUT_DIR" && pwd)"
if [[ -e "$OUT_DIR/run" ]]; then
  mv "$OUT_DIR/run" "$OUT_DIR/run-$(date '+%Y%m%d-%H%M%S')"
fi
RUN="$OUT_DIR/run"
SHOTS="$OUT_DIR"
mkdir -p "$RUN" "$RUN/roomdata" "$RUN/saveA" "$RUN/saveB" "$RUN/saveC" "$RUN/saveD" "$RUN/saveE"
rm -f "$OUT_DIR/checks.txt"
: >"$OUT_DIR/checks.txt"

export PIGGY_ROOM_DATA="$RUN/roomdata"
export PIGGY_ROOM_BIN="$REPO_ROOT/target/debug/piggy-room"
export PIGGY_ROOM_ADDR="$ADDR"
export PIGGY_ROOM_HEALTH="$HEALTH_ADDR"
SERVE="$REPO_ROOT/scripts/room-serve.sh"
UI="$REPO_ROOT/target/debug/piggy-gpui"
LIFECYCLE="$RUN/lifecycle.log"

PANEL_PIDS=()
LAST_WIN=""
fail=0

note() { printf '%s %s\n' "$(date '+%Y-%m-%dT%H:%M:%S%z')" "$*" | tee -a "$LIFECYCLE" >>"$RUN/actions.log"; }
pass() { echo "PASS $1" | tee -a "$OUT_DIR/checks.txt"; }
failed() { echo "FAIL $1" | tee -a "$OUT_DIR/checks.txt"; fail=1; }
check_true() {
  local name="$1" value="$2"
  if [[ "$value" == "0" ]]; then pass "$name"; else failed "$name"; fi
}
check_grep() {
  local name="$1" file="$2" pattern="$3"
  if grep -Eq "$pattern" "$file" 2>/dev/null; then pass "$name"; else failed "$name"; fi
}
check_jq() {
  local name="$1" file="$2"
  shift 2
  if jq -e "$@" "$file" >/dev/null 2>&1; then pass "$name"; else failed "$name"; fi
}
check_png() {
  local name="$1" file="$2" want="$3" min="${4:-3000}"
  if [[ ! -f "$file" ]]; then failed "$name"; return; fi
  local dim bytes
  dim="$(identify -format '%wx%h' "$file" 2>/dev/null || echo '?')"
  bytes="$(stat -c '%s' "$file" 2>/dev/null || echo 0)"
  check_true "$name (${dim}, ${bytes}B)" "$([[ "$dim" == "$want" && "$bytes" -ge "$min" ]]; echo $?)"
}

cleanup() {
  local pid
  for pid in "${PANEL_PIDS[@]:-}"; do
    [[ -n "$pid" ]] && kill "$pid" 2>/dev/null || true
  done
  "$SERVE" stop >/dev/null 2>&1 || true
}
trap cleanup EXIT

wait_pid_gone() {
  local pid=$1 i
  for ((i = 0; i < 50; i++)); do
    kill -0 "$pid" 2>/dev/null || return 0
    sleep 0.1
  done
  return 1
}

win_count() {
  python3 - <<'PY'
import os
from Xlib import display
d = display.Display(os.environ.get("DISPLAY", ":0"))
print(sum(1 for w in d.screen().root.query_tree().children
          if w.get_wm_class() and w.get_wm_class()[0] == "piggy-panel"))
PY
}

newest_window() {
  python3 - <<'PY'
import os
from Xlib import display
d = display.Display(os.environ.get("DISPLAY", ":0"))
ids = [w.id for w in d.screen().root.query_tree().children
       if w.get_wm_class() and w.get_wm_class()[0] == "piggy-panel"]
print(hex(max(ids)) if ids else "")
PY
}

start_panel() {
  local tag=$1 x=$2 y=$3 name=$4 save=$5 extra_env=${6:-}
  local before count i
  before="$(win_count)"
  rm -f "$save"/piggy.panel.lock "$save"/piggy.panel.guard
  env -u WAYLAND_DISPLAY \
    DISPLAY="$DISPLAY" \
    GPUI_X11_SCALE_FACTOR=1 \
    PIGGY_SAVE_DIR="$save" \
    PIGGY_X="$x" PIGGY_Y="$y" \
    PIGGY_START_ROUTE=online \
    PIGGY_ONLINE_NAME="$name" \
    PIGGY_ONLINE_ADDR="$ADDR" \
    PIGGY_ONLINE_LOG="$RUN/online-$tag.log" \
    $extra_env \
    "$UI" >"$RUN/panel-$tag.log" 2>&1 &
  local pid=$!
  PANEL_PIDS+=("$pid")
  echo "$pid" >"$RUN/panel-$tag.pid"
  for ((i = 0; i < 120; i++)); do
    count="$(win_count)"
    if (( count > before )); then
      LAST_WIN="$(newest_window)"
      break
    fi
    sleep 0.1
  done
  if [[ -z "$LAST_WIN" ]]; then
    echo "panel $tag did not open a window" >&2
    return 1
  fi
  "$XDO" windowmove "$LAST_WIN" "$x" "$y" >/dev/null 2>&1 || true
  echo "$LAST_WIN" >"$RUN/win-$tag.txt"
  note "panel $tag window=$LAST_WIN pid=$pid"
}

click_panel() {
  local id=$1 x=$2 y=$3
  "$XDO" mousemove --window "$id" "$x" "$y" click 1 >/dev/null 2>&1
}

shot_panel() {
  local id=$1 out=$2
  local raw="$RUN/.shot-$$.png"
  "$XDO" windowraise "$id" >/dev/null 2>&1 || true
  sleep 0.25
  import -window "$id" "$raw"
  magick "$raw" -crop 292x620+0+0 +repage "$out"
  rm -f "$raw"
  note "shot $(basename "$out")"
}

wait_log() {
  local file=$1 pattern=$2 tries=${3:-100} i
  for ((i = 0; i < tries; i++)); do
    grep -Eq "$pattern" "$file" 2>/dev/null && return 0
    sleep 0.1
  done
  return 1
}

wait_count_greater() {
  local file=$1 pattern=$2 base=$3 tries=${4:-100} i count
  for ((i = 0; i < tries; i++)); do
    count="$(grep -c "$pattern" "$file" 2>/dev/null || true)"
    if [[ -n "$count" ]] && (( count > base )); then
      return 0
    fi
    sleep 0.1
  done
  return 1
}

kill_panel() {
  local pid=$1
  kill "$pid" 2>/dev/null || true
  wait_pid_gone "$pid" || true
}

note "build"
(cd "$REPO_ROOT" && cargo build -p piggy-gpui -p piggy-room --bins --offline) >"$RUN/build.log" 2>&1 || {
  echo "build failed; see $RUN/build.log" >&2
  exit 1
}

# Make sure a previous local run is not holding the fixed ports.
"$SERVE" stop >/dev/null 2>&1 || true
if curl -fsS --max-time 1 "http://$HEALTH_ADDR/health" >/dev/null 2>&1; then
  echo "port $HEALTH_PORT already has a healthy service; stop it first" >&2
  exit 1
fi

note "disconnected screenshot"
start_panel E 120 60 "戊" "$RUN/saveE" ""
sleep 1.2
shot_panel "$LAST_WIN" "$SHOTS/01-disconnected.png"
kill_panel "$(cat "$RUN/panel-E.pid")"

note "connecting screenshot (unroutable address)"
start_panel D 120 60 "丁" "$RUN/saveD" "PIGGY_ONLINE_ADDR=10.255.255.1:47824"
sleep 1.0
click_panel "$LAST_WIN" 80 384
sleep 0.6
shot_panel "$LAST_WIN" "$SHOTS/02-connecting.png"
check_grep "connecting log" "$RUN/online-D.log" 'ui connect mode=Local addr=10.255.255.1:47824'
kill_panel "$(cat "$RUN/panel-D.pid")"

note "start real room service"
"$SERVE" start >"$RUN/server-start.txt" 2>&1
check_grep "server health" "$RUN/server-start.txt" '"ok":true'

note "client A creates"
start_panel A 120 60 "甲" "$RUN/saveA" "PIGGY_ONLINE_RECONNECT_BASE_MS=3000"
sleep 1.0
click_panel "$LAST_WIN" 80 384
if ! wait_log "$RUN/online-A.log" '"state":"joined"'; then
  echo "A did not join" >&2
fi
CODE="$("$REPO_ROOT/target/debug/roomctl" --socket "$PIGGY_ROOM_DATA/run/admin.sock" admin dump 2>/dev/null | jq -r '.state.rooms[0].code // empty' || true)"
[[ -n "$CODE" ]] || { echo "cannot read room code" >&2; exit 1; }
note "room code $CODE"

note "client B joins"
start_panel B 520 60 "乙" "$RUN/saveB" "PIGGY_ONLINE_CODE=$CODE PIGGY_ONLINE_RECONNECT_BASE_MS=3000"
sleep 1.0
click_panel "$LAST_WIN" 210 384
wait_log "$RUN/online-B.log" '"state":"joined"' || true
wait_log "$RUN/online-A.log" '"type":"player_joined"' || true
sleep 0.5

"$REPO_ROOT/target/debug/roomctl" --socket "$PIGGY_ROOM_DATA/run/admin.sock" --pretty admin dump >"$RUN/joined-dump.json" 2>/dev/null || true
check_jq "joined room has two connected players" "$RUN/joined-dump.json" \
  '.state.rooms[0].players | length == 2 and all(.[]; .connected == true)'
check_grep "A saw player joined" "$RUN/online-A.log" '"type":"player_joined"'
check_grep "server saw create and join" "$RUN/roomdata/logs/server.log" 'event=create'
check_grep "server saw join" "$RUN/roomdata/logs/server.log" 'event=join'

WIN_A="$(cat "$RUN/win-A.txt")"
WIN_B="$(cat "$RUN/win-B.txt")"
shot_panel "$WIN_A" "$RUN/joined-A.png"
shot_panel "$WIN_B" "$RUN/joined-B.png"
cp "$RUN/joined-A.png" "$SHOTS/03-joined-2-players.png"
magick -size 1280x800 xc:'#f4efe2' \
  \( "$RUN/joined-A.png" -background none \) -geometry +120+80 -composite \
  \( "$RUN/joined-B.png" -background none \) -geometry +540+80 -composite \
  "$SHOTS/06-two-clients.png"
check_png "two-client composite" "$SHOTS/06-two-clients.png" "1280x800"

note "stop B panel before server restart"
kill_panel "$(cat "$RUN/panel-B.pid")"

note "stop server: client A goes reconnecting"
"$SERVE" stop >"$RUN/server-stop.txt" 2>&1
wait_log "$RUN/online-A.log" '"state":"reconnecting"' || true
sleep 0.7
shot_panel "$WIN_A" "$SHOTS/04-reconnecting.png"
check_grep "A went reconnecting" "$RUN/online-A.log" '"state":"reconnecting"'

note "restart server and reconnect"
"$SERVE" start >"$RUN/server-restart.txt" 2>&1
JOINED_BEFORE="$(grep -c '"state":"joined"' "$RUN/online-A.log" 2>/dev/null || true)"
if wait_count_greater "$RUN/online-A.log" '"state":"joined"' "${JOINED_BEFORE:-0}" 200; then
  pass "A reconnected"
else
  failed "A reconnected"
fi
sleep 1.5
shot_panel "$WIN_A" "$SHOTS/07-reconnected.png"

note "A returns: disconnect path"
click_panel "$WIN_A" 25 27
wait_log "$RUN/online-A.log" 'ui disconnect' || true
check_grep "back/disconnect reached RoomClient" "$RUN/online-A.log" 'ui disconnect'
kill_panel "$(cat "$RUN/panel-A.pid")"

note "fatal screenshot (unknown room)"
start_panel C 120 60 "丙" "$RUN/saveC" "PIGGY_ONLINE_CODE=ZZZZZZ"
sleep 1.0
click_panel "$LAST_WIN" 210 384
wait_log "$RUN/online-C.log" '"state":"fatal"' || true
sleep 0.3
shot_panel "$LAST_WIN" "$SHOTS/05-fatal-room-not-found.png"
check_grep "fatal log" "$RUN/online-C.log" 'room_not_found'
kill_panel "$(cat "$RUN/panel-C.pid")"
"$SERVE" stop >/dev/null 2>&1 || true

cp -p "$RUN/roomdata/logs/server.log" "$RUN/server.log" 2>/dev/null || true

if (cd "$REPO_ROOT" && cargo test -p piggy-gpui --offline) >"$OUT_DIR/test-gpui.log" 2>&1; then
  pass "cargo test -p piggy-gpui"
else
  failed "cargo test -p piggy-gpui"
fi
if (cd "$REPO_ROOT" && cargo test -p piggy-room-client --offline) >"$OUT_DIR/test-client.log" 2>&1; then
  pass "cargo test -p piggy-room-client"
else
  failed "cargo test -p piggy-room-client"
fi
if (cd "$REPO_ROOT" && cargo test -p piggy-room --offline) >"$OUT_DIR/test-room.log" 2>&1; then
  pass "cargo test -p piggy-room"
else
  failed "cargo test -p piggy-room"
fi
if (cd "$REPO_ROOT" && cargo clippy -p piggy-gpui -p piggy-room-client -p piggy-room --all-targets --offline -- -D warnings) >"$OUT_DIR/clippy.log" 2>&1; then
  pass "cargo clippy -D warnings"
else
  failed "cargo clippy -D warnings"
fi
if (cd "$REPO_ROOT" && cargo fmt --all -- --check) >"$OUT_DIR/fmt.log" 2>&1; then
  pass "cargo fmt --check"
else
  failed "cargo fmt --check"
fi

check_png "disconnected screenshot" "$SHOTS/01-disconnected.png" "292x620"
check_png "connecting screenshot" "$SHOTS/02-connecting.png" "292x620"
check_png "joined 2 players screenshot" "$SHOTS/03-joined-2-players.png" "292x620"
check_png "reconnecting screenshot" "$SHOTS/04-reconnecting.png" "292x620"
check_png "fatal screenshot" "$SHOTS/05-fatal-room-not-found.png" "292x620"

{
  echo ""
  echo "run: $RUN"
  echo "room: $CODE"
  echo "display: $DISPLAY"
  echo "checks: $(grep -c '^PASS' "$OUT_DIR/checks.txt") PASS / $(grep -c '^FAIL' "$OUT_DIR/checks.txt" || true) FAIL"
} >"$RUN/SUMMARY.txt"

if [[ "$fail" -ne 0 ]]; then
  echo "m3.3b evidence failed; see $OUT_DIR/checks.txt" >&2
  exit 1
fi
echo "m3.3b evidence OK: $OUT_DIR"
