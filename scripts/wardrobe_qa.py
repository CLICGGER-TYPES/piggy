"""Build the contact sheet from Rust wardrobe_qa frames. Requires Pillow and Noto Sans CJK."""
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
    assert len(labels) == 36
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


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("frames", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--font", default="NotoSansCJK-Medium.ttc")
    args = parser.parse_args()
    build(args.frames, args.out, args.font)
