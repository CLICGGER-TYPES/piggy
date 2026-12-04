#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib.sh"

reset_save
start_panel "PIGGY_UPDATE_MANIFEST=/home/z/piggy-regression-m189/stable-channel/v0.1.1/piggy.update.json PIGGY_UPDATE_PUBKEY_FILE=/home/z/piggy-regression-m189/stable-channel/v0.1.1/piggy.update.pub"
open_settings
scroll -30
sleep 0.8
gnome-screenshot -f "$OUT/update.png" 2>/dev/null || true
[ -f "$OUT/update.png" ] || fail "update screenshot failed"
pass "update check screenshot (manual text assert)"
kill_panel
