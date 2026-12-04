#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib.sh"

reset_save
start_panel "PIGGY_POMODORO_TEST_SECONDS=20 PIGGY_POMODORO_TEST_BREAK_SECONDS=20"
click_local 157 387
sleep 0.7
click_local 60 168
sleep 0.7
click_local 80 175
sleep 4
END1=$(json_get pig.pomodoroWorkEndsAtMs)
[ -n "$END1" ] || fail "work end not persisted"
pass "work end persisted"
kill_panel

start_panel "PIGGY_POMODORO_TEST_SECONDS=20 PIGGY_POMODORO_TEST_BREAK_SECONDS=20"
click_local 157 387
sleep 0.7
click_local 60 168
sleep 0.8
END2=$(json_get pig.pomodoroWorkEndsAtMs)
[ "$END1" = "$END2" ] || fail "work end changed after restart: $END1 != $END2"
pass "work resumed"
gnome-screenshot -f "$OUT/pomodoro-resume.png" 2>/dev/null || true
sleep 20
assert_json owner.coins 1271
assert_json pig.pomodoroDone 1
assert_json pig.happiness 76
REST=$(json_get pig.pomodoroRestEndsAtMs)
[ -n "$REST" ] || fail "rest end not persisted"
pass "full cycle +8/+6/done1"
kill_panel
