#!/usr/bin/env bash
# Structural gate: no source file may exceed 800 lines unless explicitly
# whitelisted while it is being split.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LIMIT=800
WHITELIST=(
    "apps/piggy-gpui/src/main.rs"                 # 拆分中
    "crates/piggy-core/src/fishing.rs"            # 遗留
    "crates/piggy-core/src/items.rs"              # 遗留
    "crates/piggy-core/src/dex_catalog.rs"        # 遗留
    "crates/piggy-core/src/travel.rs"             # 遗留
    "crates/piggy-core/src/update.rs"             # 遗留
)
is_whitelisted() {
    local file=$1
    for allowed in "${WHITELIST[@]}"; do
        [ "$allowed" = "$file" ] && return 0
    done
    return 1
}
fail=0
while IFS= read -r path; do
    rel=${path#"$ROOT/"}
    lines=$(wc -l < "$path")
    if [ "$lines" -le "$LIMIT" ]; then
        continue
    fi
    if is_whitelisted "$rel"; then
        echo "whitelisted: $rel ($lines lines, 拆分中)"
    else
        echo "FAIL: $rel has $lines lines (> $LIMIT)" >&2
        fail=1
    fi
done < <(find "$ROOT/apps/piggy-gpui/src" "$ROOT"/crates/*/src -type f -name '*.rs' | sort)
if [ "$fail" -ne 0 ]; then
    echo "structure gate failed: split the file or add a documented whitelist entry" >&2
    exit 1
fi
echo "structure gate: ok (limit $LIMIT lines)"
