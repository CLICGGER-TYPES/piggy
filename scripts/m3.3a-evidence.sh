#!/usr/bin/env bash
# M3.3a evidence: real room server + two RoomClients + forced transport cut.
#
# Usage: scripts/m3.3a-evidence.sh [OUT_DIR]
# Default OUT_DIR: work/20261202-piggy-gpui/output/m3.3a-client
# Ports: 47881 (game), 47882 (health).

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${1:-$REPO_ROOT/../output/m3.3a-client}"
ADDR="127.0.0.1:${M33A_GAME_PORT:-47881}"
HEALTH_ADDR="127.0.0.1:${M33A_HEALTH_PORT:-47882}"

command -v jq >/dev/null || {
  echo "m3.3a-evidence: jq is required" >&2
  exit 2
}
command -v curl >/dev/null || {
  echo "m3.3a-evidence: curl is required" >&2
  exit 2
}

mkdir -p "$OUT_DIR"
OUT_DIR="$(cd "$OUT_DIR" && pwd)"
if [[ -e "$OUT_DIR/run" ]]; then
  mv "$OUT_DIR/run" "$OUT_DIR/run-$(date '+%Y%m%d-%H%M%S')"
fi
RUN="$OUT_DIR/run"
mkdir -p "$RUN/data" "$RUN/demo"
rm -f "$OUT_DIR/checks.txt"
: >"$OUT_DIR/checks.txt"

export PIGGY_ROOM_DATA="$RUN/data"
export PIGGY_ROOM_BIN="$REPO_ROOT/target/debug/piggy-room"
export PIGGY_ROOM_ADDR="$ADDR"
export PIGGY_ROOM_HEALTH="$HEALTH_ADDR"
DATA="$PIGGY_ROOM_DATA"
SERVE="$REPO_ROOT/scripts/room-serve.sh"
DEMO="$REPO_ROOT/target/debug/examples/reconnect_demo"
ERROR_TABLE="$REPO_ROOT/target/debug/examples/error_table"
LIFECYCLE="$RUN/lifecycle.log"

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
check_true() {
  local name="$1" value="$2"
  if [[ "$value" == "0" ]]; then
    pass "$name"
  else
    failed "$name"
  fi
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

note "build server and client examples"
if ! (cd "$REPO_ROOT" && cargo build -p piggy-room --bins --offline) >"$RUN/build-server.log" 2>&1; then
  echo "server build failed; see $RUN/build-server.log" >&2
  exit 1
fi
if ! (cd "$REPO_ROOT" && cargo build -p piggy-room-client --examples --offline) >"$RUN/build-client.log" 2>&1; then
  echo "client build failed; see $RUN/build-client.log" >&2
  exit 1
fi

note "error mapping snapshot"
"$ERROR_TABLE" >"$RUN/error-table.json"
check_jq "error table has 18 codes" "$RUN/error-table.json" 'length == 18'
check_jq "error table has zh and en for every code" "$RUN/error-table.json" \
  'all(.[]; (.code | length) > 0 and (.zh | length) > 0 and (.en | length) > 0)'
check_jq "required error codes exist" "$RUN/error-table.json" \
  '[.[].code] | (index("room_not_found") != null) and (index("room_full") != null) and (index("token_invalid") != null) and (index("protocol_mismatch") != null) and (index("kicked") != null) and (index("banned") != null) and (index("whitelist_denied") != null)'

note "start real server"
"$SERVE" start >"$RUN/server-start.txt" 2>&1
curl -sS -o "$RUN/health.json" "http://$HEALTH_ADDR/health"
check_jq "server health is ok" "$RUN/health.json" '.ok == true and .status == "ok"'

note "two clients: create, join, cut A, reconnect"
if "$DEMO" --addr "$ADDR" --out-dir "$RUN/demo" >"$RUN/demo.log" 2>&1; then
  pass "reconnect demo exits 0"
else
  failed "reconnect demo exits 0"
fi
cp -p "$DATA/logs/server.log" "$RUN/server.log"
"$SERVE" stop >"$RUN/server-stop.txt" 2>&1

check_true "demo reports OK" "$(grep -q 'DEMO OK' "$RUN/demo.log"; echo $?)"
check_true "demo observed Reconnecting" "$(grep -q '"state":"reconnecting"' "$RUN/demo.log"; echo $?)"
check_true "demo observed reconnect Joined" "$(grep -q '"state":"joined"' "$RUN/demo.log"; echo $?)"
check_jq "before/after room code match" "$RUN/demo/before-reconnect.json" \
  --slurpfile after "$RUN/demo/after-reconnect.json" '.room.code == $after[0].room.code'
check_jq "before/after player id match" "$RUN/demo/before-reconnect.json" \
  --slurpfile after "$RUN/demo/after-reconnect.json" '.session.player_id == $after[0].session.player_id'
check_jq "before/after seat match" "$RUN/demo/before-reconnect.json" \
  --slurpfile after "$RUN/demo/after-reconnect.json" '.session.seat == $after[0].session.seat'
check_jq "after reconnect still has two players" "$RUN/demo/after-reconnect.json" \
  '.room.players | length == 2'
check_jq "observer sees two players" "$RUN/demo/observer-state.json" \
  '.room.players | length == 2'
check_jq "observer sees host connected" "$RUN/demo/observer-state.json" \
  '.room.players[] | select(.role == "host") | .connected == true'
check_true "server log shows a resume join" "$(grep -q 'event=join' "$RUN/server.log"; echo $?)"

note "cargo test / clippy / fmt"
if (cd "$REPO_ROOT" && cargo test -p piggy-room-client --offline) >"$OUT_DIR/client-test.log" 2>&1; then
  pass "cargo test -p piggy-room-client"
else
  failed "cargo test -p piggy-room-client"
fi
if (cd "$REPO_ROOT" && cargo test -p piggy-room --offline) >"$OUT_DIR/room-test.log" 2>&1; then
  pass "cargo test -p piggy-room (no regression)"
else
  failed "cargo test -p piggy-room (no regression)"
fi
if (cd "$REPO_ROOT" && cargo clippy -p piggy-room-client -p piggy-room --all-targets --offline -- -D warnings) >"$OUT_DIR/clippy.log" 2>&1; then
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
  echo "game addr: $ADDR"
  echo "health addr: $HEALTH_ADDR"
  echo "checks: $(grep -c '^PASS' "$OUT_DIR/checks.txt") PASS / $(grep -c '^FAIL' "$OUT_DIR/checks.txt" || true) FAIL"
} >"$RUN/SUMMARY.txt"

if [[ "$fail" -ne 0 ]]; then
  echo "m3.3a evidence failed; see $OUT_DIR/checks.txt" >&2
  exit 1
fi
echo "m3.3a evidence OK: $RUN"
