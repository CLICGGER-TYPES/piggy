#!/usr/bin/env bash
# Verify a local stable release directory without publishing it.
set -euo pipefail
DIR=${1:?usage: check-release.sh <release-dir>}
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIR="$(cd "$DIR" && pwd)"
for file in SHA256SUMS RELEASE.md piggy.update.json piggy.update.pub piggy-panel; do
    [ -f "$DIR/$file" ] || { echo "missing $file" >&2; exit 1; }
done
(cd "$DIR" && sha256sum -c SHA256SUMS)

VERSION=$(python3 - "$DIR/piggy.update.json" <<'PY'
import json,sys
j=json.load(open(sys.argv[1]))
print(j["version"])
PY
)
TAG=$(python3 - "$DIR/piggy.update.json" <<'PY'
import json,sys
j=json.load(open(sys.argv[1]))
print(j.get("tag",""))
PY
)
[ "$TAG" = "v$VERSION" ] || { echo "tag $TAG does not match version $VERSION" >&2; exit 1; }
TARBALL="$DIR/piggy-$VERSION-linux-x86_64.tar.gz"
[ -f "$TARBALL" ] || { echo "missing $TARBALL" >&2; exit 1; }

python3 - "$DIR" "$VERSION" <<'PY'
import hashlib,json,os,sys
d,version=sys.argv[1],sys.argv[2]
j=json.load(open(os.path.join(d,"piggy.update.json")))
p=os.path.join(d,"piggy-panel")
h=hashlib.sha256(open(p,"rb").read()).hexdigest()
s=os.path.getsize(p)
assert j["sha256"]==h, f"manifest sha {j['sha256']} != {h}"
assert j["size"]==s, f"manifest size {j['size']} != {s}"
assert j.get("channel")=="stable", j.get("channel")
assert j.get("tag")==f"v{version}", j.get("tag")
assert j.get("version")==version, j.get("version")
print("manifest payload matches")
PY

TMP=$(mktemp -d "${TMPDIR:-/tmp}/piggy-release.XXXXXX")
trap 'rm -rf "$TMP"' EXIT
tar -xzf "$TARBALL" -C "$TMP"
STAGE="$TMP/piggy-$VERSION-linux-x86_64"
[ -f "$STAGE/VERSION" ] || { echo "tarball missing VERSION" >&2; exit 1; }
[ "$(cat "$STAGE/VERSION")" = "$VERSION" ] || { echo "tarball VERSION mismatch" >&2; exit 1; }
(cd "$STAGE" && sha256sum -c SHA256SUMS)
PACKED_SHA=$(sha256sum "$STAGE/bin/piggy-panel" | cut -d' ' -f1)
PAYLOAD_SHA=$(sha256sum "$DIR/piggy-panel" | cut -d' ' -f1)
[ "$PACKED_SHA" = "$PAYLOAD_SHA" ] || { echo "packed panel != update payload" >&2; exit 1; }

(
    cd "$ROOT"
    cargo run -q -p piggy-core --example verify-update-manifest -- \
        "$DIR/piggy.update.json" "$DIR/piggy.update.pub" >/dev/null
)
echo "OK release $TAG $(sha256sum "$TARBALL" | cut -d' ' -f1)"
