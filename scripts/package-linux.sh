#!/usr/bin/env bash
# Uses the same three prebuilt release binaries as the CI workflow.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
echo "Packaging Linux v$("$ROOT/scripts/version.sh")"
exec python3 "$ROOT/scripts/release.py" linux-x86_64
