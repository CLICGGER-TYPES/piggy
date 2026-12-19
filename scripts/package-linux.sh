#!/usr/bin/env bash
# Assemble a Linux release tarball from already-built panel/scene binaries.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="$("$ROOT/scripts/version.sh")"
PANEL_BIN="${PANEL_BIN:-$ROOT/target/release/piggy-gpui}"
SCENE_BIN="${SCENE_BIN:-$ROOT/apps/piggy-scene/target/release/piggy-scene}"
SCENE_ASSETS="${SCENE_ASSETS:-$ROOT/apps/piggy-scene/assets}"
OUT_DIR="${OUT_DIR:-$ROOT/dist}"
NAME="piggy-${VERSION}-linux-x86_64"
STAGE="$OUT_DIR/$NAME"

if [[ -d "$STAGE" ]]; then
  python3 -c 'import shutil, sys; shutil.rmtree(sys.argv[1])' "$STAGE"
fi
mkdir -p "$STAGE/bin/assets"
install -m 0755 "$PANEL_BIN" "$STAGE/bin/piggy-panel"
install -m 0755 "$SCENE_BIN" "$STAGE/bin/piggy-scene"
cp "$SCENE_ASSETS"/* "$STAGE/bin/assets/"
cp -R "$ROOT/assets/wardrobe" "$STAGE/bin/assets/wardrobe"
cp -R "$ROOT/assets/extensions" "$STAGE/bin/assets/extensions"
install -m 0755 "$ROOT/scripts/check-linux-deps.sh" "$STAGE/bin/check-deps.sh"
cp "$ROOT/README.md" "$ROOT/LICENSE" "$ROOT/LICENSE-ASSETS.md" \
    "$ROOT/LICENSE-noto-emoji.txt" "$ROOT/crates/piggy-ui/assets/LICENSE-NOTO-COLOR-EMOJI" "$STAGE/"
printf '%s\n' "$VERSION" > "$STAGE/VERSION"

cat > "$STAGE/bin/run-panel.sh" <<'RUN'
#!/bin/sh
DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
"$DIR/check-deps.sh" "$DIR/piggy-panel" || exit 1
exec "$DIR/piggy-panel" "$@"
RUN
cat > "$STAGE/bin/run-scene.sh" <<'RUN'
#!/bin/sh
DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
"$DIR/check-deps.sh" "$DIR/piggy-scene" || exit 1
cd "$DIR" || exit 1
exec ./piggy-scene "$@"
RUN
chmod +x "$STAGE/bin/run-panel.sh" "$STAGE/bin/run-scene.sh"

(
  cd "$STAGE"
  find bin/piggy-panel bin/piggy-scene bin/assets -type f -print0 | sort -z | xargs -0 sha256sum > SHA256SUMS
)
tar -czf "$OUT_DIR/$NAME.tar.gz" -C "$OUT_DIR" "$NAME"
sha256sum "$OUT_DIR/$NAME.tar.gz"
