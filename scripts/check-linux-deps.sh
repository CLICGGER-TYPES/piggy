#!/bin/sh
# Preflight check for the packaged Linux binaries.
set -eu

BIN=${1:-}
if [ -z "$BIN" ] || [ ! -x "$BIN" ]; then
    echo "piggy: 启动检查失败：找不到可执行文件 $BIN" >&2
    exit 1
fi

if [ -z "${DISPLAY:-}" ] && [ -z "${WAYLAND_DISPLAY:-}" ]; then
    echo "piggy: 未检测到图形会话（DISPLAY / WAYLAND_DISPLAY 均未设置）。" >&2
    echo "请在桌面会话中启动，或设置正确的 DISPLAY。" >&2
    exit 1
fi

if command -v ldd >/dev/null 2>&1; then
    MISSING=$(ldd "$BIN" 2>/dev/null | awk '/not found/{print $1}' | sort -u | tr '\n' ' ')
    if [ -n "$MISSING" ]; then
        cat >&2 <<EOF
piggy: 缺少运行库：$MISSING

Ubuntu/Debian 安装命令：
  sudo apt-get update
  sudo apt-get install -y \\
    libc6 libgcc-s1 libx11-6 libxcb1 libxcb-xkb1 \\
    libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \\
    libasound2t64 libudev1 libfontconfig1 libfreetype6 \\
    libvulkan1 mesa-vulkan-drivers libgl1 libegl1 \\
    fonts-dejavu-core fonts-noto-cjk

Ubuntu 22.04 请把 libasound2t64 换成 libasound2。
EOF
        exit 1
    fi
fi

MISSING_TOOLS=""
if [ -n "${DISPLAY:-}" ] && [ -z "${WAYLAND_DISPLAY:-}" ]; then
    command -v wmctrl >/dev/null 2>&1 || MISSING_TOOLS="$MISSING_TOOLS wmctrl"
fi
command -v notify-send >/dev/null 2>&1 || MISSING_TOOLS="$MISSING_TOOLS notify-send"
if ! command -v xdg-desktop-portal >/dev/null 2>&1 && ! pgrep -x xdg-desktop-portal >/dev/null 2>&1; then
    MISSING_TOOLS="$MISSING_TOOLS xdg-desktop-portal"
fi

if [ -n "$MISSING_TOOLS" ]; then
    cat >&2 <<EOF
piggy: 可选工具缺失：$MISSING_TOOLS

应用会降级运行：
  - 无 wmctrl：X11 隐藏/显示改用 GPUI 1x1 resize
  - 无 notify-send：通知降级为应用内气泡
  - 无 xdg-desktop-portal：本地头像文件选择器不可用

Ubuntu/Debian 安装命令：
  sudo apt-get install -y wmctrl libnotify-bin xdg-desktop-portal
EOF
fi
