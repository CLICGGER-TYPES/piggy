#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib.sh"

reset_save
start_panel "PIGGY_AVATAR_TEST_PATH=/home/z/avatar-accept.png"
click_local 71 244
sleep 0.8
click_local 163 49
sleep 0.8
assert_json pig.avatarKind emoji
click_local 250 49
sleep 1.2
assert_json pig.avatarKind image
ls "$WORK"/avatar-*.png >/dev/null 2>&1 || fail "avatar file missing"
pass "avatar local crop"
gnome-screenshot -f "$OUT/avatar.png" 2>/dev/null || true
kill_panel

start_panel "PIGGY_AVATAR_TEST_PATH=/home/z/avatar-bad.txt"
click_local 71 244
sleep 0.8
click_local 250 49
sleep 1
assert_json pig.avatarKind image
pass "avatar bad file rejected"
gnome-screenshot -f "$OUT/avatar-bad.png" 2>/dev/null || true
kill_panel
