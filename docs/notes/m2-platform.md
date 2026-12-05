# M2.0 平台抽象与测试骨架

日期：2026-12-04

## 结构

新增 `apps/piggy-gpui/src/platform.rs`：

```text
Platform::detect()
├── kind = X11 | Wayland（由 WAYLAND_DISPLAY 判断）
├── window: Arc<dyn WindowOps>
├── notify: Arc<dyn NotifyOps>
├── autostart: Arc<dyn AutostartOps>
└── tray: Arc<dyn TrayOps>
```

| Trait | X11 实现 | Wayland 实现 | 接入点 |
| --- | --- | --- | --- |
| `WindowOps` | `wmctrl` 1×1 隐藏/恢复、x11rb 定位 | GPUI `resize(1×1)` / 恢复尺寸 + `activate_window` | 托盘动作循环、启动位置恢复 |
| `NotifyOps` | `notify-send` | `notify-send` | `Notifier::notify` |
| `AutostartOps` | XDG `.desktop` | XDG `.desktop` | 设置页「开机自启」 |
| `TrayOps` | ksni 菜单动作入队 | ksni 菜单动作入队 | 托盘回调 |

- 托盘菜单现在只入队 `TrayAction::{Show,Hide}`；由 GPUI 主线程每 200ms 取出并交给 `WindowOps`，X11/Wayland 各自执行。
- Wayland 定位：`restore_position` 检测 `NIRI_SOCKET` 时调用 `niri msg action move-floating-window`；没有 niri 时由合成器摆放，不调用 wmctrl/x11rb。
- 通知/自启两个后端目前共享同一 Linux 实现，但入口已按平台切换，后续可独立替换。

## 单测

`platform::tests`：

- `platform_kind_from_env_is_explicit`：X11/Wayland 检测
- `both_backends_expose_the_same_tray_queue`：两个 TrayOps 都能入队/取出
- `notification_command_is_shared_by_both_backends`：notify-send 参数构造

CI acceptance 已加入 `platform::tests` 到 `make accept-ci`。

## 222 验证

### X11

用 `pkg-m152`（平台抽象 panel）跑验收脚本：

```text
tray:      tooltip ok, hide 1x1, show 292x416, quit ok
notify:    quiet minute=720, outside quiet sent/fallback
autostart: write/remove ok
```

`xwininfo`：隐藏 1×1，显示 292×416，行为与 M2 之前一致。

### Wayland

`DISPLAY` 未设置，`WAYLAND_DISPLAY=wayland-0`，`PIGGY_X=500 PIGGY_Y=300`：

- 进程启动正常，`xwininfo` 无 piggy-panel（确认非 XWayland）
- 托盘隐藏：面板消失
- 托盘显示：恢复 292×416，位置与隐藏前一致
- 位置请求仍被忽略：实际约 `(116,82)`；GNOME 无绝对定位协议

截图：`m2-platform-wayland-start.png`、`m2-platform-wayland-hidden.png`、`m2-platform-wayland-shown.png`

## 边界

- Wayland 隐藏是 1×1 resize，不是 unmap/minimize；窗口仍在合成器
- GNOME 绝对定位仍不支持；niri adapter 未在真机验证
- 通知/自启的 X11/Wayland 实现目前是薄包装，真正差异主要在窗口/托盘
- 场景窗口（Bevy）不复用 GPUI 的 `WindowOps`；它有自己的 `ScenePlatform` 策略（`apps/piggy-scene/src/platform.rs`），见 `m2.2-scene-wayland.md`
- 未改默认 X11 行为；未推 tag、未重打 v0.1.1

## 验证

- panel artifact `47299762958`，SHA `e56e59ca0a8d68e5e6cc94e66721115f0794120bfe1e3d6acaeaadafb471e79c`
- code CI `47299769650` 绿
- `piggy-gpui` 96 单测
- fmt / clippy / 结构门禁通过
