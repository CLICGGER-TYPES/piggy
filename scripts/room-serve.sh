#!/usr/bin/env bash
# One-click lifecycle for the piggy room service (M3.2).
#
#   scripts/room-serve.sh start|stop|status|backup
#
# Env:
#   PIGGY_ROOM_DATA   data dir (default: ${XDG_STATE_HOME:-$HOME/.local/state}/piggy-room)
#   PIGGY_ROOM_BIN    server binary (default: target/release then target/debug)
#   PIGGY_ROOM_ADDR   game listen addr (default 127.0.0.1:47824)
#   PIGGY_ROOM_HEALTH health addr (default 127.0.0.1:47825)
#
# Layout under PIGGY_ROOM_DATA:
#   state.json            atomic snapshot
#   admin.sock            0600 local admin socket
#   run/piggy-room.pid    pid file
#   logs/server.log       append-only stdout/stderr
#   backups/state-<ts>-<pid>-<rand>.json
#
# This script never runs `rm -rf`; it only deletes explicit pid/log/backup files.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DATA_DIR="${PIGGY_ROOM_DATA:-${XDG_STATE_HOME:-$HOME/.local/state}/piggy-room}"
DATA_DIR="${DATA_DIR%/}"
ADDR="${PIGGY_ROOM_ADDR:-127.0.0.1:47824}"
HEALTH="${PIGGY_ROOM_HEALTH:-127.0.0.1:47825}"
if [[ -n "${PIGGY_ROOM_BIN:-}" ]]; then
  BIN="$PIGGY_ROOM_BIN"
elif [[ -x "$REPO_ROOT/target/release/piggy-room" ]]; then
  BIN="$REPO_ROOT/target/release/piggy-room"
else
  BIN="$REPO_ROOT/target/debug/piggy-room"
fi

RUN_DIR="$DATA_DIR/run"
LOG_DIR="$DATA_DIR/logs"
BACKUP_DIR="$DATA_DIR/backups"
PID_FILE="$RUN_DIR/piggy-room.pid"
ADMIN_SOCKET="$RUN_DIR/admin.sock"
STATE_FILE="$DATA_DIR/state.json"
SERVER_LOG="$LOG_DIR/server.log"
LOG_LIMIT_BYTES=$((1024 * 1024))
LOG_KEEP=5
BACKUP_KEEP=10

usage() {
  cat <<'EOF'
usage: room-serve.sh <start|stop|status|backup>

  start    start the room service if not running (idempotent), wait for /health
  stop     stop via pid file (idempotent), never leaves a stale pid
  status   exit 0 healthy, 3 stopped, 4 running but unhealthy
  backup   atomically copy state.json into backups/ with a unique name

env: PIGGY_ROOM_DATA, PIGGY_ROOM_BIN, PIGGY_ROOM_ADDR, PIGGY_ROOM_HEALTH
EOF
}

log() {
  printf '%s %s\n' "$(date '+%Y-%m-%dT%H:%M:%S%z')" "$*"
}

require_binary() {
  if [[ ! -x "$BIN" ]]; then
    echo "room-serve: missing server binary: $BIN (run: cargo build -p piggy-room)" >&2
    exit 2
  fi
}

is_running() {
  [[ -f "$PID_FILE" ]] || return 1
  local pid
  pid="$(cat "$PID_FILE" 2>/dev/null || true)"
  [[ "$pid" =~ ^[0-9]+$ ]] || return 1
  kill -0 "$pid" 2>/dev/null || return 1
  local cmdline=""
  if [[ -r "/proc/$pid/cmdline" ]]; then
    cmdline="$(tr '\0' ' ' < "/proc/$pid/cmdline" 2>/dev/null || true)"
  fi
  [[ "$cmdline" == *piggy-room* ]]
}

read_pid() {
  cat "$PID_FILE"
}

cleanup_socket() {
  if [[ -S "$ADMIN_SOCKET" ]]; then
    rm -f "$ADMIN_SOCKET"
  fi
}

wait_health() {
  local tries="${1:-100}"
  local i
  for ((i = 0; i < tries; i++)); do
    if curl -fsS --max-time 1 "http://$HEALTH/health" >/dev/null 2>&1; then
      return 0
    fi
    sleep 0.1
  done
  return 1
}

rotate_log() {
  [[ -f "$SERVER_LOG" ]] || return 0
  local size
  size="$(stat -c '%s' "$SERVER_LOG" 2>/dev/null || echo 0)"
  if (( size > LOG_LIMIT_BYTES )); then
    local rotated="$LOG_DIR/server-$(date '+%Y%m%d-%H%M%S').log"
    mv "$SERVER_LOG" "$rotated"
    log "rotated log -> $rotated"
    # Keep only the newest LOG_KEEP rotated files; delete explicit files only.
    local old
    while IFS= read -r old; do
      [[ -n "$old" ]] && rm -f "$old"
    done < <(ls -1t "$LOG_DIR"/server-*.log 2>/dev/null | tail -n +$((LOG_KEEP + 1)))
  fi
}

cmd_start() {
  require_binary
  if is_running; then
    log "already running pid=$(read_pid) addr=$ADDR"
    exit 0
  fi
  if [[ -f "$PID_FILE" ]]; then
    log "removing stale pid file (pid not running)"
    rm -f "$PID_FILE"
  fi
  mkdir -p "$RUN_DIR" "$LOG_DIR" "$BACKUP_DIR"
  rotate_log
  log "starting $BIN addr=$ADDR health=$HEALTH data=$DATA_DIR"
  nohup "$BIN" \
    --addr "$ADDR" \
    --data-dir "$DATA_DIR" \
    --admin-socket "$ADMIN_SOCKET" \
    --health-listen "$HEALTH" \
    >>"$SERVER_LOG" 2>&1 &
  local pid=$!
  printf '%s\n' "$pid" >"$PID_FILE"
  if ! wait_health 120; then
    log "health check failed after start; pid=$pid"
    tail -n 20 "$SERVER_LOG" >&2 || true
    if kill -0 "$pid" 2>/dev/null; then
      kill "$pid" 2>/dev/null || true
    fi
    rm -f "$PID_FILE"
    exit 1
  fi
  if ! kill -0 "$pid" 2>/dev/null; then
    log "server exited during startup; see $SERVER_LOG"
    tail -n 20 "$SERVER_LOG" >&2 || true
    rm -f "$PID_FILE"
    exit 1
  fi
  log "started pid=$pid"
  curl -fsS --max-time 2 "http://$HEALTH/health"
  echo
}

cmd_stop() {
  if ! [[ -f "$PID_FILE" ]]; then
    log "not running (no pid file)"
    exit 0
  fi
  local pid
  pid="$(cat "$PID_FILE" 2>/dev/null || true)"
  if ! [[ "$pid" =~ ^[0-9]+$ ]] || ! kill -0 "$pid" 2>/dev/null; then
    log "not running (stale pid file); removing pid file"
    rm -f "$PID_FILE"
    cleanup_socket
    exit 0
  fi
  local cmdline=""
  if [[ -r "/proc/$pid/cmdline" ]]; then
    cmdline="$(tr '\0' ' ' < "/proc/$pid/cmdline" 2>/dev/null || true)"
  fi
  if [[ "$cmdline" != *piggy-room* ]]; then
    log "pid $pid is not piggy-room; refusing to signal it"
    exit 1
  fi
  log "stopping pid=$pid"
  kill "$pid" 2>/dev/null || true
  local i
  for ((i = 0; i < 100; i++)); do
    if ! kill -0 "$pid" 2>/dev/null; then
      rm -f "$PID_FILE"
      cleanup_socket
      log "stopped"
      exit 0
    fi
    sleep 0.1
  done
  log "pid $pid still alive after 10s; not forcing"
  exit 1
}

cmd_status() {
  if ! is_running; then
    log "stopped"
    exit 3
  fi
  local pid
  pid="$(read_pid)"
  local body
  if body="$(curl -fsS --max-time 2 "http://$HEALTH/health" 2>/dev/null)"; then
    log "running pid=$pid"
    echo "$body"
    if [[ "$body" == *'"status":"unhealthy"'* ]]; then
      exit 4
    fi
    exit 0
  fi
  log "running pid=$pid but health probe failed"
  exit 4
}

cmd_backup() {
  if [[ ! -f "$STATE_FILE" ]]; then
    log "no state file to back up: $STATE_FILE"
    exit 1
  fi
  mkdir -p "$BACKUP_DIR"
  local name="state-$(date '+%Y%m%d-%H%M%S')-$$-$RANDOM.json"
  local tmp="$BACKUP_DIR/.$name.tmp"
  local target="$BACKUP_DIR/$name"
  cp -p "$STATE_FILE" "$tmp"
  mv "$tmp" "$target"
  if command -v jq >/dev/null 2>&1; then
    if ! jq -e . "$target" >/dev/null 2>&1; then
      log "backup is not valid json: $target"
      exit 1
    fi
  fi
  log "backup written: $target"
  local old
  while IFS= read -r old; do
    [[ -n "$old" ]] && rm -f "$old"
  done < <(ls -1t "$BACKUP_DIR"/state-*.json 2>/dev/null | tail -n +$((BACKUP_KEEP + 1)))
}

main() {
  case "${1:-}" in
    start) cmd_start ;;
    stop) cmd_stop ;;
    status) cmd_status ;;
    backup) cmd_backup ;;
    -h | --help | help | "") usage; [[ -n "${1:-}" ]] || exit 2 ;;
    *)
      echo "room-serve: unknown command $1" >&2
      usage >&2
      exit 2
      ;;
  esac
}

main "$@"
