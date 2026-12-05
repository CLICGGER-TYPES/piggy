# M2 Wayland 窗口定位 / 隐藏

日期：2026-12-04

## 结论

- 原生 Wayland 下托盘「隐藏面板 / 显示面板」已可用：
  - 隐藏：GPUI 把窗口 resize 到 1×1（不再走 `wmctrl`）
  - 显示：恢复隐藏前尺寸并 `activate_window`
- X11 回归仍走原 `wmctrl` 1×1 / 恢复路径。
- GNOME Wayland 不支持应用绝对定位：请求 `(500,300)` 实测仍落在约 `(116,82)`。当前策略是交给合成器摆放；精确位置继续用 XWayland，或 niri IPC。
- 新增 niri 位置适配：检测到 `NIRI_SOCKET` 时调用 `niri msg action move-floating-window -x/-y`；222 无 niri，未实测。

## 实现

- `tray.rs`
  - 新增 `TrayAction::{Show,Hide}` 队列。
  - `WAYLAND_DISPLAY` 存在时，托盘回调只入队，不再调用 X11 `wmctrl`。
- `app.rs`
  - 新增 200ms 的窗口控制循环：取出动作后
    - Hide：记录当前 `window.bounds().size`，`window.resize(1×1)`
    - Show：恢复尺寸，`window.activate_window()`
- `restore_window_position`
  - 原生 Wayland：不再启动 x11rb/wmctrl；有 `NIRI_SOCKET` 则走 niri IPC，否则打印一次“由合成器控制位置”。
- X11 分支保持不变。

## 222 验证

环境：GNOME Wayland，release panel SHA `d573611e1b6a4331738d9be50721d06de1b3d04a1faf223c46b00b28ca8d5d19`。

### 原生 Wayland 启动

- `DISPLAY` 未设置，`WAYLAND_DISPLAY=wayland-0`
- 进程启动正常；`xwininfo` 中无 piggy-panel，确认不是 XWayland
- 截图：`docs/notes/m2-wayland-start.png`

### 隐藏 / 显示

通过 SNI D-Bus 菜单触发「隐藏面板 / 显示面板」：

- 隐藏后截图：面板从屏幕消失，只剩桌面背景
- 显示后截图：面板恢复 292×416，位置与隐藏前一致
- `piggy.tray.log`：

  ```text
  hide callback
  wayland hide queued
  show callback
  wayland show queued
  ```

截图：`m2-wayland-hidden.png`、`m2-wayland-shown.png`

### X11 回归

`WAYLAND_DISPLAY` 未设置，`DISPLAY=:0`：

```text
隐藏：292x416 -> 1x1
显示：1x1 -> 292x416
```

## 定位限制

| 合成器 | 定位方式 | 结果 |
| --- | --- | --- |
| GNOME Wayland | 无绝对定位协议 | 请求 `(500,300)` 实测约 `(116,82)`；合成器摆放 |
| niri | `niri msg action move-floating-window` | 代码已接入，222 无 niri，未实测 |
| XWayland | `wmctrl` / ConfigureWindow | 已验，精确到 0px |

- 没有使用 `zwlr_layer_shell`：GNOME Mutter 不支持 wlr-layer-shell，且 GPUI 0.2 没有 layer-shell 后端。
- 隐藏采用 1×1 resize，不是 unmap/minimize；窗口仍在合成器里，只是不可见。这样显示时不需要 Wayland 的 unminimize（协议没有该请求），实际测试可恢复。

## 后续

- 在 niri 26.04 真机验证 `NIRI_SOCKET` 适配和 `app_id=piggy` 的 move/reflow。
- 若 GNOME 必须精确位置，保留 XWayland 启动路径，或另做 GNOME Shell extension。
- 场景窗口（Bevy）的 Wayland 层级已测：纯 Wayland 下 winit 忽略 `WindowLevel::AlwaysOnTop`，场景按普通 toplevel 堆叠；代码已改为 Wayland `Normal` + 合成器定位、X11 保持 `AlwaysOnTop`；Wayland 透明底用 `PreMultiplied` 修复。详见 `m2.2-scene-wayland.md`。

## 验证

- panel artifact `47298063295`，SHA `d573611e…`
- code CI `47298071353` 绿
- 222 原生 Wayland + X11 回归均通过
- 未改 VERSION、未推 tag、未重打发布包
