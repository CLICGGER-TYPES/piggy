#!/usr/bin/env bash
# Publish a stable Piggy update channel locally.
#
# Required env:
#   PANEL_BIN=/path/to/piggy-gpui
#   SCENE_BIN=/path/to/piggy-scene
#   SCENE_ASSETS=/path/to/assets
#   PIGGY_RELEASE_KEY_HEX=<64 hex chars>
#   PIGGY_RELEASE_PUBKEY_HEX=<64 hex chars>
#
# Optional:
#   VERSION=0.1.1 (default: repository VERSION file; must match it)
#   TAG=v0.1.1 (default v$VERSION)
#   STABLE_DIR=... (default ../../output/releases/$TAG)
#   PIGGY_RELEASE_URL_BASE=... (default STABLE_DIR)
#   PIGGY_RELEASE_UPLOAD_DIR=... (copy publish files here)
#   PIGGY_CREATE_TAG=0 (default 1, local tag only; never pushed)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SOURCE_VERSION="$("$ROOT/scripts/version.sh")"
VERSION="${VERSION:-$SOURCE_VERSION}"
if [ "$VERSION" != "$SOURCE_VERSION" ]; then
    echo "piggy: VERSION=$VERSION 与 $ROOT/VERSION ($SOURCE_VERSION) 不一致" >&2
    exit 1
fi
TAG="${TAG:-v$VERSION}"
CHANNEL=stable
PANEL_BIN="${PANEL_BIN:?set PANEL_BIN}"
SCENE_BIN="${SCENE_BIN:?set SCENE_BIN}"
SCENE_ASSETS="${SCENE_ASSETS:?set SCENE_ASSETS}"
KEY_HEX="${PIGGY_RELEASE_KEY_HEX:?set PIGGY_RELEASE_KEY_HEX}"
PUBKEY_HEX="${PIGGY_RELEASE_PUBKEY_HEX:?set PIGGY_RELEASE_PUBKEY_HEX}"
STABLE_DIR="${STABLE_DIR:-$ROOT/../output/releases/$TAG}"
URL_BASE="${PIGGY_RELEASE_URL_BASE:-$STABLE_DIR}"
NAME="piggy-$VERSION-linux-x86_64"

mkdir -p "$STABLE_DIR"
PANEL_BIN="$PANEL_BIN" \
SCENE_BIN="$SCENE_BIN" \
SCENE_ASSETS="$SCENE_ASSETS" \
OUT_DIR="$STABLE_DIR" \
    "$ROOT/scripts/package-linux.sh" >/dev/null

STAGE="$STABLE_DIR/$NAME"
TARBALL="$STABLE_DIR/$NAME.tar.gz"
PAYLOAD="$STABLE_DIR/piggy-panel"
cp "$STAGE/bin/piggy-panel" "$PAYLOAD"
chmod 0755 "$PAYLOAD"

SIZE="$(stat -c '%s' "$PAYLOAD")"
SHA="$(sha256sum "$PAYLOAD" | cut -d' ' -f1)"
SIG="$(cd "$ROOT" && PIGGY_RELEASE_KEY_HEX="$KEY_HEX" \
    cargo run -q -p piggy-core --example sign-update-manifest -- \
    "$VERSION" "$SIZE" "$SHA" "$CHANNEL" "$TAG")"

URL="${URL_BASE%/}/piggy-panel"
cat > "$STABLE_DIR/piggy.update.json" <<JSON
{
  "version": "$VERSION",
  "notes": "Piggy $TAG stable release",
  "url": "$URL",
  "sha256": "$SHA",
  "size": $SIZE,
  "signature": "$SIG",
  "channel": "$CHANNEL",
  "tag": "$TAG"
}
JSON
printf '%s\n' "$PUBKEY_HEX" > "$STABLE_DIR/piggy.update.pub"

(
    cd "$STABLE_DIR"
    sha256sum "$(basename "$TARBALL")" "piggy-panel" piggy.update.json piggy.update.pub > SHA256SUMS
)
cat > "$STABLE_DIR/RELEASE.md" <<MD
# Piggy $TAG

- version: $VERSION
- channel: $CHANNEL
- package: $NAME.tar.gz
- update payload: piggy-panel
- manifest: piggy.update.json
- public key: piggy.update.pub

Update URL: $URL
MD

"$ROOT/scripts/check-release.sh" "$STABLE_DIR" >/dev/null

rm -rf "$STAGE"

if [ "${PIGGY_CREATE_TAG:-1}" = "1" ]; then
    if git -C "$ROOT" rev-parse -q --verify "refs/tags/$TAG" >/dev/null; then
        tagged="$(git -C "$ROOT" rev-parse "$TAG^{}")"
        head="$(git -C "$ROOT" rev-parse HEAD)"
        if [ "$tagged" != "$head" ]; then
            echo "piggy: local tag $TAG points at $tagged, HEAD is $head" >&2
            exit 1
        fi
        echo "local tag $TAG already exists at HEAD" >&2
    else
        git -C "$ROOT" tag -a "$TAG" -m "piggy $TAG stable" HEAD
        echo "created local tag $TAG (not pushed)" >&2
    fi
fi

if [ -n "${PIGGY_RELEASE_UPLOAD_DIR:-}" ]; then
    mkdir -p "$PIGGY_RELEASE_UPLOAD_DIR"
    cp "$TARBALL" "$STABLE_DIR/piggy-panel" "$STABLE_DIR/piggy.update.json" \
        "$STABLE_DIR/piggy.update.pub" "$STABLE_DIR/SHA256SUMS" \
        "$STABLE_DIR/RELEASE.md" "$PIGGY_RELEASE_UPLOAD_DIR"/
    echo "uploaded release files to $PIGGY_RELEASE_UPLOAD_DIR" >&2
fi

echo "$STABLE_DIR/piggy.update.json"
