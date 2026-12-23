#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib.sh"

export PIGGY_UPDATE_MANIFEST="${PIGGY_UPDATE_MANIFEST:-$SCRIPT_DIR/../../dist/latest.json}"
export PIGGY_UPDATE_PUBKEY="${PIGGY_RELEASE_PUBKEY_HEX:-${PIGGY_UPDATE_PUBKEY:-}}"
reset_save
start_panel
open_settings
scroll -30
sleep 0.8
gnome-screenshot -f "$OUT/update.png" 2>/dev/null || true
[ -f "$OUT/update.png" ] || fail "update screenshot failed"
pass "update check screenshot (manual text assert)"
kill_panel
