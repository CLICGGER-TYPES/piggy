#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib.sh"

reset_save
python3 - "$WORK/piggy.save.json" <<'PY'
import json, sys
p = sys.argv[1]; d = json.load(open(p))
d['pig'].update({'satiety': 19, 'notifyQuiet': '12:00-12:01'})
json.dump(d, open(p, 'w'), ensure_ascii=False, indent=2)
PY
rm -f "$WORK/piggy.notify.log" "$WORK/piggy.notify-state.json"
start_panel "PIGGY_NOTIFY_TEST_HOUR=12"
sleep 2
grep -q 'event=hungry outcome=quiet minute=720' "$WORK/piggy.notify.log" || fail "quiet notification not logged"
pass "quiet 12:00-12:01 minute=720"
kill_panel

python3 - "$WORK/piggy.save.json" <<'PY'
import json, sys
p = sys.argv[1]; d = json.load(open(p))
d['pig']['notifyQuiet'] = '13:00-13:01'
json.dump(d, open(p, 'w'), ensure_ascii=False, indent=2)
PY
rm -f "$WORK/piggy.notify.log" "$WORK/piggy.notify-state.json"
start_panel "PIGGY_NOTIFY_TEST_HOUR=12"
sleep 2
grep -Eq 'event=hungry outcome=(sent|fallback)' "$WORK/piggy.notify.log" || fail "sent notification not logged"
pass "outside quiet window -> sent/fallback"
kill_panel
