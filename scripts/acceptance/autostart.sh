#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib.sh"

AUTOSTART="$HOME/.config/autostart/piggy-panel.desktop"
BAK="$AUTOSTART.manual-bak"
[ -f "$AUTOSTART" ] && mv "$AUTOSTART" "$BAK"
trap '[ -f "$BAK" ] && mv "$BAK" "$AUTOSTART"' EXIT

reset_save
start_panel
open_settings
click_local 234 355
sleep 1
[ -f "$AUTOSTART" ] || fail "autostart file not created"
grep -q 'X-GNOME-Autostart-enabled=true' "$AUTOSTART" || fail "autostart file missing enabled flag"
pass "autostart write"
kill_panel

start_panel
open_settings
click_local 234 355
sleep 1
[ ! -f "$AUTOSTART" ] || fail "autostart file not removed"
pass "autostart remove"
kill_panel
