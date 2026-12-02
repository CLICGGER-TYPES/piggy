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
{"app_id":"piggy-bevy","is_floating":true,"pos":[100,100],"size":[512,512]}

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
