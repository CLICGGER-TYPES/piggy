# 素材许可

MIT 只覆盖代码与文档；本目录及 README 中使用的猪图片按以下方式授权。

## `assets/pig.png`

- 来源：`dsh-piggy` 项目的小猪立绘，参照 Noto Emoji 的 🐖（U+1F416）重绘。
- 许可：Apache License 2.0。
- 原始声明与许可全文：`LICENSE-noto-emoji.txt`。
- 来源仓库：https://github.com/googlefonts/noto-emoji

## Noto Color Emoji 字体

桌宠和面板使用内置的 [Noto Color Emoji](https://github.com/googlefonts/noto-emoji) 字体。字体文件及其中的彩色位图按 [SIL Open Font License 1.1](crates/piggy-ui/assets/LICENSE-NOTO-COLOR-EMOJI) 授权，发行包根目录附有 `LICENSE-NOTO-COLOR-EMOJI`。

后续新增的立绘、场景、音效等素材会在本文件补充各自的许可，不会自动适用 MIT。

## 分层穿搭

`assets/wardrobe/base/` 由项目原版 `piglet/idle.png` 和 `piglet/blink.png` 分区换色生成。闭眼帧仅替换双眼区域。其余五层由 `scripts/wardrobe_art/` 绘制。穿搭立绘沿用原版小猪素材的项目内使用范围，详见 `apps/piggy-gpui/assets/pigs/PROVENANCE.md`。

## CC0 家具与软装素材（`apps/piggy-scene/assets/furniture/`）

3D 装修目录中的 250 件家具与软装全部来自以下官方 CC0 1.0 素材包，经 Blender 5.3.1 统一缩放、原点归一化、哑光暖色材质调校与自包含 GLB / 缩略图重制。CC0 1.0 许可全文：https://creativecommons.org/publicdomain/zero/1.0/

- **KayKit Furniture Bits 1.0** — 作者 Kay Lousberg，CC0 1.0，来源：https://github.com/KayKit-Game-Assets/KayKit-Furniture-Bits-1.0 （暖木居家系列 53 件）
- **KayKit Restaurant Bits 1.0** — 作者 Kay Lousberg，CC0 1.0，来源：https://github.com/KayKit-Game-Assets/KayKit-Restaurant-Bits-1.0 （小馆厨房系列 54 件）
- **KayKit Halloween Bits 1.0** — 作者 Kay Lousberg，CC0 1.0，来源：https://github.com/KayKit-Game-Assets/KayKit-Halloween-Bits-1.0 （暖灯秋日系列 15 件，仅选取暖系秋日长椅、蜡烛、提灯与橙黄松树南瓜，不含骷髅等恐怖件）
- **Kenney Furniture Kit 2.0** — 作者 Kenney.nl，CC0 1.0，来源：https://kenney.nl/assets/furniture-kit （奶油客厅系列 66 件）
- **Kenney Food Kit 2.0** — 作者 Kenney.nl，CC0 1.0，来源：https://kenney.nl/assets/food-kit （甜点茶歇系列 40 件）
- **Kenney Nature Kit 2.1** — 作者 Kenney.nl，CC0 1.0，来源：https://kenney.nl/assets/nature-kit （花园绿植系列 22 件，已做暖色树叶色相矫正与金属度归零）

上述素材的原始许可文本分别保留在获取源中，品牌与素材版权归原作者所有；本项目仅按 CC0 1.0 公共领域贡献使用，不包含 Quaternius 或旧版程序化脚本家具。
