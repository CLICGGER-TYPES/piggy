//! GPUI shell spike for M0.2. The real panel UI lands after G0.

use gpui::{
    App, Application, Bounds, Context, Render, TitlebarOptions, Window, WindowBounds,
    WindowOptions, div, prelude::*, px, rgb, size,
};

struct PiggyShell;

impl Render for PiggyShell {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .justify_center()
            .items_center()
            .gap_2()
            .bg(rgb(0xf6efe2))
            .text_color(rgb(0x3d3428))
            .child(div().text_xl().child("piggy"))
            .child(div().text_sm().child("GPUI + Bevy spike"))
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(292.), px(520.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("piggy".into()),
                    ..Default::default()
                }),
                app_id: Some("piggy".into()),
                ..Default::default()
            },
            |_, cx| cx.new(|_| PiggyShell),
        )
        .expect("open piggy window");
        cx.activate(true);
    });
}
