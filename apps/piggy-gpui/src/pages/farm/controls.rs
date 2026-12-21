use super::*;

fn button(key: &'static str, label: &'static str, w: f32) -> gpui::Stateful<Div> {
    row()
        .id(key)
        .w(px(w))
        .h(px(30.))
        .text_size(px(12.))
        .bg(rgb(0xffedbc))
        .border_1()
        .border_color(rgb(0xb77431))
        .rounded(px(11.))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0xffd278)))
        .child(label)
}
impl PiggyPanel {
    fn launch_big(&self, cx: &mut Context<Self>) -> impl IntoElement {
        button("farm-pop", "大农场", 62.)
            .bg(rgb(0x4f882d))
            .text_color(rgb(0xffffff))
            .hover(|s| s.bg(rgb(0x689b41)))
            .on_click(cx.listener(|_, _, _, cx| {
                // The big farm is a separate client-decorated window. Hide the
                // tray panel after opening it so the old small farm cannot be
                // left visible behind the scene.
                cx.defer(|cx| {
                    crate::desktop::open_extension_game(AppKey::Farm, cx);
                    crate::desktop::hide_panel(cx);
                })
            }))
    }

    fn wallet(&self) -> Div {
        row()
            .h(px(32.))
            .px(px(12.))
            .gap(px(5.))
            .rounded_full()
            .bg(rgb(0xfff8e3))
            .border_1()
            .border_color(rgb(0xc8b896))
            .text_size(px(12.))
            .child(farm_art("coin.webp", 18.))
            .child(format!("菜币 {}", self.view.coins))
    }

    pub(super) fn big_topbar(&self, cx: &mut Context<Self>) -> Div {
        div()
            .w_full()
            .h(px(50.))
            .flex_none()
            .px(px(24.))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        button("farm-back-big", "‹", 32.)
                            .on_click(cx.listener(|_, _, window, _| window.remove_window())),
                    )
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(20.))
                            .child("菜园"),
                    ),
            )
            .child(self.wallet())
    }

    pub(super) fn big_goal(&self) -> Div {
        div()
            .w(px(840.))
            .h(px(20.))
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .font_weight(FontWeight::BOLD)
            .child("点空地种点新菜。")
            .on_mouse_down(gpui::MouseButton::Left, |_, window, _| {
                window.start_window_move()
            })
    }

    pub(super) fn scoreboard(
        &self,
        _f: &Farm,
        _season: &str,
        _sky: &str,
        _big: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let wallet = row()
            .h(px(30.))
            .px(px(8.))
            .gap(px(4.))
            .rounded_full()
            .bg(rgb(0xfff8e3))
            .border_1()
            .border_color(rgb(0xc8b896))
            .text_size(px(11.5))
            .child(farm_art("coin.webp", 16.))
            .child(format!("菜币 {}", self.view.coins));
        let header = at(14., 11., 104., 31.).flex().items_center().child(
            row()
                .gap(px(7.))
                .child(button("farm-back", "‹", 27.).on_click(cx.listener(Self::back_click)))
                .child(farm_art("paper-glove.png", 22.))
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(17.))
                        .child("菜园"),
                ),
        );
        at(0., 0., 292., 73.)
            .child(header)
            // Keep the two pills optically separate so the header can breathe.
            .child(at(118., 11., 62., 30.).child(self.launch_big(cx)))
            .child(at(187., 11., 96., 30.).child(wallet))
            .child(
                at(18., 49., 260., 20.)
                    .font_weight(FontWeight::BOLD)
                    .child("点空地种点新菜。"),
            )
    }

    pub(super) fn toolbar(&self, _f: &Farm, _now: i64, big: bool, cx: &mut Context<Self>) -> Div {
        if big {
            return div()
                .w(px(840.))
                .h(px(62.))
                .flex_none()
                .mt(px(8.))
                .flex()
                .items_center()
                .justify_center()
                .gap(px(20.))
                .child(
                    action_button("farm-tools", "工具", "paper-glove", 146., 58., 27.).on_click(
                        cx.listener(move |this, _, _, cx| this.show_store(Tab::Tools, big, cx)),
                    ),
                )
                .child(
                    action_button("farm-bag", "背包", "paper-backpack", 146., 58., 27.).on_click(
                        cx.listener(move |this, _, _, cx| this.show_store(Tab::Barn, big, cx)),
                    ),
                )
                .child(
                    action_button("farm-shop", "商店", "paper-shop", 146., 58., 27.).on_click(
                        cx.listener(move |this, _, _, cx| this.show_store(Tab::Seeds, big, cx)),
                    ),
                );
        }
        // Keep the 292x472 small farm canvas fully visible.
        at(14., 355., 264., 90.)
            .border_t_1()
            .border_color(rgb(0xe7dac0))
            .pt(px(7.))
            .flex()
            .items_center()
            .justify_between()
            .child(
                action_button("farm-tools", "工具", "paper-glove", 78., 58., 25.).on_click(
                    cx.listener(move |this, _, _, cx| this.show_store(Tab::Tools, big, cx)),
                ),
            )
            .child(
                action_button("farm-bag", "背包", "paper-backpack", 78., 58., 25.).on_click(
                    cx.listener(move |this, _, _, cx| this.show_store(Tab::Barn, big, cx)),
                ),
            )
            .child(
                action_button("farm-shop", "商店", "paper-shop", 78., 58., 25.).on_click(
                    cx.listener(move |this, _, _, cx| this.show_store(Tab::Seeds, big, cx)),
                ),
            )
    }
}
fn action_button(
    id: &'static str,
    label: &'static str,
    icon: &'static str,
    width: f32,
    height: f32,
    icon_size: f32,
) -> gpui::Stateful<Div> {
    let main = icon == "ui-main";
    let artwork = if main {
        // ui-main is a complete turquoise button skin.  The other two assets
        // are transparent action icons and should stay compact.
        div()
            .absolute()
            .inset_0()
            .child(art(&format!("{icon}.webp"), width, 58.))
            .into_any_element()
    } else {
        farm_art(&format!("{icon}.png"), icon_size)
    };
    div()
        .id(id)
        .w(px(width))
        .h(px(height))
        .flex_none()
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(1.))
        .rounded(px(18.))
        .border_1()
        .border_color(rgb(0xe2d5bc))
        .bg(rgb(0xfffbf1))
        .shadow(vec![theme::tile_shadow(2.)])
        .text_color(rgb(if main { 0xffffff } else { 0x6b4a2b }))
        .text_size(px(14.))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0xffe7d5ad)))
        .child(artwork)
        .child(label)
}
