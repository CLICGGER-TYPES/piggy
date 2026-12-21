#!/usr/bin/env python3
"""Publish the built CC0 furniture library into piggy-scene and QA sheets.

Reads the report emitted by build_cc0.py, rebuilds the 402-item library,
copies the GLBs/thumbs, writes catalog.json + per-series meta files, and
renders the Chinese-labelled contact sheets outside the repository.
"""
from __future__ import annotations

import argparse
import json
import shutil
from collections import Counter, defaultdict
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
import cc0_manifest as manifest  # noqa: E402

FONT_PATH = "/usr/share/fonts/noto-cjk/NotoSansCJK-Medium.ttc"
FONT_INDEX = 2
SERIES_ORDER = [
    "cozy_home",
    "pastel_living",
    "bistro_kitchen",
    "sweet_bakery",
    "garden_flora",
    "autumn_lantern",
    "winter_festival",
    "cozy_market",
    "storybook_study",
    "spa_bath",
    "retro_den",
]
CATEGORY_PRICE = {
    "seating": 480,
    "table": 420,
    "storage": 560,
    "lighting": 260,
    "plants": 180,
    "wall": 220,
    "decor": 120,
}
SOURCE_LINES = {
    "kaykit_furniture": "KayKit Furniture Bits 1.0 · Kay Lousberg · CC0 1.0",
    "kaykit_restaurant": "KayKit Restaurant Bits 1.0 · Kay Lousberg · CC0 1.0",
    "kaykit_halloween": "KayKit Halloween Bits 1.0 · Kay Lousberg · CC0 1.0",
    "kaykit_dungeon": "KayKit Dungeon Remastered 1.0 · Kay Lousberg · CC0 1.0",
    "kenney_furniture": "Kenney Furniture Kit 2.0 · Kenney.nl · CC0 1.0",
    "kenney_food": "Kenney Food Kit 2.0 · Kenney.nl · CC0 1.0",
    "kenney_nature": "Kenney Nature Kit 2.1 · Kenney.nl · CC0 1.0",
    "kenney_holiday": "Kenney Holiday Kit 2.0 · Kenney.nl · CC0 1.0",
    "kenney_market": "Kenney Mini Market 2.1 · Kenney.nl · CC0 1.0",
    "kenney_town": "Kenney Fantasy Town Kit 2.0 · Kenney.nl · CC0 1.0",
}


def parse_args():
    parser = argparse.ArgumentParser()
    parser.add_argument("--build-root", required=True)
    parser.add_argument("--report", required=True)
    parser.add_argument("--repo", required=True)
    parser.add_argument("--qa-dir", required=True)
    return parser.parse_args()


def make_entry(record):
    series_label = manifest.SERIES[record["series"]][0]
    entry = {
        "id": record["id"],
        "name": record["name"],
        "category": record["category"],
        "series": record["series"],
        "series_label": series_label,
        "mount": record["mount"],
        "model": record["model"],
        "thumb": record["thumb"],
        # Catalog size is [width, depth, height]; GLB bounds are X/Y-up/Z.
        "size": [
            round(record["size"][0], 3),
            round(record["size"][2], 3),
            round(record["size"][1], 3),
        ],
    }
    if record.get("support"):
        entry["support_top_y"] = round(record["size"][1], 3)
    entry["price"] = CATEGORY_PRICE[record["category"]]
    entry["interact"] = record["interact"]
    return entry


def load_font(size):
    return ImageFont.truetype(FONT_PATH, size, index=FONT_INDEX)


def render_sheet(series, entries, build_root, out_path):
    cols = 6
    cell_w, cell_h = 184, 188
    thumb_size = 122
    margin = 26
    header_h = 78
    rows = (len(entries) + cols - 1) // cols
    width = margin * 2 + cols * cell_w
    height = header_h + rows * cell_h + margin
    image = Image.new("RGB", (width, height), (255, 249, 240))
    draw = ImageDraw.Draw(image)
    # Soft cream band at the top.
    draw.rectangle([0, 0, width, header_h], fill=(255, 244, 228))
    title_font = load_font(30)
    sub_font = load_font(16)
    label_font = load_font(15)
    title = manifest.SERIES[series][0]
    draw.text((margin, 16), title, font=title_font, fill=(78, 59, 43))
    draw.text(
        (margin + 4, 52),
        f"{manifest.SERIES[series][1]}系列 · {len(entries)} 件 · CC0 1.0 精选家具",
        font=sub_font,
        fill=(140, 119, 98),
    )
    card_fill = (255, 252, 245)
    card_edge = (232, 219, 198)
    for index, entry in enumerate(entries):
        col = index % cols
        row = index // cols
        x = margin + col * cell_w
        y = header_h + row * cell_h
        card = [x + 5, y + 3, x + cell_w - 5, y + cell_h - 12]
        draw.rounded_rectangle(card, radius=16, fill=card_fill, outline=card_edge, width=2)
        plate = [x + 11, y + 10, x + cell_w - 11, y + 140]
        draw.rounded_rectangle(plate, radius=14, fill=(241, 231, 214))
        thumb = Image.open(build_root / entry["thumb"]).convert("RGBA")
        thumb.thumbnail((thumb_size, thumb_size), Image.LANCZOS)
        tx = x + (cell_w - thumb.width) // 2
        ty = y + 10 + (130 - thumb.height) // 2
        image.paste(thumb, (tx, ty), thumb)
        label = entry["name"]
        box = draw.textbbox((0, 0), label, font=label_font)
        tw = box[2] - box[0]
        draw.text(
            (x + (cell_w - tw) // 2, y + cell_h - 44),
            label,
            font=label_font,
            fill=(78, 59, 43),
        )
    image.save(out_path, optimize=True)


def main():
    args = parse_args()
    build_root = Path(args.build_root)
    repo = Path(args.repo)
    qa_dir = Path(args.qa_dir)
    qa_dir.mkdir(parents=True, exist_ok=True)
    records = json.loads(Path(args.report).read_text(encoding="utf-8"))
    assert len(records) == sum(1 for _ in manifest.all_items()), "manifest/report mismatch"
    by_id = {record["id"]: record for record in records}
    assert len(by_id) == len(records)
    catalog = []
    grouped = defaultdict(list)
    for series in SERIES_ORDER:
        for _, item in manifest.all_items():
            if _ != series:
                continue
            entry = make_entry(by_id[f"{series}_{item['slug']}"])
            catalog.append(entry)
            grouped[series].append(entry)
    assert "bench_decorated" not in json.dumps(catalog)
    for entry in catalog:
        assert 2 <= len(entry["name"]) <= 5, entry
        assert all("\u4e00" <= ch <= "\u9fff" for ch in entry["name"]), entry
        assert entry["name"].isascii() is False
        assert not any(ch.isdigit() or ch.isascii() for ch in entry["name"])

    furniture_root = repo / "apps/piggy-scene/assets/furniture"
    for sub in ("models", "thumbs", "meta"):
        target = furniture_root / sub
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)
    for record in records:
        src_model = build_root / record["model"]
        src_thumb = build_root / record["thumb"]
        dst_model = furniture_root / record["model"].removeprefix("furniture/")
        dst_thumb = furniture_root / record["thumb"].removeprefix("furniture/")
        dst_model.parent.mkdir(parents=True, exist_ok=True)
        dst_thumb.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(src_model, dst_model)
        shutil.copyfile(src_thumb, dst_thumb)

    (furniture_root / "catalog.json").write_text(
        json.dumps(catalog, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    for series in SERIES_ORDER:
        entries = grouped[series]
        sources = []
        packs = []
        for _, item in manifest.all_items():
            if _ != series:
                continue
            pack = item["pack"]
            if pack not in packs:
                packs.append(pack)
        for pack in packs:
            info = manifest.PACKS[pack]
            sources.append(
                {
                    "pack": pack,
                    "author": info["author"],
                    "source": info["source"],
                    "license": "CC0 1.0 Universal",
                }
            )
        meta = {
            "pack": series,
            "series_label": manifest.SERIES[series][0],
            "short_label": manifest.SERIES[series][1],
            "sources": sources,
            "stats": {
                "count": len(entries),
                "triangles": sum(by_id[e["id"]]["tris"] for e in entries),
                "glb_bytes": sum(by_id[e["id"]]["model_bytes"] for e in entries),
                "thumb_bytes": sum(by_id[e["id"]]["thumb_bytes"] for e in entries),
            },
            "items": entries,
        }
        (furniture_root / "meta" / f"{series}.json").write_text(
            json.dumps(meta, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
        )
        render_sheet(series, entries, build_root, qa_dir / f"sheet_{series}.png")

    counts = Counter(entry["series"] for entry in catalog)
    print("catalog:", len(catalog), dict(counts))
    print(
        "model bytes:",
        sum(by_id[entry["id"]]["model_bytes"] for entry in catalog),
        "thumb bytes:",
        sum(by_id[entry["id"]]["thumb_bytes"] for entry in catalog),
    )


if __name__ == "__main__":
    main()
