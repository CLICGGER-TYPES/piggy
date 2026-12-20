#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.11"
# dependencies = ["fonttools>=4.58,<5"]
# ///
"""Regenerate the small SC Medium HUD font while retaining existing glyphs."""

from __future__ import annotations

import re
from pathlib import Path

from fontTools.subset import Options, Subsetter
from fontTools.ttLib import TTFont


REPO = Path(__file__).resolve().parents[1]
ASSETS = REPO / "apps/piggy-scene/assets"
OUTPUT = ASSETS / "NotoSansSC-subset.ttf"
SOURCE = Path("/usr/share/fonts/noto-cjk/NotoSansCJK-Medium.ttc")
FACE_INDEX = 2  # Noto Sans CJK SC Medium


def cmap(path: Path) -> set[int]:
    with TTFont(path) as font:
        return set().union(*(table.cmap.keys() for table in font["cmap"].tables if table.isUnicode()))


def text_literals(path: Path) -> list[str]:
    # The source files use ordinary quoted Rust strings for user-facing text.
    return re.findall(r'"((?:\\.|[^"\\])*)"', path.read_text(encoding="utf-8"))


def is_cjk(codepoint: int) -> bool:
    return (
        0x2E80 <= codepoint <= 0x2EFF
        or 0x2F00 <= codepoint <= 0x2FDF
        or 0x3000 <= codepoint <= 0x30FF
        or 0x31C0 <= codepoint <= 0x31EF
        or 0x3400 <= codepoint <= 0x4DBF
        or 0x4E00 <= codepoint <= 0x9FFF
        or 0xF900 <= codepoint <= 0xFAFF
        or 0xFE30 <= codepoint <= 0xFE4F
        or 0xFF00 <= codepoint <= 0xFFEF
    )


old_glyphs = cmap(OUTPUT)
layout = (REPO / "apps/piggy-scene/src/extension/layout.rs").read_text(encoding="utf-8")
room_names = re.findall(r'\b(?:title|aero_title):\s*"([^"]*)"', layout)
source_files = list((REPO / "apps/piggy-scene/src").rglob("*.rs"))
source_files.extend((REPO / "crates/piggy-core/src").rglob("*.rs"))
catalog_path = ASSETS / "furniture/catalog.json"
if catalog_path.is_file():
    source_files.append(catalog_path)
static_text = [literal for path in source_files for literal in text_literals(path)]
ui_cjk = {
    ord(character)
    for text in static_text
    for character in text
    if is_cjk(ord(character))
}

with TTFont(SOURCE, fontNumber=FACE_INDEX) as source:
    family = source["name"].getDebugName(1) or ""
    if "CJK SC" not in family or "Medium" not in family:
        raise SystemExit(f"unexpected TTC face {FACE_INDEX}: {family}")
    source_cmap = set().union(*(table.cmap.keys() for table in source["cmap"].tables if table.isUnicode()))
    missing = ui_cjk - source_cmap
    if missing:
        raise SystemExit(f"source SC Medium face lacks UI CJK codepoints: {sorted(missing)}")

    required = old_glyphs | ui_cjk
    options = Options()
    options.layout_features = ["*"]
    options.hinting = False
    subsetter = Subsetter(options=options)
    subsetter.populate(unicodes=required)
    subsetter.subset(source)
    source.save(OUTPUT)

result = cmap(OUTPUT)
missing = required - result
if missing:
    raise SystemExit(f"generated font lacks required codepoints: {sorted(missing)}")
missing_room_names = [name for name in room_names if not {ord(character) for character in name} <= result]
if missing_room_names:
    raise SystemExit(f"generated font lacks room names: {missing_room_names}")

with TTFont(OUTPUT) as result_font:
    names = result_font["name"]
    family = names.getDebugName(1)
    subfamily = names.getDebugName(2)
    print(
        f"family={family}; style={subfamily}; preserved={len(old_glyphs)}; "
        f"room_names={len(room_names)}; static_strings={len(static_text)}; "
        f"required={len(required)}; missing=0; bytes={OUTPUT.stat().st_size}"
    )
