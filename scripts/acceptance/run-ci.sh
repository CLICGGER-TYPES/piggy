#!/usr/bin/env bash
# Headless acceptance subset: pure state/parser/component tests that do not need X/Wayland.
set -euo pipefail
cd "$(dirname "$0")/../.."

fail() {
    echo "FAIL: $*" >&2
    exit 1
}

run_tests() {
    local label=$1
    shift
    echo "== $label =="
    local out
    out=$(cargo test --quiet "$@" 2>&1) || { echo "$out"; fail "$label"; }
    echo "$out" | grep -Eq 'test result: ok\. [1-9][0-9]* passed' || { echo "$out"; fail "$label: no tests ran"; }
    echo "PASS: $label"
}

for script in scripts/acceptance/*.sh; do
    bash -n "$script" || fail "syntax: $script"
done
sh -n scripts/check-linux-deps.sh || fail "syntax: scripts/check-linux-deps.sh"
bash -n scripts/check-release.sh scripts/release-stable.sh scripts/package-linux.sh || fail "syntax: release scripts"
echo "PASS: shell syntax"

run_tests "platform abstraction" -p piggy-gpui platform::tests
run_tests "log rotation" -p piggy-gpui log_rotate
run_tests "notify quiet parser/validation" -p piggy-gpui notify::tests
run_tests "autostart desktop entry" -p piggy-gpui autostart::tests
run_tests "avatar crop/format/cleanup" -p piggy-gpui pages::avatar::tests
run_tests "pomodoro reward/state/persistence" -p piggy-gpui pomodoro
run_tests "update manifest/signature/rollback state" -p piggy-core update::tests

echo "CI ACCEPTANCE PASSED"
