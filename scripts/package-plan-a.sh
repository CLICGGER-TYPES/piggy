#!/usr/bin/env bash
# Assemble a local preview from previously verified release binaries.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
sha="$(git -C "$root" rev-parse --short HEAD)"
out="${1:-$root/../output/releases/plan-a-preview-$sha}"
piggy="${PIGGY_BIN:-$root/target/release/piggy}"
scene="${PIGGY_SCENE_BIN:-$root/apps/piggy-scene/target/release/piggy-scene}"
room="${PIGGY_ROOM_BIN:-$root/target/release/piggy-room}"

for binary in "$piggy" "$scene" "$room"; do
    if [[ ! -f "$binary" || ! -x "$binary" ]]; then
        echo "Missing release binary: $binary" >&2
        exit 1
    fi
done

mkdir -p "$(dirname "$out")"
mkdir "$out"
mkdir "$out/libexec" "$out/save-data"
install -m 0755 "$piggy" "$out/piggy"
install -m 0755 "$scene" "$out/libexec/piggy-scene"
install -m 0755 "$room" "$out/libexec/piggy-room"
install -m 0644 "$root/docs/plan-a/PLAY-GUIDE.md" "$out/PLAY-GUIDE.md"
install -m 0644 "$root/LICENSE" "$root/LICENSE-ASSETS.md" "$root/LICENSE-noto-emoji.txt" "$out/libexec/"
install -m 0644 "$root/apps/piggy-scene/assets/NotoSansSC-subset-LICENSE.txt" "$out/libexec/"
install -m 0644 "$root/vendor/gpui/LICENSE-APACHE" "$out/libexec/LICENSE-GPUI-APACHE.txt"
echo "$out"
