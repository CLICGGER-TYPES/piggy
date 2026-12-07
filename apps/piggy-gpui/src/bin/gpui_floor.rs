//! M4.1 RSS attribution: minimal GPUI transparent window (no UI, no bundled
//! emoji font). Measurement tool only; not part of the release package.

use gpui::{
    App, AppContext, Application, Bounds, Context, IntoElement, Render, Window,
    WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowOptions, div, point, px,
    size,
};

struct Floor;

impl Render for Floor {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

fn main() {
    piggy_core::gpu::prefer_integrated_vulkan();
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::new(point(px(200.0), px(150.0)), size(px(292.0), px(334.0)));
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                focus: true,
                show: true,
                is_movable: true,
                is_resizable: false,
                window_background: WindowBackgroundAppearance::Transparent,
                window_decorations: Some(WindowDecorations::Client),
                app_id: Some("piggy-gpui-floor".into()),
                ..Default::default()
            },
            |window, cx| {
                window.request_decorations(WindowDecorations::Client);
                cx.new(|_| Floor)
            },
        )
        .expect("open floor window");
    });
}
