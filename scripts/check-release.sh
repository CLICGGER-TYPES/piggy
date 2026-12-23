#!/usr/bin/env bash
# Verify the signature and match every local artifact to its signed digest.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${1:-$ROOT/dist}"
"$ROOT/target/debug/examples/verify-update-manifest" latest.json "${PIGGY_RELEASE_PUBKEY_HEX:?set the trusted release public key}"
sha256sum --check --strict SHA256SUMS.txt
python3 - <<'PY'
import hashlib
import json
from pathlib import Path

entries = json.loads(Path("latest.json").read_bytes())["platforms"]
for item in [*entries.values(), entries["windows-x86_64"]["installer"]]:
    path = Path(item["url"].rsplit("/", 1)[-1])
    with path.open("rb") as stream:
        if path.stat().st_size != item["size"] or hashlib.file_digest(stream, "sha256").hexdigest() != item["sha256"]:
            raise SystemExit(f"Artifact mismatch: {path}")
PY
