"""Contact sheets from Rust QA frames or --classics assets/wardrobe. Requires Pillow and Noto Sans CJK."""
import argparse
import json
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFont


def verify_pair(idle, blink):
    assert idle.size == blink.size == (256, 256)
    assert idle.mode == blink.mode == "RGBA"
    delta = ImageChops.difference(idle, blink)
    assert delta.getchannel("A").getbbox() is None, "silhouette moved"
    delta = delta.convert("RGB")
    changed = sum(p != (0, 0, 0) for p in (delta.get_flattened_data() if hasattr(delta, "get_flattened_data") else delta.getdata()))
    brush = ImageDraw.Draw(delta)
    for box in [(38, 99, 62, 124), (91, 109, 118, 135)]:
        brush.rectangle(box, fill="black")
    assert not delta.getbbox(), f"movement outside eye regions: {delta.getbbox()}"
    return changed


def build(frames, out, font):
    labels = json.loads((frames / "labels.json").read_text(encoding="utf-8"))
    manifest = Path(__file__).resolve().parents[1] / "assets/wardrobe/manifest.json"
    assert len(labels) == len(json.loads(manifest.read_text(encoding="utf-8"))["presets"])
    pairs = []
    for i, name in enumerate(labels, 1):
        idle, blink = (Image.open(frames / f"{i:02}-{pose}.png") for pose in ["idle", "blink"])
        changes = verify_pair(idle, blink)
        print(f"{i:02} {name}  eye pixels changed: {changes}")
        pairs.append((idle, blink, changes))
    # Show an uncovered pair with a hat, garment and prop.
    assert pairs[3][2] > 0
    cards = [(name, pairs[i][0]) for i, name in enumerate(labels[:14])]
    cards += [("画家猪  ·  睁眼  IDLE", pairs[3][0]), ("画家猪  ·  眨眼  BLINK", pairs[3][1])]
    board = Image.new("RGB", (2160, 2360), "#eee9f4")
    d = ImageDraw.Draw(board)
    title, label, small = [ImageFont.truetype(font, size, index=2) for size in (60, 36, 25)]
    d.text((72, 36), "小猪的四季衣橱", "#473b55", font=title)
    d.text((2084, 84), "DESKTOP PIGGY    /    01      •      46 件单品    36 套搭配",
           "#786b86", font=small, anchor="rm")
    for i, (name, img) in enumerate(cards):
        x, y = 60 + i % 4 * 516, 164 + i // 4 * 538
        tint = ("#fffaf0", "#faf6ff")[(i + i // 4) % 2]
        if i >= 14:
            tint = "#fffaf0"
        d.rounded_rectangle((x, y, x + 492, y + 514), radius=44, fill=tint)
        d.text((x + 30, y + 18), f"{i+1:02}", font=small, fill="#9e8ca1")
        pig = img.resize((428, 428), Image.Resampling.LANCZOS)
        board.paste(pig, (x + 32, y + 8), pig)
        d.text((x + 246, y + 455), name, "#493d51", font=label, anchor="mm")
    out.parent.mkdir(parents=True, exist_ok=True)
    board.save(out)


LAYERS = ("Back", "Base", "Outfit", "Face", "Head", "Prop")
CLASSICS = ("chef", "astronaut", "detective", "angel", "pirate", "wizard")


def compose(root, parts, slots, blink):
    image = Image.new("RGBA", (256, 256))
    for slot in LAYERS:
        if slot not in slots:
            continue
        part = parts[slots[slot]]
        assert part["slot"] == slot
        asset = part["blink_asset" if blink and slot == "Base" else "asset"]
        with Image.open(root / asset) as layer:
            assert layer.size == image.size and layer.mode == image.mode
            image.alpha_composite(layer)
    return image


def classics_sheet(root, out, font):
    manifest = json.loads((root / "manifest.json").read_text(encoding="utf-8"))
    parts = {p["id"]: p for p in manifest["parts"]}
    bases = [p for p in parts.values() if p["slot"] == "Base"]
    assert len(bases) == 18
    sets = {p["id"]: p for p in manifest["presets"]}
    cards = []
    for base in bases:
        slots = {"Base": base["id"]}
        idle, blink = (compose(root, parts, slots, pose) for pose in (False, True))
        assert verify_pair(idle, blink) > 0, base["id"]
        cards.append((base["label"], idle))
    for key in CLASSICS:
        preset = sets[key]
        for base in bases:
            slots = {**preset["slots"], "Base": base["id"]}
            idle, blink = (compose(root, parts, slots, pose) for pose in (False, True))
            assert verify_pair(idle, blink) > 0, slots
            if base["id"] == preset["slots"]["Base"]:
                cards.append((preset["label"], idle))
    assert len(cards) == 24
    board = Image.new("RGB", (1744, 1536), "#f3eef8")
    draw = ImageDraw.Draw(board)
    title, label, small = [ImageFont.truetype(font, n, index=2) for n in (45, 27, 22)]
    draw.text((43, 27), "小猪衣橱", "#493b57", font=title)
    draw.text((1700, 69), "18 种肤色   /   6 套经典穿搭", "#735f83", font=label, anchor="rm")
    draw.text((44, 1112), "经典套装", "#493b57", font=title)
    draw.text((1700, 1153), "可拆分混搭", "#735f83", font=label, anchor="rm")
    for i, (name, image) in enumerate(cards):
        x = 40 + i % 6 * 280
        y = 120 + i // 6 * 330 + (96 if i >= 18 else 0)
        draw.rounded_rectangle((x, y, x+264, y+312), 22, "#fcfbff" if i < 18 else "#fff8f6")
        if i < 18:
            draw.text((x+17,y+9), f"{i+1:02}", "#ab90a7", font=small)
        board.paste(image, (x+4, y+10), image)
        draw.text((x+132, y+271), name, "#493b57", font=label, anchor="mm")
    board.save(out)
    print(f"{len(bases)} bases + {len(CLASSICS)*len(bases)} dressed pairs checked")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("frames", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--font", default="NotoSansCJK-Medium.ttc")
    parser.add_argument("--classics", action="store_true", help="Use wardrobe asset directory as frames")
    args = parser.parse_args()
    (classics_sheet if args.classics else build)(args.frames, args.out, args.font)
