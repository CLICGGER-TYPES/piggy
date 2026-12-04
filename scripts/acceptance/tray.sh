#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib.sh"

reset_save
start_panel
ITEM=$(gdbus call --session --dest org.kde.StatusNotifierWatcher --object-path /StatusNotifierWatcher --method org.freedesktop.DBus.Properties.Get org.kde.StatusNotifierWatcher RegisteredStatusNotifierItems 2>/dev/null | grep -o 'org.kde.StatusNotifierItem-[0-9]*-1' | head -1)
[ -n "$ITEM" ] || fail "StatusNotifierItem not found"
TOOLTIP=$(gdbus call --session --dest "$ITEM" --object-path /StatusNotifierItem --method org.freedesktop.DBus.Properties.Get org.kde.StatusNotifierItem ToolTip 2>/dev/null)
echo "$TOOLTIP" | grep -q '今天完成' || fail "tooltip missing today count"
pass "tooltip: $(echo "$TOOLTIP" | sed 's/.*Piggy., //')"

ID=$(panel_id)
gdbus call --session --dest "$ITEM" --object-path /MenuBar --method com.canonical.dbusmenu.Event 2 clicked "<int32 0>" 0 >/dev/null
sleep 1
read -r W H < <(xwininfo -id "$ID" | awk '/Width/{w=$2}/Height/{h=$2}END{print w, h}')
[ "$W" = 1 ] && [ "$H" = 1 ] || fail "hide geometry ${W}x${H}, expected 1x1"
pass "hide 1x1"

gdbus call --session --dest "$ITEM" --object-path /MenuBar --method com.canonical.dbusmenu.Event 1 clicked "<int32 0>" 0 >/dev/null
sleep 1
read -r W H < <(xwininfo -id "$ID" | awk '/Width/{w=$2}/Height/{h=$2}END{print w, h}')
[ "$W" = 292 ] || fail "show width $W, expected 292"
pass "show ${W}x${H}"

gdbus call --session --dest "$ITEM" --object-path /MenuBar --method com.canonical.dbusmenu.Event 4 clicked "<int32 0>" 0 >/dev/null
sleep 1
[ -z "$(panel_pid)" ] || fail "panel still running after quit"
pass "quit"
