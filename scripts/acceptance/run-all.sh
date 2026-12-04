#!/usr/bin/env bash
# Full acceptance: headless CI subset always; X11 checks when an X environment and package/save/helpers are available.
set -euo pipefail
cd "$(dirname "$0")"
source ./lib.sh

./run-ci.sh

if ! x11_ready; then
    echo "[SKIP] X11 acceptance: $(skip_reason)"
    echo "Set DISPLAY, PIGGY_PKG, PIGGY_TEMPLATE, PIGGY_HELPERS to run the click-through checks."
    exit 0
fi

status=0
for script in notify.sh tray.sh autostart.sh avatar.sh pomodoro.sh update.sh; do
    echo "== $script =="
    if ! "./$script"; then
        status=1
    fi
done
exit "$status"
