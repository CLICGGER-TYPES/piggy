#!/usr/bin/env bash
# Assemble the M4.4 "play" release directory from already-built binaries.
#
# Required env:
#   PANEL_BIN, SCENE_BIN, ROOM_BIN, SCENE_ASSETS
#   PIGGY_RELEASE_KEY_HEX, PIGGY_RELEASE_PUBKEY_HEX
# Optional:
#   OUT_DIR (default ../../output/releases/v0.1.0-alpha-play-<short-sha>)
# No tag is created and nothing is pushed.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="$("$ROOT/scripts/version.sh")"
SHA="$(git -C "$ROOT" rev-parse --short HEAD)"
OUT_DIR="${OUT_DIR:-$ROOT/../output/releases/v${VERSION}-alpha-play-${SHA}}"
NAME="piggy-${VERSION}-linux-x86_64"
STAGE="$OUT_DIR/$NAME"
PANEL_BIN="${PANEL_BIN:?set PANEL_BIN}"
SCENE_BIN="${SCENE_BIN:?set SCENE_BIN}"
ROOM_BIN="${ROOM_BIN:?set ROOM_BIN}"
SCENE_ASSETS="${SCENE_ASSETS:?set SCENE_ASSETS}"
KEY_HEX="${PIGGY_RELEASE_KEY_HEX:?set PIGGY_RELEASE_KEY_HEX}"
PUBKEY_HEX="${PIGGY_RELEASE_PUBKEY_HEX:?set PIGGY_RELEASE_PUBKEY_HEX}"

rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR" "$STAGE/bin/assets"
install -m 0755 "$PANEL_BIN" "$STAGE/bin/piggy-panel"
ln -s piggy-panel "$STAGE/bin/piggy-gpui"
install -m 0755 "$SCENE_BIN" "$STAGE/bin/piggy-scene"
install -m 0755 "$ROOM_BIN" "$STAGE/bin/piggy-room"
cp "$SCENE_ASSETS"/* "$STAGE/bin/assets/"
install -m 0755 "$ROOT/scripts/check-linux-deps.sh" "$STAGE/bin/check-deps.sh"
cp "$ROOT/README.md" "$ROOT/LICENSE" "$ROOT/LICENSE-ASSETS.md" \
    "$ROOT/LICENSE-noto-emoji.txt" "$STAGE/" 2>/dev/null || true
cp "$ROOT/docs/play/PLAY-GUIDE.md" "$ROOT/docs/play/FEATURES.md" \
    "$ROOT/docs/play/KNOWN-LIMITS.md" "$STAGE/"
printf '%s\n' "$VERSION" > "$STAGE/VERSION"
{
    echo "version: $VERSION"
    echo "git: $SHA"
    echo "built_at: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
    echo "head: $(git -C "$ROOT" rev-parse HEAD)"
} > "$STAGE/BUILD-INFO.txt"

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
cat > "$STAGE/run.sh" <<'RUN'
#!/bin/sh
# One-click play: panel + desktop pig together, isolated save dir by default.
# Usage: ./run.sh [--no-scene|--scene-only] [args...]
set -e
DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
export PIGGY_SAVE_DIR="${PIGGY_SAVE_DIR:-$DIR/save-data}"
export PIGGY_PANEL_BIN="${PIGGY_PANEL_BIN:-$DIR/bin/piggy-panel}"
export PIGGY_SCENE_BIN="${PIGGY_SCENE_BIN:-$DIR/bin/piggy-scene}"
mkdir -p "$PIGGY_SAVE_DIR"
MODE=both
if [ "${1:-}" = "--no-scene" ]; then MODE=panel; shift;
elif [ "${1:-}" = "--scene-only" ]; then MODE=scene; shift; fi
for bin in "$PIGGY_PANEL_BIN" "$PIGGY_SCENE_BIN"; do
    if [ ! -x "$bin" ]; then
        echo "run.sh: missing executable: $bin" >&2
        echo "run.sh: expected layout: bin/piggy-panel (piggy-gpui) + bin/piggy-scene" >&2
        exit 1
    fi
done
check() {
    if ! "$DIR/bin/check-deps.sh" "$1"; then
        echo "run.sh: dependency check failed for $1 (see above)" >&2
        exit 1
    fi
}
SCENE_PID=""
cleanup() {
    if [ -n "$SCENE_PID" ]; then kill "$SCENE_PID" 2>/dev/null || true; fi
}
trap cleanup EXIT INT TERM
case "$MODE" in
  scene)
    check "$PIGGY_SCENE_BIN"
    echo "run.sh: starting scene only: $PIGGY_SCENE_BIN (save_dir=$PIGGY_SAVE_DIR)"
    exec "$PIGGY_SCENE_BIN" "$@"
    ;;
  panel)
    check "$PIGGY_PANEL_BIN"
    echo "run.sh: starting panel only: $PIGGY_PANEL_BIN (save_dir=$PIGGY_SAVE_DIR)"
    exec "$PIGGY_PANEL_BIN" "$@"
    ;;
  both)
    check "$PIGGY_SCENE_BIN"
    check "$PIGGY_PANEL_BIN"
    ( cd "$DIR/bin" && "$PIGGY_SCENE_BIN" ) >"$DIR/scene.log" 2>&1 &
    SCENE_PID=$!
    sleep 1
    if ! kill -0 "$SCENE_PID" 2>/dev/null; then
        echo "run.sh: piggy-scene failed to start; log:" >&2
        cat "$DIR/scene.log" >&2 || true
        exit 1
    fi
    echo "run.sh: scene pid=$SCENE_PID save_dir=$PIGGY_SAVE_DIR"
    echo "run.sh: starting panel: $PIGGY_PANEL_BIN (save_dir=$PIGGY_SAVE_DIR)"
    set +e
    "$PIGGY_PANEL_BIN" "$@"
    RC=$?
    set -e
    cleanup
    exit $RC
    ;;
esac
RUN
chmod +x "$STAGE/bin/run-panel.sh" "$STAGE/bin/run-scene.sh" "$STAGE/run.sh"

(
    cd "$STAGE"
    sha256sum bin/piggy-panel bin/piggy-scene bin/piggy-room bin/assets/* \
        PLAY-GUIDE.md FEATURES.md KNOWN-LIMITS.md > SHA256SUMS
)
tar -czf "$OUT_DIR/$NAME.tar.gz" -C "$OUT_DIR" "$NAME"

cp "$STAGE/bin/piggy-panel" "$OUT_DIR/piggy-panel"
chmod 0755 "$OUT_DIR/piggy-panel"
SIZE="$(stat -c '%s' "$OUT_DIR/piggy-panel")"
HASH="$(sha256sum "$OUT_DIR/piggy-panel" | cut -d' ' -f1)"
SIG="$(cd "$ROOT" && PIGGY_RELEASE_KEY_HEX="$KEY_HEX" \
    nice -n 15 ionice -c 3 env CARGO_BUILD_JOBS=4 cargo run -q -p piggy-core --example sign-update-manifest -- \
    "$VERSION" "$SIZE" "$HASH" stable "v$VERSION")"
cat > "$OUT_DIR/piggy.update.json" <<JSON
{
  "version": "$VERSION",
  "notes": "Piggy v$VERSION play package",
  "url": "/piggy-panel",
  "sha256": "$HASH",
  "size": $SIZE,
  "signature": "$SIG",
  "channel": "stable",
  "tag": "v$VERSION"
}
JSON
printf '%s\n' "$PUBKEY_HEX" > "$OUT_DIR/piggy.update.pub"
cp "$STAGE/BUILD-INFO.txt" "$OUT_DIR/BUILD-INFO.txt"
{
    echo "version: $VERSION"
    echo "git_short: $SHA"
    echo "git_head: $(git -C "$ROOT" rev-parse HEAD)"
    echo "built_at: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
    echo "package: $NAME.tar.gz"
} > "$OUT_DIR/VERSION"
cp "$ROOT/docs/play/PLAY-GUIDE.md" "$ROOT/docs/play/FEATURES.md" \
    "$ROOT/docs/play/KNOWN-LIMITS.md" "$OUT_DIR/"

(
    cd "$OUT_DIR"
    sha256sum "$(basename "$NAME.tar.gz")" piggy-panel piggy.update.json piggy.update.pub > SHA256SUMS
)
cat > "$OUT_DIR/RELEASE.md" <<MD
# Piggy v$VERSION play package

- version: $VERSION
- git: $SHA
- channel: stable
- package: $NAME.tar.gz
- update payload: piggy-panel (the piggy-gpui crate binary; bin/piggy-gpui is a symlink to it)
- manifest: piggy.update.json
- public key: piggy.update.pub

Try it: extract the tarball, then \`./run.sh\` (panel + desktop pig) or \`./run.sh --no-scene\`.
See PLAY-GUIDE.md (isolated save dir; do not point at your existing save).
MD

"$ROOT/scripts/check-release.sh" "$OUT_DIR"
echo "$OUT_DIR/$NAME.tar.gz"
