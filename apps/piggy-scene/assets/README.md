# Scene assets

- `pig.png` — pig sprite.
- `bubble.png` — rounded speech bubble with tail (transparent).
- `NotoSansSC-subset.ttf` — Noto Sans CJK SC subset, SIL OFL. Regenerate whenever
  dialogue lines change so the scene never shows missing glyphs:

```sh
rg -o '"[^"]*"' ../../../crates/piggy-core/src/dialogue.rs \
  | tr -d '"' | LC_ALL=C.UTF-8 grep -o . | sort -u | tr -d '\n' > /tmp/dialogue-chars.txt
pyftsubset /usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc --font-number=2 \
  --text-file=/tmp/dialogue-chars.txt --unicodes='U+0020-007E' \
  --output-file=NotoSansSC-subset.ttf --no-hinting --layout-features='*'
```

`--font-number=2` selects the SC face from the TTC. Verify a few new glyphs with
`fc-scan --format='%{charset}\n' NotoSansSC-subset.ttf`.

## 3D window HUD

The two world styles share the [island UI design](https://github.com/guokaigdg/animal-island-ui/tree/main/docs/design-system).
The HUD uses the SC Medium face of Noto Sans CJK, subset with the dialogue
and extension text, and Nunito ExtraBold from `@fontsource/nunito` 5.3.1
(latin 800 normal, WOFF2 decompressed to TTF, see Nunito-LICENSE.txt).

`island-icons.png` contains 72 px rasterizations of the SVGs distributed
by [naive-icons](https://github.com/guokaigdg/naive-icons) 1.18.0.
See naive-icons-LICENSE.txt. The atlas matches the keys in `hud.rs` in row order.

```text
home leaf sailboat droplet sun sunset moon pig
camera heart apple sofa check-circle lock refresh trash
undo fish globe soap bed coffee-cup desk bookshelf
lamp plant-pot blanket umbrella flower park lantern chevron-right
arrow-left-right sleepy music bubble-tea sparkles laptop sailboat tree
cactus cloud cake orange fishing smile gift heart
chat party
```
