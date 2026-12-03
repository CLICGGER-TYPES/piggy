#!/usr/bin/env bash
# Print the single source of truth for the Piggy version.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION_FILE="$ROOT/VERSION"
if [ ! -f "$VERSION_FILE" ]; then
    echo "piggy: 找不到版本文件 $VERSION_FILE" >&2
    exit 1
fi
VERSION="$(tr -d '[:space:]' < "$VERSION_FILE")"
if [ -z "$VERSION" ]; then
    echo "piggy: 版本文件为空 $VERSION_FILE" >&2
    exit 1
fi
printf '%s\n' "$VERSION"
