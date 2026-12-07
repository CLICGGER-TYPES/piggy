#!/usr/bin/env bash
# M3.2 evidence harness: real process lifecycle, persistence, restart, corrupt
# recovery, admin/health probes, backup, and an M3.1 loopback regression.
#
# Usage: scripts/m3.2-evidence.sh [OUT_DIR]
# Default OUT_DIR: work/20261202-piggy-gpui/output/m3.2-persist
#
# Ports: 47861 (game), 47862 (health); M3.1 regression uses its own 47831.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${1:-$REPO_ROOT/../output/m3.2-persist}"
PORTS_GAME="${M32_GAME_PORT:-47861}"
PORTS_HEALTH="${M32_HEALTH_PORT:-47862}"
ADDR="127.0.0.1:$PORTS_GAME"
HEALTH_ADDR="127.0.0.1:$PORTS_HEALTH"

command -v jq >/dev/null || {
  echo "m3.2-evidence: jq is required" >&2
  exit 2
}
command -v curl >/dev/null || {
  echo "m3.2-evidence: curl is required" >&2
  exit 2
}

mkdir -p "$OUT_DIR"
OUT_DIR="$(cd "$OUT_DIR" && pwd)"
if [[ -e "$OUT_DIR/run" ]]; then
  mv "$OUT_DIR/run" "$OUT_DIR/run-$(date '+%Y%m%d-%H%M%S')"
fi
RUN="$OUT_DIR/run"
mkdir -p "$RUN/data" "$RUN/health" "$RUN/admin" "$RUN/corrupt" "$RUN/regression"
rm -f "$OUT_DIR/checks.txt"
: >"$OUT_DIR/checks.txt"

export PIGGY_ROOM_DATA="$RUN/data"
export PIGGY_ROOM_BIN="$REPO_ROOT/target/debug/piggy-room"
export PIGGY_ROOM_ADDR="$ADDR"
export PIGGY_ROOM_HEALTH="$HEALTH_ADDR"
SERVE="$REPO_ROOT/scripts/room-serve.sh"
ROOMCTL="$REPO_ROOT/target/debug/roomctl"
LIFECYCLE="$RUN/lifecycle.log"
DATA="$PIGGY_ROOM_DATA"
STATE="$DATA/state.json"
ADMIN="$DATA/run/admin.sock"

note() {
  printf '%s %s\n' "$(date '+%Y-%m-%dT%H:%M:%S%z')" "$*" | tee -a "$LIFECYCLE"
}

fail=0
pass() {
  echo "PASS $1" | tee -a "$OUT_DIR/checks.txt"
}
failed() {
  echo "FAIL $1" | tee -a "$OUT_DIR/checks.txt"
  fail=1
}
check_jq() {
  local name="$1" file="$2"
  shift 2
  if jq -e "$@" "$file" >/dev/null 2>&1; then
    pass "$name"
  else
    failed "$name"
  fi
}
check_true() {
  local name="$1" value="$2"
  if [[ "$value" == "0" ]]; then
    pass "$name"
  else
    failed "$name"
  fi
}

note "build server/client"
if ! (cd "$REPO_ROOT" && cargo build -p piggy-room --bins --offline) >"$RUN/build.log" 2>&1; then
  echo "build failed; see $RUN/build.log" >&2
  exit 1
fi

note "start #1"
"$SERVE" start >"$RUN/start-1.txt" 2>&1
check_true "start creates pid file" "$([[ -s "$DATA/run/piggy-room.pid" ]]; echo $?)"
PID1="$(cat "$DATA/run/piggy-room.pid")"
note "started pid=$PID1"

"$SERVE" start >"$RUN/start-2-idempotent.txt" 2>&1
check_true "second start is idempotent" "$(grep -q 'already running' "$RUN/start-2-idempotent.txt"; echo $?)"
check_true "second start keeps same pid" "$([[ "$(cat "$DATA/run/piggy-room.pid")" == "$PID1" ]]; echo $?)"

if "$SERVE" status >"$RUN/status-1.txt" 2>&1; then STATUS1=0; else STATUS1=$?; fi
tail -n 1 "$RUN/status-1.txt" >"$RUN/status-1.json"
check_true "status exits 0 while running" "$([[ "$STATUS1" == "0" ]]; echo $?)"
check_jq "status body is ok" "$RUN/status-1.json" '.ok == true and .status == "ok"' 

note "create/join through two instances"
"$ROOMCTL" --addr "$ADDR" --instance persist-a create --name 甲 >"$RUN/before-create.json"
CODE="$(jq -r '.data.room.code' "$RUN/before-create.json")"
TOKEN_A="$(jq -r '.data.you.token' "$RUN/before-create.json")"
PLAYER_A="$(jq -r '.data.you.player_id' "$RUN/before-create.json")"
"$ROOMCTL" --addr "$ADDR" --instance persist-b join --code "$CODE" --name 乙 >"$RUN/before-join.json"
TOKEN_B="$(jq -r '.data.you.token' "$RUN/before-join.json")"
check_jq "before restart room has two players" "$RUN/before-join.json" '.data.room.players | length == 2'

"$ROOMCTL" --socket "$ADMIN" admin ping >"$RUN/admin/ping.json"
"$ROOMCTL" --socket "$ADMIN" admin stats >"$RUN/admin/stats-before.json"
"$ROOMCTL" --socket "$ADMIN" --pretty admin dump >"$RUN/before-dump.json"
check_jq "admin ping ok" "$RUN/admin/ping.json" '.ok == true and .pong == true'
check_jq "admin stats sees room" "$RUN/admin/stats-before.json" '.ok == true and .rooms == 1 and .players == 2'
check_jq "admin dump sees room code" "$RUN/before-dump.json" --arg code "$CODE" '.state.rooms[0].code == $code'
check_true "admin socket is 0600" "$([[ "$(stat -c '%a' "$ADMIN")" == "600" ]]; echo $?)"

curl -sS -o "$RUN/health/ok.json" -w '%{http_code}' "http://$HEALTH_ADDR/health" >"$RUN/health/ok.code"
curl -sS -o "$RUN/health/not-found.json" -w '%{http_code}' "http://$HEALTH_ADDR/nope" >"$RUN/health/not-found.code"
check_true "health returns 200" "$([[ "$(cat "$RUN/health/ok.code")" == "200" ]]; echo $?)"
check_jq "health shows room and ok" "$RUN/health/ok.json" '.ok == true and .status == "ok" and .rooms == 1'
check_true "health unknown path is 404" "$([[ "$(cat "$RUN/health/not-found.code")" == "404" ]]; echo $?)"
check_true "state file is 0600" "$([[ "$(stat -c '%a' "$STATE")" == "600" ]]; echo $?)"
check_true "state file has no plaintext token" "$(grep -q "$TOKEN_A" "$STATE" && echo 1 || echo 0)"

note "stop #1 and copy pre-restart state"
"$SERVE" stop >"$RUN/stop-1.txt" 2>&1
cp -p "$STATE" "$RUN/before-restart-state.json"
"$SERVE" stop >"$RUN/stop-2-idempotent.txt" 2>&1
check_true "stop removes pid file" "$([[ ! -e "$DATA/run/piggy-room.pid" ]]; echo $?)"
check_true "second stop is idempotent" "$(grep -q 'not running' "$RUN/stop-2-idempotent.txt"; echo $?)"
if "$SERVE" status >"$RUN/status-2.txt" 2>&1; then STATUS2=0; else STATUS2=$?; fi
check_true "status exits 3 when stopped" "$([[ "$STATUS2" == "3" ]]; echo $?)"

note "start #2 (restart recovery)"
"$SERVE" start >"$RUN/start-3-restart.txt" 2>&1
PID2="$(cat "$DATA/run/piggy-room.pid")"
check_true "restart gets a new pid" "$([[ "$PID2" != "$PID1" ]]; echo $?)"
curl -sS -o "$RUN/health/after-restart.json" "http://$HEALTH_ADDR/health"
"$ROOMCTL" --addr "$ADDR" --instance persist-a state --code "$CODE" --token "$TOKEN_A" >"$RUN/after-restart-state-a.json"
"$ROOMCTL" --addr "$ADDR" --instance persist-b state --code "$CODE" --token "$TOKEN_B" >"$RUN/after-restart-state-b.json"
"$ROOMCTL" --socket "$ADMIN" --pretty admin dump >"$RUN/after-dump.json"
cp -p "$STATE" "$RUN/after-restart-state.json"
check_jq "restart keeps room code" "$RUN/after-restart-state-a.json" --arg code "$CODE" '.data.room.code == $code'
check_jq "restart keeps host seat" "$RUN/after-restart-state-a.json" --arg pid "$PLAYER_A" '.data.you.player_id == $pid and .data.you.seat == 0'
check_jq "restart keeps two seats" "$RUN/after-restart-state-a.json" '.data.room.players | length == 2'
check_jq "health reports restored" "$RUN/health/after-restart.json" '.persistence.load_status == "restored" and .persistence.rooms_loaded == 1'
check_jq "dump after restart has same room" "$RUN/after-dump.json" --arg code "$CODE" '.state.rooms[0].code == $code'

note "backup twice"
"$SERVE" backup >"$RUN/admin/backup-1.txt" 2>&1
sleep 1
"$SERVE" backup >"$RUN/admin/backup-2.txt" 2>&1
BACKUP1="$(awk '{print $NF}' "$RUN/admin/backup-1.txt" | tail -1)"
BACKUP2="$(awk '{print $NF}' "$RUN/admin/backup-2.txt" | tail -1)"
check_true "backup files are unique" "$([[ "$BACKUP1" != "$BACKUP2" ]]; echo $?)"
check_true "backup files exist" "$([[ -f "$BACKUP1" && -f "$BACKUP2" ]]; echo $?)"
check_jq "backup 1 is valid state json" "$BACKUP1" --arg code "$CODE" '.rooms[0].code == $code'

note "corrupt state recovery"
"$SERVE" stop >"$RUN/stop-3.txt" 2>&1
cp -p "$STATE" "$RUN/good-state.json"
printf '{ this is not json\n' >"$STATE"
"$SERVE" start >"$RUN/corrupt/start.txt" 2>&1
"$ROOMCTL" --socket "$ADMIN" admin stats >"$RUN/corrupt/stats.json"
"$ROOMCTL" --socket "$ADMIN" --pretty admin dump >"$RUN/corrupt/dump.json"
curl -sS -o "$RUN/corrupt/health.json" "http://$HEALTH_ADDR/health"
CORRUPT_BACKUP="$(ls -1t "$DATA"/state.json.corrupt-* 2>/dev/null | head -1 || true)"
[[ -n "$CORRUPT_BACKUP" ]] && cp -p "$CORRUPT_BACKUP" "$RUN/corrupt/state.corrupt.json"
cp -p "$STATE" "$RUN/corrupt/rewritten-state.json"
check_jq "corrupt start recovered empty" "$RUN/corrupt/stats.json" '.ok == true and .rooms == 0 and .persistence.load_status == "recovered_corrupt"'
check_jq "corrupt dump has no rooms" "$RUN/corrupt/dump.json" '.state.rooms | length == 0'
check_jq "corrupt health is degraded" "$RUN/corrupt/health.json" '.status == "degraded" and .persistence.load_status == "recovered_corrupt"'
check_true "corrupt backup preserves bad bytes" "$([[ -f "$RUN/corrupt/state.corrupt.json" ]] && grep -q 'this is not json' "$RUN/corrupt/state.corrupt.json"; echo $?)"
cp -p "$DATA/logs/server.log" "$RUN/corrupt/server.log"
check_true "startup log warns state_corrupt" "$(grep -q 'event=state_corrupt' "$RUN/corrupt/server.log"; echo $?)"
check_jq "rewritten state is valid empty" "$RUN/corrupt/rewritten-state.json" '.rooms | length == 0'

note "start/stop idempotency after corrupt recovery"
"$SERVE" stop >"$RUN/stop-4.txt" 2>&1
"$SERVE" start >"$RUN/start-4.txt" 2>&1
"$SERVE" start >"$RUN/start-5-idempotent.txt" 2>&1
check_true "post-corrupt start is idempotent" "$(grep -q 'already running' "$RUN/start-5-idempotent.txt"; echo $?)"
"$SERVE" stop >"$RUN/stop-5.txt" 2>&1
"$SERVE" stop >"$RUN/stop-6-idempotent.txt" 2>&1
check_true "post-corrupt stop is idempotent" "$(grep -q 'not running' "$RUN/stop-6-idempotent.txt"; echo $?)"

note "log rotation (>= 1 MiB on start)"
ROTATE_DATA="$RUN/rotate-data"
mkdir -p "$ROTATE_DATA/logs"
head -c 1100000 /dev/zero | tr '\0' 'x' >"$ROTATE_DATA/logs/server.log"
PIGGY_ROOM_DATA="$ROTATE_DATA" PIGGY_ROOM_ADDR="127.0.0.1:47863" PIGGY_ROOM_HEALTH="127.0.0.1:47864" \
  "$SERVE" start >"$RUN/rotate-start.txt" 2>&1
ROTATED_COUNT="$(ls -1 "$ROTATE_DATA"/logs/server-*.log 2>/dev/null | wc -l)"
check_true "log rotation archives oversized log" "$([[ "$ROTATED_COUNT" -ge 1 ]]; echo $?)"
check_true "log rotation starts a fresh log" "$([[ -f "$ROTATE_DATA/logs/server.log" && "$(stat -c '%s' "$ROTATE_DATA/logs/server.log")" -lt 1048576 ]]; echo $?)"
PIGGY_ROOM_DATA="$ROTATE_DATA" PIGGY_ROOM_ADDR="127.0.0.1:47863" PIGGY_ROOM_HEALTH="127.0.0.1:47864" \
  "$SERVE" stop >"$RUN/rotate-stop.txt" 2>&1

note "M3.1 loopback regression"
if "$REPO_ROOT/scripts/m3.1-loopback.sh" >"$RUN/regression/m3.1-loopback.log" 2>&1; then
  cp "$REPO_ROOT/../output/m3.1-loopback/checks.txt" "$RUN/regression/m3.1-checks.txt"
  cp "$REPO_ROOT/../output/m3.1-loopback/two-clients.log" "$RUN/regression/m3.1-two-clients.log"
  pass "M3.1 loopback still passes"
else
  failed "M3.1 loopback still passes"
fi
check_true "M3.1 checks have 13 PASS and 0 FAIL" "$([[ "$(grep -c '^PASS' "$RUN/regression/m3.1-checks.txt")" -eq 13 && "$(grep -c '^FAIL' "$RUN/regression/m3.1-checks.txt" || true)" -eq 0 ]]; echo $?)"

note "cargo test / clippy / fmt"
if (cd "$REPO_ROOT" && cargo test -p piggy-room --offline) >"$OUT_DIR/test.log" 2>&1; then
  pass "cargo test -p piggy-room"
else
  failed "cargo test -p piggy-room"
fi
if (cd "$REPO_ROOT" && cargo clippy -p piggy-room --all-targets --offline -- -D warnings) >"$OUT_DIR/clippy.log" 2>&1; then
  pass "cargo clippy -D warnings"
else
  failed "cargo clippy -D warnings"
fi
if (cd "$REPO_ROOT" && cargo fmt --all -- --check) >"$OUT_DIR/fmt.log" 2>&1; then
  pass "cargo fmt --check"
else
  failed "cargo fmt --check"
fi

{
  echo ""
  echo "run: $RUN"
  echo "room code: $CODE"
  echo "host player: $PLAYER_A"
  echo "game addr: $ADDR"
  echo "health addr: $HEALTH_ADDR"
  echo "pid #1: $PID1"
  echo "pid #2: $PID2"
  echo "backup 1: $BACKUP1"
  echo "backup 2: $BACKUP2"
  echo "corrupt backup: ${CORRUPT_BACKUP:-<none>}"
  echo ""
  echo "checks: $(grep -c '^PASS' "$OUT_DIR/checks.txt") PASS / $(grep -c '^FAIL' "$OUT_DIR/checks.txt" || true) FAIL"
} >"$RUN/SUMMARY.txt"

if [[ "$fail" -ne 0 ]]; then
  echo "m3.2 evidence failed; see $OUT_DIR/checks.txt" >&2
  exit 1
fi
echo "m3.2 evidence OK: $RUN"
