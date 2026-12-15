# Scene assets

- `pig.png` — pig sprite.
- `bubble.png` — rounded speech bubble with tail (transparent).
- `NotoSansSC-subset.ttf` — Noto Sans CJK SC Medium subset, SIL OFL. It retains
  every glyph from its previous subset and includes quoted UI strings from the
  scene and core Rust sources, including every room name and furnishing label.
  Regenerate after UI text changes:

```sh
uv run scripts/subset_noto_sans_sc.py
```

Run the command from the repository root.

The script reads SC Medium face 2 from
`/usr/share/fonts/noto-cjk/NotoSansCJK-Medium.ttc`, carries forward the current
subset's Unicode coverage, adds CJK glyphs from quoted strings in the scene and
core Rust sources, and checks all room names before writing. It uses FontTools
through `uv`'s inline script dependency. `NotoSansSC-subset-LICENSE.txt`
retains the font's SIL OFL.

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
