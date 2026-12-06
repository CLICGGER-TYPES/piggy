# Piggy M2 草案

日期：2026-12-04
状态：草案 v0.2；主人已拍板首发平台，范围/版本仍待细化
基线：HEAD `c7c870f`；v0.1.1 发布集 `11d29afe…`（tag `v0.1.1` → `73a126d`）

## 2026-12-04 主人拍板

- **v0.1.1 现在发布**：tag `v0.1.1` 指向 `73a126d`，稳定通道上传 `output/releases/v0.1.1/` 对应产物。
- **M2 首发平台：Linux + Wayland 一起做**。
- 仍挂起、不排期：Windows/macOS GUI、多显示器/DPI、真实旧档迁移、24h/72h 长跑。按 2026-12-04 09:52 边界执行。

## 1. 目标

把 M1 的 Linux/X11 可运行 alpha，推进到「跨平台可验证、可长期运行、可安全发布」的 beta：

- 同一套存档与交互在 Linux / Windows / macOS 可用
- X11 与 Wayland、单屏与多屏/DPI 都有明确行为
- 24h 级长跑、真实旧档迁移、更新回滚有可复现证据
- 发布包、清单、签名、版本号由脚本和 CI 守住

## 2. 非目标

- 不新增大玩法、联机房间、扩展市场、云同步
- 不重做 M1 已验收的信息架构与视觉
- 不在本阶段推 tag 或上传稳定通道，除非主人明确发话
- 不把「代码已写」当成「真机已验收」

## 3. 范围

### M2.1 跨平台桌面外壳

首发只做 Linux：X11 现有路径 + Wayland 原生路径。Windows/macOS 仍设计但不排期。

- [x] Linux 降级路径与依赖预检：`scripts/check-linux-deps.sh`、wmctrl/notify-send/portal 缺失提示、X11 1×1 fallback
- 细节：`docs/notes/m2-linux-fallback.md`

- Windows 10/11（挂起）：
  - `piggy-panel.exe` 构建、窗口/托盘/通知/自启/单实例
  - 存档路径、更新检查、启动失败回滚
- macOS 13+（挂起）：
  - `.app` 构建、菜单栏/托盘、通知、登录自启
  - 存档路径、更新检查、回滚
- Linux：
  - AppIndicator / `wmctrl` / `notify-send` 缺失时的降级提示
  - 发行版依赖预检与 apt 命令
- 验收：三平台各自有启动、托盘、通知、自启、位置记忆、更新/回滚截图与日志

### M2.2 Wayland（首发范围，进行中）

- [x] Wayland 托盘隐藏/显示：GPUI 1×1 resize + 恢复，不再依赖 wmctrl
- [x] GNOME Wayland 启动 + 隐藏/显示 222 实测
- [x] 托盘/通知成功路径（XFCE X11）：SNI 注册/菜单/隐藏显示 + xfce4-notifyd 通知/免打扰；见 `m2.2-tray-success.md`
- [x] GNOME/Mutter 透明底复核（Mutter 50.1 headless）：PreMultiplied 生效、无 layer-shell；见 `m2.2-gnome.md`
- [ ] 绝对定位：GNOME 无协议，当前交给合成器；niri IPC adapter 已接、未实测
- [ ] KDE/Sway 兼容性：Sway 1.11 已验（xdg_shell 启动/透明/焦点重排；layer-shell 可用但未接；裸 Sway 无 SNI host）；KWin 6.6.7 合成器已验（app_id/堆叠/透明/layer-shell v5；无 Plasma 托盘）；完整 KDE 未验
- [x] 场景窗口 Wayland 层级/置顶：纯 Wayland 无通用置顶（winit 空实现），场景按普通 toplevel 堆叠；Wayland 显式 Normal/合成器定位，X11 保持 AlwaysOnTop；透明底用 PreMultiplied 修复；见 `m2.2-scene-wayland.md`
- [x] M2.0 平台抽象：窗口/通知/自启/托盘 trait + X11/Wayland 实现 + 单测
- 细节：`docs/notes/m2-wayland-window.md`、`docs/notes/m2-platform.md`、`docs/notes/m2.2-scene-wayland.md`、`docs/notes/m2.2-sway.md`、`docs/notes/m2.2-kde.md`、`docs/notes/m2.2-tray-success.md`、`docs/notes/m2.2-gnome.md`

### M2.2b 多显示器与 DPI（挂起）

- 主/副屏、跨屏拖动、重启恢复
- DPI 100% / 150% / 200%：面板、气泡、场景、点击命中一致
- 依赖双屏/缩放环境，当前不排期

### M2.3 存档安全与迁移

- [x] 合成旧档：缺字段/多字段/损坏三种，迁移、opaque 保留、坏档不写、native 备份恢复
- [ ] 真实旧档只读复制 → 迁移 → 字段 diff → 备份 → 回滚（等主人只读副本）
- 迁移链可重入；损坏档恢复与 `corrupt` 留档
- 细节：`docs/notes/m2-legacy-migration.md`

### M2.4 长期稳定与性能

- [x] 2h 长跑（本机 qemu VM）：7206s、450,725 帧 p50 16.000ms、239 次交互、0 崩溃；RSS +4.89MiB 归因 frame logger
- [ ] 24h/72h（挂起，等主人排期）
- 24h（可选 72h）连续运行：喂食、番茄、更新检查、通知、场景同开
- 指标：RSS 平台期、fd/线程数、计时漂移、通知失败率、存档写入失败率
- 验收：无单调增长；计时与奖励在长跑后仍正确；失败路径有日志

### M2.5 发布工程

- [x] `check-release.sh` + `verify-update-manifest` + `release-stable.sh` 自动校验
- [x] 本机 VM 复核：v0.1.1 check-release / tarball 自校验 / make accept-ci / 全新 Ubuntu 起窗
- [ ] v0.1.1 之后的下一次发布
- `VERSION` / 包名 / 清单 / 签名 / 稳定通道一致性
- 可复现打包参数、SHA256SUMS、发布说明模板
- 全新 Ubuntu 镜像按 `check-deps.sh` 提示可启动
- 验收：v0.1.1（或主人指定版本）从打 tag 到稳定通道安装/回滚全链路通过

### M2.6 可选优化（范围待定）

- 面板/场景启动时间与包体积
- 头像 EXIF 方向、裁剪取景
- 键盘导航与焦点可见性

## 4. 依赖与当前可做性

| 项 | 当前可做 | 依赖 / 阻塞 |
| --- | --- | --- |
| M2.1 Linux 代码与 222 冒烟 | 是 | 222 X11 |
| M2.1 Windows 构建/运行 | 挂起 | Windows 10/11 真机或 VM、MSVC、GPUI Windows 依赖 |
| M2.1 macOS 构建/运行 | 挂起 | macOS 13+ 真机、Xcode CLT、签名/公证 |
| M2.2 Wayland 代码 | 是，首发 | 需 Wayland 会话；GNOME 优先，222 当前 X11/XWayland 可先做代码/单测 |
| M2.2b 多显示器/DPI 验收 | 挂起 | 双屏、100/150/200% 缩放环境 |
| M2.3 合成旧档迁移 | 是 | 生成脱敏旧档；真实旧档需主人提供副本 |
| M2.3 真实旧档迁移 | 否 | 主人真实存档（只读副本） |
| M2.4 2h 长跑 | 是 | 222 已有 M1.124 基线 |
| M2.4 24h/72h 长跑 | 否 | 主人环境或长时间独占 222；当前不排期 |
| M2.5 打包/签名/通道脚本 | 是 | 版本号与发布范围待拍板 |
| M2.5 全新 Ubuntu apt | 否 | 干净 Ubuntu 24.04/22.04 镜像 |
| M2.5 v0.1.1 tag/上传 | 否 | 主人明确发话、密钥与公开说明 |
| 60Hz 最终验收 | 否 | 1080p/60Hz 真机或稳定 VM |

## 5. 验收口径

- 每个 M2 项必须同时具备：代码、自动化测试、222 或真机证据、回滚点
- 真机项只在记录环境（OS/合成器/缩放/显卡）与截图/日志后算通过
- 平台相关行为用同一份验收表，不因平台不同降低口径
- 存档迁移以字段 diff 为准，不以「能启动」代替
- 长跑以采样数据为准：RSS、fd、线程、计时误差、失败计数
- 发布以「包 SHA + 清单 + 签名 + 安装/回滚」四件套为准

## 6. 风险与缓解

| 风险 | 影响 | 缓解 |
| --- | --- | --- |
| GPUI Windows/macOS 托盘、通知、文件选择器能力不足 | 平台功能缺口 | 先做平台抽象层与降级路径；必要时平台专用 crate |
| Wayland 不允许应用任意定位 | 位置记忆失效 | 明确支持合成器/协议；不支持时回退居中并提示 |
| 多屏/DPI 像素换算散落 | 错位、点击偏移 | 统一 scale 入口与命中测试；逐页截图回归 |
| 24h 长跑占用环境 | 拖慢主线 | 先 2h；24h 排到主人窗口期 |
| 真实存档隐私 | 数据风险 | 只读副本、脱敏、迁移前后 SHA/备份 |
| 版本/清单/签名不一致 | 更新失败或回滚 | `check-version.sh` + CI + 发布脚本单一入口 |
| 平台分支导致结构膨胀 | 回到大文件 | 单文件 ≤800 门禁；平台模块独立 |
| 范围蔓延 | M2 延期 | 非目标清单；新需求进 M3 |

## 7. 建议顺序

1. M2.0 平台抽象与测试骨架（纯代码，222 可验）
2. M2.1 Linux 降级路径与依赖预检
3. M2.3 合成旧档迁移与回滚（纯代码）
4. M2.4 2h 长跑基线（222）
5. M2.5 打包/清单/签名脚本复核
6. 等主人环境：Windows / macOS / Wayland / 多屏 DPI / 24h / 真实旧档
7. 最后：v0.1.1 tag 与稳定通道（需主人明确发话）

## 8. 需要主人拍板

- M2 目标版本：`0.1.2` 还是 `0.2.0`
- Wayland 首发合成器：GNOME 优先已定，KDE/Sway 的兼容顺序
- 长跑口径：24h 还是 72h（挂起）
- 真实旧档副本与脱敏方式（挂起）
- v0.1.1 已发布；后续 tag/稳定通道节奏待定
