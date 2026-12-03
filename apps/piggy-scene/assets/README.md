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
