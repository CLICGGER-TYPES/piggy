# M2.1 Linux 降级路径与依赖预检

日期：2026-12-04

## 降级矩阵

| 缺失项 | 影响 | 当前行为 |
| --- | --- | --- |
| `wmctrl`（X11） | 托盘隐藏/显示、精确位置 | 隐藏/显示回退到 GPUI `resize(1×1)` / 恢复尺寸；位置仍尝试 x11rb ConfigureWindow |
| `notify-send` | 系统通知 | `Notifier` 返回 `Fallback`，应用内气泡提示 |
| `xdg-desktop-portal` | 本地头像文件选择器 | 选择器打开失败，应用内提示；内置头像/裁剪路径仍可用 |
| GNOME AppIndicator 扩展 | 顶栏托盘 | tray spawn/菜单不可用，写入 `piggy.tray.log`；面板本身可运行 |
| Wayland 合成器无绝对定位 | 窗口位置 | 交合成器摆放；niri 有 `NIRI_SOCKET` 时走 IPC |

## 依赖预检

`scripts/check-linux-deps.sh` 保留原有库/DISPLAY 检查，并新增可选工具提示：

```text
piggy: 可选工具缺失： wmctrl notify-send xdg-desktop-portal

应用会降级运行：
  - 无 wmctrl：X11 隐藏/显示改用 GPUI 1x1 resize
  - 无 notify-send：通知降级为应用内气泡
  - 无 xdg-desktop-portal：本地头像文件选择器不可用

Ubuntu/Debian 安装命令：
  sudo apt-get install -y wmctrl libnotify-bin xdg-desktop-portal
```

- 即使可选工具缺失也 `exit 0`，不阻断启动。
- 必需运行库缺失仍 `exit 1` 并给 apt 命令。
- `make accept-ci` 增加 `sh -n scripts/check-linux-deps.sh` 语法检查。

## 222 验证

### wmctrl 失败时回退

用 `PATH=/home/z/fakebin:$PATH` 注入一个总是 `exit 1` 的 `wmctrl`：

```text
hide callback -> target window ... visible=false
wmctrl ... status=1 stderr=fake-wmctrl-fail
piggy: X11 hide failed (...); falling back to 1x1 resize
显示：同样的错误后 fallback resize restore
```

`xwininfo`：

```text
隐藏：1x1+116+82
显示：292x416+116+82
```

说明 X11 在没有可用 wmctrl 时仍能隐藏/恢复。

### 预检缺工具输出

用只包含 `sh/ldd/awk/sort/tr/pgrep` 等必要命令、不含 `wmctrl/notify-send/xdg-desktop-portal` 的 `PATH`：

```text
piggy: 可选工具缺失： wmctrl notify-send xdg-desktop-portal
...
EXIT=0
```

## 边界

- 本次只改 panel；发布包仍是上一版，未重打。
- 位置回退只做到 X11 ConfigureWindow；GNOME Wayland 绝对定位仍不支持。
- `wmctrl` 缺失时托盘隐藏依赖 GPUI resize，不是 unmap/minimize。
- 可选工具提示只覆盖 Linux；Windows/macOS 仍挂起。

## 验证

- panel artifact `47301165987`，SHA `3f3ddfdfca7901b8119f36debb6ddec5f24a4783b86d3bac504590c5f87d7758`
- code CI `47301172574` 绿
- 222 fake-wmctrl 回退 + 预检输出通过
- fmt / clippy / 结构门禁通过
