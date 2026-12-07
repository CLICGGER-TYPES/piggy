#!/usr/bin/env bash
# M3.4 admin evidence: kick (410/KICKED UI), ban/unban, whitelist, audit,
# restart persistence. Uses a real room-serve + GPUI clients on DISPLAY (default :0).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${1:-$REPO_ROOT/../output/m3.4-admin}"
DISPLAY="${DISPLAY:-:0}"
ADDR="127.0.0.1:47824"
HEALTH="127.0.0.1:47825"
export DISPLAY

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

mkdir -p "$OUT_DIR"
OUT_DIR="$(cd "$OUT_DIR" && pwd)"
if [[ -e "$OUT_DIR/run" ]]; then mv "$OUT_DIR/run" "$OUT_DIR/run-$(date '+%Y%m%d-%H%M%S')"; fi
RUN="$OUT_DIR/run"
mkdir -p "$RUN" "$RUN/saveA" "$RUN/saveB" "$RUN/saveD"
rm -f "$OUT_DIR/checks.txt"; : >"$OUT_DIR/checks.txt"

export PIGGY_ROOM_DATA="$RUN/data"
export PIGGY_ROOM_BIN="$REPO_ROOT/target/debug/piggy-room"
export PIGGY_ROOM_ADDR="$ADDR"
export PIGGY_ROOM_HEALTH="$HEALTH"
SERVE="$REPO_ROOT/scripts/room-serve.sh"
ROOMCTL="$REPO_ROOT/target/debug/roomctl"
UI="$REPO_ROOT/target/debug/piggy-gpui"
ADMIN="$PIGGY_ROOM_DATA/run/admin.sock"
PIDS=()
LAST_WIN=""
fail=0

note() { printf '%s %s\n' "$(date '+%Y-%m-%dT%H:%M:%S%z')" "$*" | tee -a "$RUN/lifecycle.log" >>"$RUN/actions.log"; }
pass() { echo "PASS $1" | tee -a "$OUT_DIR/checks.txt"; }
failed() { echo "FAIL $1" | tee -a "$OUT_DIR/checks.txt"; fail=1; }
check_true() { local n=$1 v=$2; [[ "$v" == 0 ]] && pass "$n" || failed "$n"; }
check_grep() { local n=$1 f=$2 p=$3; grep -Eq "$p" "$f" 2>/dev/null && pass "$n" || failed "$n"; }
check_jq() { local n=$1 f=$2; shift 2; jq -e "$@" "$f" >/dev/null 2>&1 && pass "$n" || failed "$n"; }
check_png() {
  local n=$1 f=$2 bytes dim
  [[ -f "$f" ]] || { failed "$n"; return; }
  bytes=$(stat -c '%s' "$f"); dim=$(identify -format '%wx%h' "$f" 2>/dev/null || echo '?')
  check_true "$n (${dim}, ${bytes}B)" "$([[ "$dim" == "292x620" && "$bytes" -ge 3000 ]]; echo $?)"
}

cleanup() {
  local p
  for p in "${PIDS[@]:-}"; do [[ -n "$p" ]] && kill "$p" 2>/dev/null || true; done
  "$SERVE" stop >/dev/null 2>&1 || true
}
trap cleanup EXIT

wait_pid_gone() { local pid=$1 i; for ((i=0;i<50;i++)); do kill -0 "$pid" 2>/dev/null || return 0; sleep 0.1; done; return 1; }
kill_panel() { local pid=$1; kill "$pid" 2>/dev/null || true; wait_pid_gone "$pid" || true; }

win_count() {
  python3 - <<'PY'
import os
from Xlib import display
d=display.Display(os.environ.get('DISPLAY',':0'))
print(sum(1 for w in d.screen().root.query_tree().children if w.get_wm_class() and w.get_wm_class()[0]=='piggy-panel'))
PY
}
newest_window() {
  python3 - <<'PY'
import os
from Xlib import display
d=display.Display(os.environ.get('DISPLAY',':0'))
ids=[w.id for w in d.screen().root.query_tree().children if w.get_wm_class() and w.get_wm_class()[0]=='piggy-panel']
print(hex(max(ids)) if ids else '')
PY
}
start_panel() {
  local tag=$1 x=$2 y=$3 name=$4 save=$5 envs=${6:-} before count i
  before=$(win_count)
  rm -f "$save"/piggy.panel.lock "$save"/piggy.panel.guard
  env -u WAYLAND_DISPLAY DISPLAY="$DISPLAY" GPUI_X11_SCALE_FACTOR=1 \
    PIGGY_SAVE_DIR="$save" PIGGY_X="$x" PIGGY_Y="$y" PIGGY_START_ROUTE=online \
    PIGGY_ONLINE_NAME="$name" PIGGY_ONLINE_ADDR="$ADDR" \
    PIGGY_ONLINE_LOG="$RUN/online-$tag.log" $envs \
    "$UI" >"$RUN/panel-$tag.log" 2>&1 &
  local pid=$!; PIDS+=("$pid"); echo "$pid" >"$RUN/panel-$tag.pid"
  for ((i=0;i<120;i++)); do
    count=$(win_count)
    if (( count > before )); then LAST_WIN=$(newest_window); break; fi
    sleep 0.1
  done
  [[ -n "$LAST_WIN" ]] || { echo "panel $tag failed" >&2; return 1; }
  "$XDO" windowmove "$LAST_WIN" "$x" "$y" >/dev/null 2>&1 || true
  echo "$LAST_WIN" >"$RUN/win-$tag.txt"
  note "panel $tag window=$LAST_WIN"
}
click_panel() { "$XDO" mousemove --window "$1" "$2" "$3" click 1 >/dev/null 2>&1; }
shot_panel() {
  local id=$1 out=$2 raw="$RUN/.shot-$$.png"
  "$XDO" windowraise "$id" >/dev/null 2>&1 || true
  sleep 0.25
  import -window "$id" "$raw"
  magick "$raw" -crop 292x620+0+0 +repage "$out"
  rm -f "$raw"
  note "shot $(basename "$out")"
}
wait_log() { local f=$1 p=$2 i; for ((i=0;i<100;i++)); do grep -Eq "$p" "$f" 2>/dev/null && return 0; sleep 0.1; done; return 1; }

note "build"
(cd "$REPO_ROOT" && cargo build -p piggy-room --bins -p piggy-gpui --offline) >"$RUN/build.log" 2>&1 || { echo "build failed" >&2; exit 1; }
"$SERVE" stop >/dev/null 2>&1 || true

note "start room service"
"$SERVE" start >"$RUN/server-start.txt" 2>&1
tail -n 1 "$RUN/server-start.txt" >"$RUN/health-start.json"
check_jq "server health" "$RUN/health-start.json" '.ok == true'

note "panel A creates room"
start_panel A 120 60 "甲" "$RUN/saveA"
click_panel "$(cat "$RUN/win-A.txt")" 80 384
wait_log "$RUN/online-A.log" '"state":"joined"' || true
check_grep "A joined" "$RUN/online-A.log" '"state":"joined"'
CODE=$("$ROOMCTL" --socket "$ADMIN" admin dump | jq -r '.state.rooms[0].code')
[[ -n "$CODE" ]] || { echo "no room code" >&2; exit 1; }
note "room $CODE"

note "panel B joins"
start_panel B 520 60 "乙" "$RUN/saveB" "PIGGY_ONLINE_CODE=$CODE"
click_panel "$(cat "$RUN/win-B.txt")" 210 384
wait_log "$RUN/online-B.log" '"state":"joined"' || true
check_grep "B joined" "$RUN/online-B.log" '"state":"joined"'
"$ROOMCTL" --socket "$ADMIN" admin dump >"$RUN/joined-dump.json"
PLAYER_B=$("$ROOMCTL" --socket "$ADMIN" admin dump | jq -r '.state.rooms[0].players[] | select(.name=="乙") | .player_id')
[[ -n "$PLAYER_B" ]] || { echo "no B player id" >&2; exit 1; }

note "kick B"
"$ROOMCTL" --socket "$ADMIN" admin kick --room "$CODE" --player "$PLAYER_B" >"$RUN/kick.json"
check_jq "kick reply" "$RUN/kick.json" '.ok == true and .action == "kick"'
wait_log "$RUN/online-B.log" '"code":"kicked"' || true
check_grep "B received KICKED" "$RUN/online-B.log" '"code":"kicked"'
sleep 0.4
shot_panel "$(cat "$RUN/win-B.txt")" "$OUT_DIR/01-kicked-fatal.png"
check_png "kicked fatal screenshot" "$OUT_DIR/01-kicked-fatal.png"

note "ban and show banned fatal in a fresh client"
"$ROOMCTL" --socket "$ADMIN" admin ban --scope global --player "乙" >"$RUN/ban.json"
check_jq "ban reply" "$RUN/ban.json" '.ok == true and .ban.name == "乙"'
BAN_ID=$(jq -r '.ban.id' "$RUN/ban.json")
start_panel D 900 60 "乙" "$RUN/saveD" "PIGGY_ONLINE_CODE=$CODE"
click_panel "$(cat "$RUN/win-D.txt")" 210 384
wait_log "$RUN/online-D.log" '"code":"banned"' || true
check_grep "banned join rejected" "$RUN/online-D.log" '"code":"banned"'
sleep 0.4
shot_panel "$(cat "$RUN/win-D.txt")" "$OUT_DIR/02-banned-fatal.png"
check_png "banned fatal screenshot" "$OUT_DIR/02-banned-fatal.png"

note "unban lets 乙 join again"
"$ROOMCTL" --socket "$ADMIN" admin unban --id "$BAN_ID" >"$RUN/unban.json"
check_jq "unban reply" "$RUN/unban.json" '.ok == true'
"$ROOMCTL" --addr "$ADDR" join --code "$CODE" --name "乙" >"$RUN/after-unban-join.json"
check_jq "join after unban" "$RUN/after-unban-join.json" '.op == "ok"'
TOKEN_REJOIN=$(jq -r '.data.you.token' "$RUN/after-unban-join.json")
"$ROOMCTL" --addr "$ADDR" leave --code "$CODE" --token "$TOKEN_REJOIN" >"$RUN/after-unban-leave.json" 2>&1 || true
"$ROOMCTL" --socket "$ADMIN" admin list-bans >"$RUN/list-bans-after-unban.json"
check_jq "ban list empty after unban" "$RUN/list-bans-after-unban.json" '.bans | length == 0'

note "whitelist enforcement"
"$ROOMCTL" --socket "$ADMIN" admin whitelist on >"$RUN/whitelist-on.json"
check_jq "whitelist on" "$RUN/whitelist-on.json" '.ok == true and .enabled == true'
if "$ROOMCTL" --addr "$ADDR" join --code "$CODE" --name "丙" >"$RUN/whitelist-denied.json" 2>&1; then
  failed "whitelist denied new player"
else
  check_jq "whitelist denied new player" "$RUN/whitelist-denied.json" '.data.code == "WHITELIST_DENIED"'
fi
"$ROOMCTL" --socket "$ADMIN" admin whitelist add --player "丙" >"$RUN/whitelist-add.json"
check_jq "whitelist add" "$RUN/whitelist-add.json" '.ok == true'
"$ROOMCTL" --addr "$ADDR" join --code "$CODE" --name "丙" >"$RUN/whitelist-allowed.json"
check_jq "whitelisted join" "$RUN/whitelist-allowed.json" '.op == "ok"'

note "ban persists across restart"
"$ROOMCTL" --socket "$ADMIN" admin ban --scope global --player "戊" --duration 1h >"$RUN/ban-persist.json"
check_jq "persist ban reply" "$RUN/ban-persist.json" '.ok == true'
"$SERVE" stop >/dev/null 2>&1
"$SERVE" start >"$RUN/server-restart.txt" 2>&1
"$ROOMCTL" --addr "$ADDR" create --name "己" >"$RUN/create-after-restart.json"
CODE2=$(jq -r '.data.room.code' "$RUN/create-after-restart.json")
if "$ROOMCTL" --addr "$ADDR" join --code "$CODE2" --name "戊" >"$RUN/persisted-ban-join.json" 2>&1; then
  failed "ban persisted after restart"
else
  check_jq "ban persisted after restart" "$RUN/persisted-ban-join.json" '.data.code == "BANNED"'
fi

note "audit log"
cp -p "$PIGGY_ROOM_DATA/audit.log" "$RUN/audit.log"
check_grep "audit kick" "$RUN/audit.log" '"action":"kick"'
check_grep "audit ban" "$RUN/audit.log" '"action":"ban"'
check_grep "audit unban" "$RUN/audit.log" '"action":"unban"'
check_grep "audit whitelist" "$RUN/audit.log" '"action":"whitelist_on"'
check_true "audit mode 600" "$([[ "$(stat -c '%a' "$PIGGY_ROOM_DATA/audit.log")" == "600" ]]; echo $?)"
check_jq "audit fields" "$RUN/audit.log" -s 'all(.[]; (.ts_ms > 0) and (.operator | startswith("unix:")) and (.target | type == "object") and (.result == "ok"))'

cp -p "$PIGGY_ROOM_DATA/logs/server.log" "$RUN/server.log" 2>/dev/null || true
"$SERVE" stop >/dev/null 2>&1 || true
kill_panel "$(cat "$RUN/panel-A.pid")" 2>/dev/null || true
kill_panel "$(cat "$RUN/panel-B.pid")" 2>/dev/null || true
kill_panel "$(cat "$RUN/panel-D.pid")" 2>/dev/null || true

if (cd "$REPO_ROOT" && cargo test -p piggy-room --offline) >"$OUT_DIR/test-room.log" 2>&1; then pass "cargo test -p piggy-room"; else failed "cargo test -p piggy-room"; fi
if (cd "$REPO_ROOT" && cargo test -p piggy-room-client --offline) >"$OUT_DIR/test-client.log" 2>&1; then pass "cargo test -p piggy-room-client"; else failed "cargo test -p piggy-room-client"; fi
if (cd "$REPO_ROOT" && cargo test -p piggy-gpui --offline) >"$OUT_DIR/test-gpui.log" 2>&1; then pass "cargo test -p piggy-gpui"; else failed "cargo test -p piggy-gpui"; fi
if (cd "$REPO_ROOT" && cargo clippy -p piggy-room -p piggy-room-client -p piggy-gpui --all-targets --offline -- -D warnings) >"$OUT_DIR/clippy.log" 2>&1; then pass "cargo clippy -D warnings"; else failed "cargo clippy -D warnings"; fi
if (cd "$REPO_ROOT" && cargo fmt --all -- --check) >"$OUT_DIR/fmt.log" 2>&1; then pass "cargo fmt --check"; else failed "cargo fmt --check"; fi

{
  echo ""
  echo "run: $RUN"
  echo "room: $CODE"
  echo "player B: $PLAYER_B"
  echo "checks: $(grep -c '^PASS' "$OUT_DIR/checks.txt") PASS / $(grep -c '^FAIL' "$OUT_DIR/checks.txt" || true) FAIL"
} >"$RUN/SUMMARY.txt"

if [[ "$fail" -ne 0 ]]; then echo "m3.4 evidence failed; see $OUT_DIR/checks.txt" >&2; exit 1; fi
echo "m3.4 evidence OK: $OUT_DIR"
