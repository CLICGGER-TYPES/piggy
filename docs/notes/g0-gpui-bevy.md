# G0：GPUI + Bevy 集成风险

日期：2026-12-02  
状态：M0.2 spike 进行中

## 已知事实

- GPUI 0.2.2 的渲染后端是 **blade-graphics**（Vulkan）。
- Bevy 0.20.1 的渲染后端是 **wgpu**（Vulkan/Metal/DX12）。
- 两者不是同一个 GPU 抽象，不能直接共享一个 render surface 或纹理句柄。

这意味着“GPUI 和 Bevy 在同一个窗口里直接混排”不是默认能力，需要额外集成。

## 候选路径

| 路径 | 做法 | 优点 | 风险 |
|---|---|---|---|
| A. 双窗口合成 | Bevy 独立窗口渲染猪/场景，GPUI 透明窗口叠加 UI；输入由 GPUI 转发 | 不改两个引擎的渲染器 | Wayland 下窗口定位、层级、点击穿透、焦点同步 |
| B. CPU 回读 | Bevy 渲染到离屏纹理，回读 BGRA，GPUI 当图片显示 | 集成简单，UI/场景同窗口 | 1080p 每帧回读开销大，可能达不到 60fps |
| C. GPU 共享纹理 | Bevy 渲染到共享纹理，通过 DMA-BUF/外部内存给 blade | 性能最好、同窗口 | Vulkan 外部内存、格式/同步、跨平台复杂度最高 |

## M0.2 验证顺序

1. GPUI hello window 能启动（已完成；Arch + Wayland + RTX 4060，xattr 补丁后编译通过）。
2. Bevy 独立窗口能渲染猪（已完成；Bevy 0.20.1 在 RTX 4060 / Vulkan 上创建窗口，日志确认 AdapterInfo）。
3. 下一步：双窗口合成原型（Bevy 场景窗 + GPUI 透明 UI 窗），同屏对齐、输入转发、60/120/144Hz 帧间隔。
4. 如果双窗口在 Wayland 下不可接受，再评估 CPU 回读或 GPU 共享。
5. G0 结论：选一条能过性能和交互验收的路径；否则停止面板迁移，改合同。

## 当前判断

- 同窗口直接混排暂不成立；先把双窗口合成作为最短路径验证。
- 如果双窗口的层级/定位在 niri/Wayland 下不稳定，CPU 回读可作为保底，但要先测 1080p 60fps。
- GPU 共享纹理是长期最优，但不作为第一版默认方案。

## niri 26.04 IPC 探针（2026-12-02）

在 GNOME Wayland 里用 `niri -c /tmp/niri-min.kdl` 启一个嵌套 niri（`wayland-1`），跑 GPUI hello，设置 `app_id = "piggy"`：

```bash
niri msg -j windows
# is_floating=false, window_size=[616,768], tile_pos_in_workspace_view=null
niri msg action move-window-to-floating
niri msg action move-floating-window -x 100 -y 50
# is_floating=true, tile_pos_in_workspace_view=[100,50]
niri msg action set-window-width 292
niri msg action set-window-height 520
```

结论：

- niri IPC 能读 `is_floating`、`tile_pos_in_workspace_view`、`is_focused`，也能把窗口切浮动、设绝对位置和尺寸。
- GPUI 必须设置 `app_id`，否则 niri 里是 null，无法做 window-rule/定向操作。
- 因此 **路径 A 在 niri 下可行**，但需要一个 niri IPC adapter（不是纯 Wayland 通用能力）。

GNOME Wayland 没有 niri IPC，普通 toplevel 不能自己绝对定位；旧 Electron 客户端用 XWayland 解决置顶/定位。GPUI 已验证能在 `WAYLAND_DISPLAY` 为空时通过 X11/XWayland 启动；GNOME 下优先走 XWayland，具体定位/置顶还要用 X11 探针补测。

## 当前选路

- niri：路径 A（双窗口 + niri IPC adapter）。
- GNOME：路径 A 的 XWayland 变体，或退到路径 B（Bevy 离屏回读进 GPUI 单窗口）。
- 纯 Wayland 通用双窗口合成不成立。

## 原始探针数据（2026-12-02，已脱敏）

### niri 单窗口

命令：

```bash
niri -c /tmp/niri-min.kdl
WAYLAND_DISPLAY=wayland-1 ./target/debug/piggy-gpui
niri msg -j windows
niri msg action move-window-to-floating
niri msg action move-floating-window -x 100 -y 50
```

关键字段：

```text
before: app_id=piggy is_floating=false window_size=[616,768] tile_pos_in_workspace_view=null
after floating: is_floating=true tile_pos_in_workspace_view=[66,32]
after move: is_floating=true tile_pos_in_workspace_view=[100,50]
```

### niri 双窗口

命令：`.tmp/niri-two-window.sh`（一次性脚本，退出时 kill niri / GPUI / Bevy）。

关键字段：

```text
before:
{"app_id":"piggy","is_floating":false,"size":[616,768]}
{"app_id":"piggy-bevy","is_floating":false,"size":[616,768]}

after:
{"app_id":"piggy","is_floating":true,"pos":[100,100],"size":[292,520]}
{"app_id":"piggy-bevy","is_floating":true,"pos":[408,100],"size":[512,512]}

focus gpui: {"id":2,"app_id":"piggy","is_focused":true,"pos":[100,100]}
focus bevy: {"id":3,"app_id":"piggy-bevy","is_focused":true,"pos":[100,100]}
```

结论：niri 下两个窗口可以绝对对齐、设尺寸、切焦点。尚未验证点击穿透和输入转发。

### GNOME XWayland（x11-probe）

命令：

```bash
DISPLAY=:0 WAYLAND_DISPLAY= ./target/debug/piggy-gpui
DISPLAY=:0 .tmp/x11-probe/target/debug/x11-probe
```

关键字段（只保留 piggy 窗口）：

```text
before: class=piggy pos=(3940,240) size=584x1040 _NET_WM_STATE=[]
after ConfigureWindow x=120 y=80: pos=(120,162) size=584x1040
after _NET_WM_STATE_ABOVE: _NET_WM_STATE=[346]
```

结论：XWayland 下 X11 移动请求被接受（y 偏移来自窗口装饰）；EWMH `_NET_WM_STATE_ABOVE` 被接受（窗口状态出现 above atom）。GNOME 下路径 A 的 XWayland 变体可行，但仍需真实视觉/点击穿透验证。

### 尚未验证

- 点击穿透（input shape / layer-shell）
- 输入从 GPUI UI 窗转发到 Bevy 场景窗
- 60/120/144/240Hz 帧间隔与 CPU/GPU 开销
- GNOME 下 above 是否真的盖住最大化窗口

## 帧间隔与置顶补充（2026-12-02 下午）

### Bevy debug 帧间隔

测试窗口：512×512，RTX 4060，Vulkan；`WinitSettings::continuous()`，`PresentMode::Immediate`，300 帧。

```text
GNOME XWayland: p50=11.17ms p95=16.50ms p99=21.93ms max=387.62ms min=8.54ms
GNOME native Wayland: p50=11.46ms p95=15.84ms p99=18.92ms max=382.74ms min=7.84ms
```

这是 debug 构建，不能当 release 性能结论。p50 约 11–12ms，说明当前会话/组合下没有稳定跑到 144Hz；需要 release 构建和更细的帧计时再确认。release 构建因占满主人 CPU 已被停止，后续按 `nice -n 10 cargo build -j 8` 单独跑。

### GNOME above

- X11 `ConfigureWindow` 被接受：piggy 窗口从 (3940,240) 移到 (120,162)。
- `_NET_WM_STATE_ABOVE` 被接受：`_NET_WM_STATE` 从 `[364]` 变为 `[346, 364]`（346 为 above）。
- 实际像素截图未拿到：`org.gnome.Shell.Screenshot` 返回 AccessDenied；Flameshot 返回“取消截图”；ImageMagick import 失败；X11 root grab 只能拿到黑屏（GNOME 合成层不在 X root 里）。
- 结论：**EWMH 置顶请求被接受，但“屏幕上看不看得住”尚未有像素证据**，G0 不把这个当通过。

### niri vs GNOME 当前差异

| 能力 | niri | GNOME |
|---|---|---|
| 绝对定位 | IPC `move-floating-window` 实测可用 | XWayland ConfigureWindow 实测可用 |
| 尺寸 | IPC `set-window-width/height` 实测可用 | X11 窗口尺寸由 GPUI/Bevy 设定 |
| 焦点 | IPC `focus-window` 实测可用 | 未测 |
| 置顶 | 未测像素 | EWMH above 被接受，像素未验 |
| 双击/输入转发 | 并排方案不需要 | 并排方案不需要 |

### 当前 G0 状态

- 路径 A 的定位/尺寸/焦点在 niri 通过。
- GNOME XWayland 定位通过，above 请求通过但像素未验。
- 帧间隔只有 debug 数据，release 和高刷数据未完成。
- G0 **尚未通过**；下一步优先补 GNOME 像素置顶和 release 帧间隔。

### GNOME `_NET_CLIENT_LIST_STACKING` 证据

系统没有 `wmctrl` / `xwininfo`；用 `xprop` + 一个临时 x11rb 探针读取堆叠顺序。

场景：GPUI 窗口 `0x3e00001`（class `piggy`），背景窗口 `0x4400000`（class `piggy-bg`）。

```text
before: _NET_CLIENT_LIST_STACKING = [..., 0x3e00001, 0x4400000]
after:  _NET_CLIENT_LIST_STACKING = [..., 0x4400000, 0x3e00001]
```

`_NET_CLIENT_LIST_STACKING` 按从底到顶排列，所以：

- 发送 above 前：背景窗在 piggy 上面；
- 发送 `_NET_WM_STATE_ABOVE` 后：piggy 移到最上面。

这是 EWMH 层的堆叠证据，不是像素截图；真实视觉置顶仍需主人确认或可用截图工具。

### release 帧间隔（2026-12-02 15:56）

构建：`nice -n 10 cargo build -j 8 --release`，独立一次构建；Bevy 0.20.1，512×512，RTX 4060，Vulkan，600 帧，`WinitSettings::continuous()`，`PresentMode::Fifo`。

```text
GNOME XWayland，HDMI 144Hz:
FRAME_MS n=600 p50=6.95 p95=8.03 p99=11.73 max=92.89 min=4.12

GNOME XWayland，eDP 240Hz:
FRAME_MS n=600 p50=4.32 p95=5.45 p99=8.46 max=75.87 min=4.00

GNOME native Wayland（窗口落在 144Hz 输出）:
FRAME_MS n=600 p50=7.11 p95=10.72 p99=16.60 max=91.26 min=4.08
```

对照：144Hz 理论 6.94ms，240Hz 理论 4.17ms；release 下 p50 已对齐，144/240 均可达。

debug 构建约 11–12ms，不能作为性能结论。

### 60Hz 未完成

- 嵌套 niri 报告输出 60Hz，但客户端帧间隔 p50=4.36ms，说明该嵌套后端没有按 60Hz 节流，不能当 60Hz 数据。
- 没有临时修改主人 GNOME 显示器模式（144/240）的权限，所以 60Hz 真机数据未拿到。
- 需要主人同意临时切 HDMI 到 60Hz，或提供另一台 60Hz 环境。

## G0 结论草稿（未定稿，等主人两条决策）

> 状态：**未通过**。60Hz 帧间隔未拿到；GNOME 像素置顶已在 VM 实际验证。

### 已验证

- niri 26.04 嵌套：GPUI 292×520 + Bevy 512×512 可浮动、并排定位、设尺寸、切换焦点。
- niri 像素证据：`docs/notes/g0-niri-two-window.png`（干净版：无 Hotkeys 浮层；GPUI 面板 [100,100] 292×520，Bevy 场景 [408,100] 512×512，间距 16px）。
- GNOME XWayland：`ConfigureWindow` 可定位；`_NET_WM_STATE_ABOVE` 后 `_NET_CLIENT_LIST_STACKING` 中 piggy 从 bg 下面移到最上面；VM 实际 GPUI 截图 `g0-gnome-gpui-above.png` 验证像素置顶。
- release 帧间隔：
  - HDMI 144Hz：p50 6.95ms / p95 8.03ms / p99 11.73ms
  - eDP 240Hz：p50 4.32ms / p95 5.45ms / p99 8.46ms
  - native Wayland 144Hz：p50 7.11ms / p95 10.72ms / p99 16.60ms

### 未验证

- 60Hz 真实帧间隔（嵌套 niri 不按 60Hz 节流；未改主人显示器模式）。
- 两窗之间自然点击/焦点行为（并排方案不需要输入转发，但点击面板/猪时焦点怎么走还没实测）。
- 长时间运行的内存/CPU/掉帧。
- 多显示器、DPI、最大化窗口覆盖等真实桌面场景。

### 平台差异

| 能力 | niri | GNOME |
|---|---|---|
| 绝对定位 | IPC `move-floating-window` 可用 | 仅 XWayland `ConfigureWindow` 可用 |
| 设尺寸 | IPC `set-window-width/height` 可用 | 窗口自身尺寸；X11 可调 |
| 置顶 | 未做像素验证 | 已验（VM 实际 GPUI 截图） |
| 输入转发 | 并排方案不需要 | 并排方案不需要 |
| 原生 Wayland 定位 | 不行，需要 niri IPC | 不行，需要 XWayland |

### 并排方案剩余风险

1. **GNOME 置顶兜底**：最大化/全屏窗口可能盖住猪；需要明确是接受“面板在普通窗口之上”，还是改用 X11 override/其他策略。
2. **60Hz 用户**：144/240 已达标，但 60Hz 未测；低刷下可能更容易看到掉帧或输入延迟。
3. **焦点**：GPUI 面板和 Bevy 场景是两个窗口；点击不同窗口会切焦点，键盘快捷键归属需要规则。
4. **平铺合成器**：niri 需要 adapter；其他 tiling compositor（sway/hyprland）不一定有同样 IPC，首版只承诺 niri + GNOME XWayland。
5. **缩放/多屏**：XWayland 下窗口物理像素和逻辑像素有偏移（实测 y 偏移来自装饰），需要统一坐标换算。
6. **构建/包体**：Bevy release 编译时间和包体会显著高于纯 GPUI，需要后续优化。

### 等主人的两条决策

1. 60Hz 怎么验：物理 60Hz 显示器，或带真实 vblank 的合成器环境。VM 已确认没有 vblank，不能代替。

60Hz 不解决，G0 不签字，不进入全量面板迁移。

### niri 并排像素量化（2026-12-02 16:05）

目标布局：

- GPUI 面板：x=100, y=100, w=292, h=520
- Bevy 场景：x=408, y=100, w=512, h=512
- 间距：16px（面板右边缘 392，场景左边缘 408）

从 `g0-niri-two-window.png` 逐像素读取：

- 面板内容：x=100..391（292px），y=100..619（520px）
- 场景内容：x=408..919（512px），y=100..611（512px）
- 顶边像素差：0px（两窗 y 都是 100）
- 指定 x 与实测 x 差：面板 0px，场景 0px
- 间距实测：392..407 为背景色，16px
- 场景蓝色焦点环在内容外 4px（x=407、y=96 起），不算内容尺寸误差

旧截图作废原因：上一版两窗都在 [100,100]，画面重叠，且带 niri Hotkeys 浮层；已用本版覆盖。

## 222 piggy-vm：GNOME 60Hz + above 像素代理验证（2026-12-02）

用 `piggy-vm` 而不是主人本机做这两项：

- 通过 Mutter DisplayConfig `ApplyMonitorsConfig` 把 VM 虚拟显示器设为 `1920x1080@60.000`（仅测试 VM，不动主人本机）。
- SSH 会话设置 `XDG_RUNTIME_DIR=/run/user/1000`、`WAYLAND_DISPLAY=wayland-0`、`DISPLAY=:0`、`XAUTHORITY=...` 后，`gnome-screenshot -f` 可用。

### GNOME above 像素代理

用 GTK3 + X11 建两个窗口：

- 红色背景窗 800×600 @ (100,100)
- 米色前景窗 400×300 @ (200,200)，`set_keep_above(true)`

`gnome-screenshot` 像素读取：

```text
(250,250) = #F5F0E3  （前景米色，前景在红窗上面）
(500,500) = #B30000  （背景红色）
```

截图：`docs/notes/g0-gnome-above-test.png`。

说明：这是 **GTK/X11 代理**，不是 GPUI 窗口本身。GPUI 在 GNOME 下也走 XWayland/X11；机制相同，但严格说“GPUI 像素置顶”还差一个能在 VM 里跑的 GPUI 二进制（Arch 构建的 GPUI 需要 GLIBC 2.43，VM 是 2.39，跑不了）。

### 60Hz 状态

- VM 显示已切 60Hz，环境具备。
- Bevy release 二进制同样是 Arch GLIBC 2.43，VM 跑不了。
- 在 VM 里装 Rust 1.97.1 的 rustup 安装被网络/中断打断，未完成；下一步用 Ubuntu 24.04 CI 构建 Bevy spike 产物再拿进 VM 跑 60Hz，避免在 VM 里全量编译。

### 222 VM 60Hz 尝试结果

- 已把 `piggy-vm` 虚拟显示器设为 `1920x1080@60.000`（Mutter DisplayConfig）。
- 用 Ubuntu 24.04 CI 构建的 Bevy spike 在 VM 里跑（llvmpipe Vulkan）：
  - Wayland：p50=4.91ms p95=6.57ms p99=20.66ms
  - XWayland：p50=6.16ms p95=10.20ms p99=15.26ms
- 显示模式是 60Hz，但客户端帧间隔没有被节流到 16.7ms，说明 QEMU/VNC 虚拟显示没有真实 vblank，VM 不能用于 60Hz 帧间隔验收。
- 结论：60Hz 仍需物理 60Hz 显示器或带真实 vblank 的合成器环境；VM 只用于 GNOME above 像素验证。

### VM 上 GPUI 像素置顶（实际，非代理）

- 用 Ubuntu 24.04 CI 构建的 `piggy-gpui` release（`piggy-gpui-linux-x86_64`），scp 到 `piggy-vm`。
- VM 用 XWayland 跑 GPUI；另起一个全屏红色 GTK/X11 背景窗。
- `wmctrl -i -r 0x00a00001 -b add,above` 后，`xprop _NET_WM_STATE` 为 `_NET_WM_STATE_ABOVE, _NET_WM_STATE_FOCUSED`。
- `gnome-screenshot` 截图 `docs/notes/g0-gnome-gpui-above.png`：
  - (200,300) = `#F6EFE2`（GPUI 米色内容）
  - (1000,500) = `#FF0000`（红色背景）
- 结论：**GNOME 下 GPUI 窗口的真实像素置顶已验证**，不需要 portal 或主人肉眼确认。
- 之前的 GTK/X11 代理截图保留为辅助证据，但不再作为唯一依据。

### 60Hz 最终结论

- VM 显示模式已设 `1920x1080@60.000`，但 Bevy 在 VM（llvmpipe）里 p50=4.91ms（Wayland）/6.16ms（XWayland），没有被节流到 16.7ms。
- 说明 QEMU/VNC 虚拟显示没有真实 vblank，VM 不能作为 60Hz 帧间隔验收环境。
- 60Hz 仍需物理 60Hz 显示器或带真实 vblank 的合成器；这是当前 G0 唯一还不满足的硬指标。

### 更新后的 G0 状态（2026-12-02 17:33）

- niri 并排、定位、尺寸、焦点：通过
- GNOME XWayland 定位：通过
- GNOME 像素置顶：**通过**（VM 实际 GPUI 截图）
- 144/240 帧间隔：通过
- 60Hz 帧间隔：未通过（VM 虚拟显示无 vblank）
- 两窗自然焦点/输入、长时间稳定性：未验
- **G0 仍未签字**，但只剩 60Hz 环境和少量交互验证。

## 变更记录：60Hz 延期（主人决定，2026-12-02）

主人决定：**接受 60Hz 未测试，先挂起，其他模块继续**。

来源：2026-12-02 主人本会话直接回复：「我接受60Hz未测试，先挂起来这个其他先做」。

因此：

- G0 标记为 **条件通过（60Hz 延期）**，不是完全通过。
- 已通过：niri 并排/定位/尺寸/焦点、GNOME XWayland 定位、GNOME 实际 GPUI 像素置顶、144/240 release 帧间隔。
- 延期：60Hz 真实帧间隔；必须在 alpha 最终验收前补测，不能从验收清单删除。
- 可以继续：M0.3 核心/存档迁移、M0.4 组件复用清单、M0.5 猪场景、M1 面板迁移。
- 后续阶段汇报里 60Hz 保持“未完成”状态。

## 2026-12-04 M1.144/M1.145 补测

- 60 Hz：GPUI 面板在 222 的 `1024x768@59.92Hz` 下 p50 16.69ms，已跟随刷新率；Bevy 场景仍不阻塞（p50 4.45ms），场景 60Hz 锁帧未通过。
- 74.93 Hz：面板 p50 13.35ms；场景 p50 5.20ms，同样无锁帧。
- 144 Hz：Mutter/QEMU 物理虚拟输出没有 144Hz 模式；Xvfb `1280x800@144Hz` 下 GPUI 面板 p50 6.94ms 通过。场景 Vulkan Fifo 在 Xvfb 下仍不阻塞，只能给软件限帧参考（144 目标 p50 7.01ms / 142.5fps）。
- 尝试 `WGPU_BACKEND=gl` 时 Bevy 报 `Unable to find a GPU`，无法用 GL/GLX 路径拿场景 vsync。
- G0 仍未签字，剩余：场景 60/144 真实显示器锁帧、物理 144Hz 屏、真实 GPU 复测。
- 数据与直方图：`docs/notes/m1.144-frame-pacing.md`、`m1.144-frame-pacing.png/csv`、`m1.145-frame-pacing-144.png/csv`。

## 2026-12-04 M1.146 G0 剩余三项

环境：`piggy-vm` GNOME / XWayland，1280×800，release panel/scene。

### 1. 两窗对齐误差（GNOME XWayland）

启动后用 `wmctrl` 精确设置：

```text
panel: 0x800001  xwininfo 292x416+100+100
scene: 0xc00003  xwininfo 512x512+408+100
```

| 项目 | 目标 | 实测 | 误差 |
| --- | --- | --- | ---: |
| 面板 x / y | 100 / 100 | 100 / 100 | 0 / 0 |
| 场景 x / y | 408 / 100 | 408 / 100 | 0 / 0 |
| 顶边差 | 0 | 100 − 100 | 0 px |
| 水平间距 | 16 | 408 − (100+292) | 16 px |
| 重叠 | 0 | 392 < 408 | 0 px |

截图：`docs/notes/m1.146-align.png`（面板左、场景右，16px 间隙）。

补充：应用自己恢复 `windowX/Y=100/100` 时，GNOME XWayland 实际落在 `(116,82)`，即 `(+16,-18)` WM frame 偏移；要精确对齐需启动后 `ConfigureWindow`/`wmctrl` 校正。

niri 历史数据（2026-12-02，主人机器）：

```text
panel [100,100] 292x520
scene [408,100] 512x512
顶边差 0px；指定 x 与实测 x 差 0px；间距 16px
```

证据：`docs/notes/g0-niri-two-window.png`。本次 222 没有 niri（`command -v niri` 为空），未重跑。

### 2. GNOME `_NET_WM_STATE_ABOVE` 像素置顶

用全屏红色 `xmessage` 覆盖面板，再用 `wmctrl` 给面板加 above：

```text
before: _NET_WM_STATE = (空)
        _NET_CLIENT_LIST_STACKING = [0x800001, 0xc0002f]   # 红窗在上
after:  _NET_WM_STATE = _NET_WM_STATE_ABOVE
        _NET_CLIENT_LIST_STACKING = [0xc0002f, 0x800001]   # 面板在上
```

像素读取（`gnome-screenshot`）：

| 时刻 | 点 (300,300) 面板区 | 点 (800,400) 红窗区 |
| --- | --- | --- |
| before | `#FF0000` 红窗覆盖 | `#FF0000` |
| after | `#F8F8F0` 面板米色 | `#FF0000` |

截图：`m1.146-above-before.png`（红窗全盖面板）、`m1.146-above-after.png`（面板在红窗之上）。

结论：GNOME XWayland 下 `_NET_WM_STATE_ABOVE` 不只是 EWMH 状态，真实像素层级也生效；全屏普通窗口会被面板盖住。

### 3. niri 与 GNOME 行为差异

| 能力 | niri（历史实测） | GNOME / XWayland（本次实测） |
| --- | --- | --- |
| 绝对定位 | IPC `move-floating-window` 可用 | `ConfigureWindow` / `wmctrl` 可用 |
| 尺寸 | IPC `set-window-width/height` 可用 | 由窗口自身尺寸决定；X11 可改 |
| 对齐误差 | 0px（截图量边界） | 0px（xwininfo，wmctrl 精确落位） |
| 应用自恢复位置 | IPC 逻辑坐标直接生效 | 有 `(+16,-18)` WM frame 偏移，需校正 |
| 焦点 | IPC `focus-window` 可用 | 未单独测；并排不需要输入转发 |
| 置顶 | 无 EWMH above；未做像素置顶验证 | `_NET_WM_STATE_ABOVE` + 像素/堆叠证据通过 |
| 原生 Wayland 定位 | 不行，需要 niri IPC adapter | 不行，需要 XWayland |
| 点击穿透/输入转发 | 未测 | 未测 |
| 多显示器 / DPI | 未测 | 未测 |
| 帧间隔 | 嵌套 niri 无 vblank，不能当 60Hz 验收 | 面板 60/144 已测；场景真实 60/144 仍缺 |

差异结论：

- niri 适合“每个窗口都交给 IPC 精确摆位”，但置顶需另找机制；GNOME 的普通 Wayland toplevel 不能绝对定位，必须走 XWayland。
- GNOME XWayland 的窗口坐标带 WM frame 偏移，应用持久化的 `windowX/Y` 不能直接当屏幕坐标；niri IPC 是逻辑坐标，没有这个偏移。
- 两平台都能做到 0px 对齐和 16px 间距；GNOME 需要启动后校正，niri 需要 IPC adapter。

### 4. G0 状态更新

- [x] 两窗对齐误差：GNOME 0px、niri 历史 0px
- [x] GNOME `_NET_WM_STATE_ABOVE` 真实像素置顶：通过
- [x] niri/GNOME 行为差异表：完成
- [ ] 场景真实 60/144Hz 锁帧（见 M1.144/M1.145）
- [ ] 物理 144Hz 屏 + 真实 GPU 复测
- G0 仍未签字；本次补齐的是窗口层，不改变帧间隔缺项。
