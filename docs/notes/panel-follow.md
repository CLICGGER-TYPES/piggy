# 桌宠面板跟随

GPUI 0.2.2 在 Wayland 上为 `WindowKind::PopUp` 创建的仍是 `xdg_toplevel`。Mutter 自行定位普通顶层窗，客户端无法取得桌宠的绝对位置。单窗动态布局能让两块内容一起拖动，扩窗时仍缺少可靠的屏幕坐标来保持桌宠锚点和避让上下边缘。

默认桌宠模式使用两种平台原语。

- Wayland 把面板映射为桌宠的原生 `xdg_popup`。位置器以立绘和当前气泡外沿加 10px 为锚点，由合成器作垂直翻转、水平滑移和必要的高度约束。拖动期间位置器的 reactive 标记让 Mutter 同步更新弹窗；子页切换使用 `reposition`。弹窗保持无全局指针抓取，父窗的本地键盘和输入法事件转交给面板。桌宠和面板都用精确输入区域。 [xdg-shell 协议](https://wayland.app/protocols/xdg-shell) · [Mutter 弹窗实现](https://raw.githubusercontent.com/GNOME/mutter/main/src/wayland/meta-wayland-xdg-shell.c)
- X11 按桌宠实时窗口位置与桌面工作区计算面板位置。依次尝试上方、下方、横向空侧。空间小到无法容纳完整高度时，选择空余较长的一侧并保持内容可滚动。X Shape 只让桌宠轮廓和面板圆角区域接收点击。
- 面板打开后仍沿用共享 GPUI 实体和各子页原有的宽高逻辑。点击外部收起生效时，焦点转到另一扇同组窗会保留面板。`--panel-only` 保留独立面板位置和行为。

仓库固定使用 vendored GPUI 0.2.2。原版源码独立提交，局部变更集中于 Wayland 弹窗、输入区域与焦点路由。
