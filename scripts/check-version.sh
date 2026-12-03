#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="$("$ROOT/scripts/version.sh")"
CARGO_VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)"
SCENE_VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/apps/piggy-scene/Cargo.toml" | head -1)"
if [ "$CARGO_VERSION" != "$VERSION" ]; then
    echo "piggy: Cargo.toml ($CARGO_VERSION) != VERSION ($VERSION)" >&2
    exit 1
fi
if [ "$SCENE_VERSION" != "$VERSION" ]; then
    echo "piggy: piggy-scene/Cargo.toml ($SCENE_VERSION) != VERSION ($VERSION)" >&2
    exit 1
fi
for manifest in "$ROOT/apps/piggy-gpui/Cargo.toml" "$ROOT/crates/piggy-core/Cargo.toml"; do
    if ! grep -q '^version\.workspace = true$' "$manifest"; then
        echo "piggy: $manifest 未继承 workspace 版本" >&2
        exit 1
    fi
done
for script in "$ROOT/scripts/package-linux.sh" "$ROOT/scripts/release-stable.sh"; do
    if ! grep -q 'scripts/version.sh' "$script"; then
        echo "piggy: $script 未读取 scripts/version.sh" >&2
        exit 1
    fi
done
echo "piggy: version consistent: $VERSION"
