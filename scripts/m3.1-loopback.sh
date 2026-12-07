#!/usr/bin/env bash
# M3.1 loopback evidence: one server process, two labeled client instances,
# create -> join -> state -> leave over real TCP on 127.0.0.1.
#
# Usage: scripts/m3.1-loopback.sh [OUT_DIR] [PORT]
#   OUT_DIR defaults to work/20261202-piggy-gpui/output/m3.1-loopback
#   PORT    defaults to 47831
#
# Requires: cargo build -p piggy-room --examples; jq. No network, no tag/release.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${1:-$REPO_ROOT/../output/m3.1-loopback}"
PORT="${2:-47831}"
BIN_DIR="${PIGGY_ROOM_BIN_DIR:-$REPO_ROOT/target/debug}"
ROOM_SERVER="$BIN_DIR/piggy-room"
ROOMCTL="$BIN_DIR/roomctl"
DEMO_BIN="${PIGGY_ROOM_DEMO_BIN:-$REPO_ROOT/target/debug/examples/loopback_two_clients}"

if [[ ! -x "$ROOM_SERVER" || ! -x "$ROOMCTL" ]]; then
  echo "missing binaries in $BIN_DIR; run: cargo build -p piggy-room --examples" >&2
  exit 2
fi

mkdir -p "$OUT_DIR"
OUT_DIR="$(cd "$OUT_DIR" && pwd)"
rm -f "$OUT_DIR"/0*.json "$OUT_DIR"/server.log "$OUT_DIR/checks.txt" "$OUT_DIR/two-clients.log" "$OUT_DIR/transcript.md"

SERVER_LOG="$OUT_DIR/server.log"
SERVER_PID=""
cleanup() {
  if [[ -n "$SERVER_PID" ]] && kill -0 "$SERVER_PID" 2>/dev/null; then
    kill "$SERVER_PID" 2>/dev/null || true
    wait "$SERVER_PID" 2>/dev/null || true
  fi
}
trap cleanup EXIT

{
  echo "# M3.1 loopback transcript"
  echo ""
  echo "- server: \`$ROOM_SERVER\`"
  echo "- client: \`$ROOMCTL\`"
  echo "- endpoint: \`127.0.0.1:$PORT\`"
  echo ""
} > "$OUT_DIR/transcript.md"

"$ROOM_SERVER" --addr "127.0.0.1:$PORT" --max-players 2 >"$SERVER_LOG" 2>&1 &
SERVER_PID=$!

for _ in $(seq 1 100); do
  if "$ROOMCTL" --addr "127.0.0.1:$PORT" ping >/dev/null 2>&1; then
    break
  fi
  sleep 0.05
done

step=1
run_step() {
  local label="$1" instance="$2"
  shift 2
  local file
  file=$(printf "%s/%02d-%s.json" "$OUT_DIR" "$step" "$label")
  if "$ROOMCTL" --addr "127.0.0.1:$PORT" --instance "$instance" "$@" >"$file"; then
    {
      echo "### $step. $label ($instance)"
      echo '```json'
      jq . "$file"
      echo '```'
      echo ""
    } >> "$OUT_DIR/transcript.md"
    step=$((step + 1))
    return 0
  fi
  echo "step $label failed" >&2
  cat "$file" >&2
  return 1
}

A_INSTANCE="player-a"
B_INSTANCE="player-b"

run_step create "$A_INSTANCE" create --name 甲
CODE=$(jq -r '.data.room.code' "$OUT_DIR/01-create.json")
TOKEN_A=$(jq -r '.data.you.token' "$OUT_DIR/01-create.json")
PLAYER_A=$(jq -r '.data.you.player_id' "$OUT_DIR/01-create.json")

run_step join "$B_INSTANCE" join --code "$CODE" --name 乙
TOKEN_B=$(jq -r '.data.you.token' "$OUT_DIR/02-join.json")

run_step state-a "$A_INSTANCE" state --code "$CODE" --token "$TOKEN_A"
run_step state-b "$B_INSTANCE" state --code "$CODE" --token "$TOKEN_B"
run_step leave-b "$B_INSTANCE" leave --code "$CODE" --token "$TOKEN_B"
run_step state-a-after "$A_INSTANCE" state --code "$CODE" --token "$TOKEN_A"
run_step leave-a "$A_INSTANCE" leave --code "$CODE" --token "$TOKEN_A"

# After the host leaves, the room must be gone. This call is expected to fail.
UNKNOWN_FILE="$OUT_DIR/08-state-unknown.json"
if "$ROOMCTL" --addr "127.0.0.1:$PORT" --instance player-c \
    state --code "$CODE" --token "$TOKEN_A" >"$UNKNOWN_FILE" 2>&1; then
  echo "expected UNKNOWN_ROOM after host leave, got success" >&2
  exit 1
fi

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

check_jq "create host seat 0" "$OUT_DIR/01-create.json" '.data.you.role == "host" and .data.you.seat == 0'
check_jq "room code format" "$OUT_DIR/01-create.json" --arg code "$CODE" \
  '.data.room.code == $code and ($code | test("^[2-9A-HJ-NP-Z]{6}$"))'
check_jq "token is 64 hex" "$OUT_DIR/01-create.json" '.data.you.token | test("^[0-9a-f]{64}$")'
check_jq "join guest seat 1" "$OUT_DIR/02-join.json" '.data.you.role == "guest" and .data.you.seat == 1'
check_jq "join sees two players" "$OUT_DIR/02-join.json" '.data.room.players | length == 2'
check_jq "state a reports two players" "$OUT_DIR/03-state-a.json" '.data.room.players | length == 2'
check_jq "state b is same seat" "$OUT_DIR/04-state-b.json" \
  --arg pid "$(jq -r '.data.you.player_id' "$OUT_DIR/02-join.json")" '.data.you.player_id == $pid'
check_jq "guest leave keeps room" "$OUT_DIR/05-leave-b.json" '.data.left == true and .data.room_closed == false'
check_jq "state after guest leave has one player" "$OUT_DIR/06-state-a-after.json" '.data.room.players | length == 1'
check_jq "host leave closes room" "$OUT_DIR/07-leave-a.json" '.data.left == true and .data.room_closed == true'
check_jq "state after close is UNKNOWN_ROOM" "$UNKNOWN_FILE" '.data.code == "UNKNOWN_ROOM"'
if grep -q 'event=create' "$SERVER_LOG" \
  && grep -q 'event=join' "$SERVER_LOG" \
  && grep -q 'event=state' "$SERVER_LOG" \
  && grep -q 'event=leave' "$SERVER_LOG"; then
  pass "server logged create/join/state/leave"
else
  failed "server logged create/join/state/leave"
fi

# Persistent two-client demo with server push (events) over the same binary.
if [[ -x "$DEMO_BIN" ]] && "$DEMO_BIN" >"$OUT_DIR/two-clients.log" 2>&1; then
  pass "two persistent clients receive join/leave events"
else
  failed "two persistent clients receive join/leave events"
fi

{
  echo ""
  echo "## Server log"
  echo '```'
  cat "$SERVER_LOG"
  echo '```'
  echo ""
  echo "Room code: \`$CODE\`  Host player: \`$PLAYER_A\`"
  echo ""
  echo "Tokens are ephemeral test credentials and are not logged by the server."
} >> "$OUT_DIR/transcript.md"

if [[ "$fail" -ne 0 ]]; then
  echo "loopback checks failed" >&2
  exit 1
fi
echo "loopback OK; evidence in $OUT_DIR"
