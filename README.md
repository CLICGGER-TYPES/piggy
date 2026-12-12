<p align="center"><img src="assets/pig.png" width="112" alt="piggy 的小猪"></p>

<h1 align="center">piggy</h1>

<p align="center">一只用 <b>GPUI + Bevy</b> 重做的原生桌面猪。</p>

<p align="center">
  <img src="https://img.shields.io/badge/status-alpha-orange" alt="status">
  <img src="https://img.shields.io/badge/platform-Linux-2f6f4e" alt="platform">
  <img src="https://img.shields.io/badge/Rust-1.97-000000?logo=rust" alt="rust">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/CLICGGER-TYPES/piggy" alt="license"></a>
</p>

> **alpha 正在开发中，尚未发布。** 当前仓库先落合同、模块清单和工程基座。

`piggy` 是 `dsh-piggy` 桌面客户端的全新原生实现：保留原来的猪、面板、玩法和视觉语言，但把桌面壳、UI、渲染和扩展运行时换到 Rust 技术栈。

不是给 Electron 客户端打补丁，也不是把网页塞进一个新的壳；这一版要验证 GPUI + Bevy 能不能长期承载这只猪。

## 为什么重做

- **原生 UI**：GPUI 负责窗口、面板、控件和交互。
- **原生渲染**：Bevy 负责猪、场景、动画和后续游戏能力。
- **一个核心，两个壳**：Rust 核心同时服务 GPUI 原生壳和未来的 DSH WASM 壳。
- **WASM 扩展**：扩展走能力白名单，默认拒绝，兼顾安全和性能。
- **自建联机**：新协议 + 自建房间服务，不依赖官方托管。
- **Linux alpha**：先把主人的 Linux 桌面跑通，再移植 Windows/macOS。

## 架构

| 模块 | 职责 |
|---|---|
| `apps/piggy-gpui` | GPUI 原生桌面壳 |
| `crates/piggy-core` | 规则、存档、迁移、共享领域模型 |
| `crates/piggy-ext-sdk` | WASM 扩展 SDK 与能力声明 |
| `services/piggy-room` | 新自建房间服务 |

```text
GPUI 壳 ──┐
          ├── piggy-core（native / WASM 双目标）
Bevy 场景 ┘
DSH 壳 ────┘（alpha 后接入）
```

## 当前进度

- [x] 合同、模块清单、性能基准
- [x] M0.1：monorepo、workspace、CI 基座
- [~] M0.2：GPUI 壳已能启动；Bevy 同窗口集成验证中
- [ ] G0：架构验证
- [ ] 全部面板迁移、WASM 番茄钟、联机、性能收口

## 开发

要求 Rust 1.97.1，Linux + Wayland 优先。

```bash
cargo run -p piggy-gpui
cargo test --workspace
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
```

CI 对每次提交强制跑 fmt、clippy、test、build。

## 3D 小屋与桌宠置顶

在桌宠面板里进入「扩展 → 3D 小屋」。左上角的场景名可展开世界菜单，选择场景、风格、时段和天气。点击空白处或按 Esc 收起。

- 按 Tab 在控猪和镜头间切换。WASD 移动，右键环绕，中键平移，滚轮缩放。装修时按 R 旋转，Esc 取消摆放。
- 按 T 或回车打开聊天，回车发送，Esc 收起并保留草稿。单人消息只留在本次桌宠会话。先在「联机」加入房间，就能在小屋里与朋友聊天。
- 点击来客挥手，按住 Shift 点击摸摸，按住 Ctrl 点击加油。加油需要支持 `cheer` 的房间服务。来客在场时会暂停装修。

「设置 → 外观窗口 → 📌 窗口置顶」在 X11 和 XWayland 下即时生效。原生 Wayland 的置顶由合成器管理，GNOME 可按 Alt+Space 选择「总在最前」。有 XWayland 时可用 `PIGGY_BACKEND=x11 piggy` 启动桌宠，3D 小屋仍沿用 Wayland。分数缩放下建议保留默认的原生 Wayland 后端。

## 文档

| 文档 | 内容 |
|---|---|
| [开发合同](docs/CONTRACT.md) | 目标、范围、约束、验收、验证 |
| [模块清单](docs/ANNEX-A-MODULES.md) | 模块、依赖图、阶段门 |
| [性能基准](docs/ANNEX-B-PERF-BASELINE.md) | 基准机器与测量方式 |

## 路线图

alpha 按模块推进，不设总周期：

| 阶段 | 内容 |
|---|---|
| G0 | GPUI + Bevy 同窗口、核心/存档、组件库、猪场景 |
| G1 | 桌面壳 + 全部核心面板 |
| G2 | WASM 运行时 + 番茄钟 |
| G3 | 新房间服务 + 联机 + 管理面 |
| G4 | 性能、逐页对等、迁移回滚、自用验收 |

M3.1 已落地：房间协议 v1 + 服务核心在 `services/piggy-room`，设计见
[docs/notes/m3.1-room-protocol.md](docs/notes/m3.1-room-protocol.md)。
M3.2 已落地：持久化/重启恢复、`/health`、本地 admin socket、`scripts/room-serve.sh`，
设计见 [docs/notes/m3.2-persist.md](docs/notes/m3.2-persist.md)。
M3.3a 已落地：客户端网络层 `crates/piggy-room-client`（RoomClient/重连/错误映射），
设计见 [docs/notes/m3.3a-client.md](docs/notes/m3.3a-client.md)。
M3.3b 已落地：GPUI「联机」页两层入口与状态视图，
设计见 [docs/notes/m3.3b-ui.md](docs/notes/m3.3b-ui.md)。
M3.4 已落地：踢人/封禁/白名单/审计（本地 admin socket），
设计见 [docs/notes/m3.4-admin.md](docs/notes/m3.4-admin.md)。
M3.5 已落地：UDP LAN 发现 + 跨机 1v1（服务端在 222，客户端 222 侧为 headless），
设计见 [docs/notes/m3.5-lan.md](docs/notes/m3.5-lan.md)。

## 贡献者

alpha 刚开工，贡献者名单暂时留空。

| 贡献者 | 贡献 |
|---|---|
| 待补充 | 欢迎第一个贡献者 |

欢迎报问题、提想法或直接提 PR：

- [Issues](https://github.com/CLICGGER-TYPES/piggy/issues)
- [Pull Requests](https://github.com/CLICGGER-TYPES/piggy/pulls)

## 许可

代码与文档采用 [MIT License](LICENSE)。

小猪图片来自 `dsh-piggy`，按 Apache 2.0 使用；详见 [LICENSE-ASSETS.md](LICENSE-ASSETS.md) 和 [LICENSE-noto-emoji.txt](LICENSE-noto-emoji.txt)。后续新增素材会单独标注许可，不自动适用 MIT。
