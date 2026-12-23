#!/usr/bin/env bash
# Sign an assembled dist/ locally. GitHub Releases are published by release.yml.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
version="$(scripts/version.sh)"
if [[ "$version" == *-* || "${VERSION:-$version}" != "$version" || "${TAG:-v$version}" != "v$version" ]]; then
    echo "Expected a stable VERSION and matching tag v$version" >&2
    exit 1
fi
cargo build --locked -p piggy-core --example sign-update-manifest --example verify-update-manifest
python3 scripts/release.py index --require-installer
exec scripts/check-release.sh "$ROOT/dist"
