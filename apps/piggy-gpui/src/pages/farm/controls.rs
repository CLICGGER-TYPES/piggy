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
    pub(super) fn scoreboard(
        &self,
        f: &Farm,
        _season: &str,
        _sky: &str,
        big: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let wallet = row()
            .h(px(30.))
            .px(px(10.))
            .rounded_full()
            .bg(rgb(0xfff8e3))
            .border_1()
            .border_color(rgb(0xc8b896))
            .child(farm_art("coin.webp", 18.))
            .child(format!("菜币 {}", self.view.coins));
        let mut bar = at(
            0.,
            0.,
            if big { 900. } else { 292. },
            if big { 90. } else { 73. },
        );
        if big {
            bar = bar
                .child(
                    at(16., 16., 868., 42.)
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            row()
                                .gap(px(8.))
                                .child(
                                    button("farm-back-big", "‹", 30.)
                                        .on_click(cx.listener(Self::back_click)),
                                )
                                .child(
                                    div()
                                        .font_weight(FontWeight::BOLD)
                                        .text_size(px(20.))
                                        .child("菜园"),
                                ),
                        )
                        .child(at(774., 16., 110., 30.).child(wallet)),
                )
                .child(
                    at(18., 60., 320., 22.)
                        .font_weight(FontWeight::BOLD)
                        .child("点空地种点新菜。"),
                );
        } else {
            let header = at(16., 11., 260., 31.)
                .flex()
                .items_center()
                .justify_between()
                .child(
                    row()
                        .gap(px(7.))
                        .child(
                            button("farm-back", "‹", 27.).on_click(cx.listener(Self::back_click)),
                        )
                        .child(farm_art("paper-glove.png", 22.))
                        .child(
                            div()
                                .font_weight(FontWeight::BOLD)
                                .text_size(px(17.))
                                .child("菜园"),
                        ),
                );
            bar = bar
                .child(header)
                .child(at(126., 11., 52., 30.).child(self.launch_big(cx)))
                .child(at(181., 11., 105., 30.).child(wallet))
                .child(
                    at(18., 49., 260., 20.)
                        .font_weight(FontWeight::BOLD)
                        .child("点空地种点新菜。"),
                );
        }
        let _ = f;
        bar
    }

    pub(super) fn toolbar(&self, _f: &Farm, _now: i64, big: bool, cx: &mut Context<Self>) -> Div {
        let y = if big { 505. } else { 355. };
        let width = if big { 400. } else { 264. };
        let icon_size = if big { 82. } else { 78. };
        at(if big { 250. } else { 14. }, y, width, 90.)
            .border_t_1()
            .border_color(rgb(0xe6dcc6))
            .flex()
            .items_center()
            .justify_between()
            .child(
                small_action("farm-tools", "工具", "paper-glove", icon_size).on_click(
                    cx.listener(move |this, _, _, cx| this.show_store(Tab::Tools, big, cx)),
                ),
            )
            .child(
                small_action("farm-bag", "背包", "paper-backpack", icon_size).on_click(
                    cx.listener(move |this, _, _, cx| this.show_store(Tab::Barn, big, cx)),
                ),
            )
            .child(
                small_action("farm-shop", "商店", "paper-shop", icon_size).on_click(
                    cx.listener(move |this, _, _, cx| this.show_store(Tab::Seeds, big, cx)),
                ),
            )
    }
}
fn small_action(
    id: &'static str,
    label: &'static str,
    icon: &'static str,
    width: f32,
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
        farm_art(&format!("{icon}.png"), 25.)
    };
    div()
        .id(id)
        .w(px(width))
        .h(px(58.))
        .flex_none()
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(1.))
        .rounded(px(22.))
        .border_2()
        .border_color(rgb(0xcbbd9d))
        .bg(rgb(0xfff6e5))
        .text_color(rgb(if main { 0xffffff } else { 0x6b4a2b }))
        .text_size(px(14.))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0xffe7d5ad)))
        .child(artwork)
        .child(label)
}
