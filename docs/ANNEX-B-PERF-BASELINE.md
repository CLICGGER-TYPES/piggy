# 附录 B — 性能基准机器与测量方式

日期：2026-12-02  
用途：alpha 性能验收唯一基准机；其他机器只做冒烟。

## 机器

| 项 | 值 |
|---|---|
| 系统 | Arch Linux |
| 内核 | `7.3.6-zen1-2-zen` |
| 桌面 | Wayland（`XDG_SESSION_TYPE=wayland`，`WAYLAND_DISPLAY=wayland-0`） |
| CPU | Intel Core i7-14650HX，16 核 / 24 线程 |
| 内存 | 31 GiB |
| 独显 | NVIDIA GeForce RTX 4060 Laptop GPU，8188 MiB |
| 核显 | Intel Raptor Lake-S UHD Graphics（混合显卡） |
| 驱动 | NVIDIA 620.73.04 |
| 显示器 1 | HDMI-1，3840×2160 @ 143.94Hz |
| 显示器 2 | eDP-1（主屏），3840×2160 @ 239.98Hz |
| Rust | 1.97.1 |
| Cargo | 1.97.1 |

## 测试条件

- Release 构建，不开 debug 断言。
- 主验 Wayland；X11 只做冒烟，不参与性能签字。
- 1080p 窗口作为帧率基线；4K/高刷作为附加观察。
- 独显优先；核显模式做一次冒烟，记录是否可用。
- 冷启动：从进程启动到主窗口可交互。
- 空闲内存：主窗口稳定 30 秒后的 RSS。
- 包体：最终 AppImage 文件大小。
- 帧率：60 / 120 / 144 / 240Hz 分别记录平均帧间隔、p95、p99、掉帧数；要求不撕裂、不抖动，游戏逻辑不随刷新率变快。

## 通过线

- 冷启动 ≤ 3 秒
- 空闲内存 ≤ 250MB
- AppImage ≤ 80MB
- 1080p 猪/场景最低稳定 60fps
- 高刷下帧间隔稳定；无阻断性卡顿

## 证据

- 每次性能验收记录：日期、commit、构建方式、命令、原始数据、截图/录屏。
- 结果写入 `docs/performance/`，由主人签字。
