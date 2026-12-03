#!/usr/bin/env bash
# Assemble a Linux release tarball from already-built panel/scene binaries.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)"
PANEL_BIN="${PANEL_BIN:-$ROOT/target/release/piggy-gpui}"
SCENE_BIN="${SCENE_BIN:-$ROOT/apps/piggy-scene/target/release/piggy-scene}"
SCENE_ASSETS="${SCENE_ASSETS:-$ROOT/apps/piggy-scene/assets}"
OUT_DIR="${OUT_DIR:-$ROOT/dist}"
NAME="piggy-${VERSION}-linux-x86_64"
STAGE="$OUT_DIR/$NAME"

rm -rf "$STAGE"
mkdir -p "$STAGE/bin/assets"
install -m 0755 "$PANEL_BIN" "$STAGE/bin/piggy-panel"
install -m 0755 "$SCENE_BIN" "$STAGE/bin/piggy-scene"
cp "$SCENE_ASSETS"/* "$STAGE/bin/assets/"
cp "$ROOT/README.md" "$ROOT/LICENSE" "$ROOT/LICENSE-ASSETS.md" \
    "$ROOT/LICENSE-noto-emoji.txt" "$STAGE/"
printf '%s\n' "$VERSION" > "$STAGE/VERSION"

cat > "$STAGE/bin/run-panel.sh" <<'RUN'
#!/bin/sh
exec "$(dirname "$0")/piggy-panel" "$@"
RUN
cat > "$STAGE/bin/run-scene.sh" <<'RUN'
#!/bin/sh
cd "$(dirname "$0")" || exit 1
exec ./piggy-scene "$@"
RUN
chmod +x "$STAGE/bin/run-panel.sh" "$STAGE/bin/run-scene.sh"

(
  cd "$STAGE"
  sha256sum bin/piggy-panel bin/piggy-scene bin/assets/* > SHA256SUMS
)
tar -czf "$OUT_DIR/$NAME.tar.gz" -C "$OUT_DIR" "$NAME"
sha256sum "$OUT_DIR/$NAME.tar.gz"
