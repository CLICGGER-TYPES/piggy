use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_onboarding(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let step = self.onboarding_step.min(2);
        let skip = mini_button("onboarding-skip", "跳过", false)
            .on_click(cx.listener(|this, _, window, cx| this.finish_onboarding(true, window, cx)));

        let mut content = panel_content();
        content = content.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .mb(px(8.))
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(theme::TEXT))
                        .child(format!("新手引导 · {}/3", step + 1)),
                )
                .child(skip),
        );

        match step {
            0 => {
                if self.onboarding_input.is_none() {
                    let input =
                        cx.new(|cx| TextField::new(String::new(), "给猪猪起个名字", Some(12), cx));
                    let focus = input.read(cx).focus_handle(cx);
                    window.focus(&focus);
                    self.onboarding_input = Some(input);
                }
                let input = self.onboarding_input.clone().expect("onboarding input");
                content =
                    content
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(8.))
                                .py(px(16.))
                                .child(div().text_size(px(38.)).child("🐷"))
                                .child(
                                    div()
                                        .text_size(px(15.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(theme::TEXT))
                                        .child("先给猪猪起个名字"),
                                )
                                .child(div().w_full().child(input)),
                        )
                        .child(button("onboarding-name-next", "→", "下一步").on_click(
                            cx.listener(|this, _, window, cx| {
                                let typed = this
                                    .onboarding_input
                                    .as_ref()
                                    .map(|input| input.read(cx).content().trim().to_string())
                                    .unwrap_or_default();
                                if !typed.is_empty() {
                                    this.onboarding_name = typed;
                                }
                                this.onboarding_step = 1;
                                this.persist_onboarding_progress(1, window, cx);
                            }),
                        ));
            }
            1 => {
                let options = [
                    ("default", "团子", "🐷"),
                    ("mint", "薄荷", "🌿"),
                    ("detective", "侦探", "🔎"),
                    ("angel", "天使", "😇"),
                ];
                let mut grid = div().grid().grid_cols(2).gap(px(8.)).py(px(10.));
                for (key, label, emoji) in options {
                    let selected = self.onboarding_skin == key;
                    grid = grid.child(
                        div()
                            .id(gpui::SharedString::from(format!("onboarding-skin-{key}")))
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(3.))
                            .p(px(9.))
                            .rounded(px(14.))
                            .border_2()
                            .border_color(if selected {
                                rgb(theme::PRIMARY)
                            } else {
                                rgb(theme::BORDER_LIGHT)
                            })
                            .bg(if selected {
                                rgb(theme::PRIMARY_SOFT)
                            } else {
                                rgb(theme::BG_INPUT)
                            })
                            .cursor_pointer()
                            .child(div().text_size(px(28.)).child(emoji))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::BOLD)
                                    .child(label),
                            )
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.onboarding_skin = key.to_string();
                                this.persist_onboarding_progress(1, window, cx);
                            })),
                    );
                }
                content = content
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(4.))
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child("挑一个初始外观"),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(theme::TEXT_2))
                                    .child("之后还可以在换肤里换"),
                            ),
                    )
                    .child(grid)
                    .child(
                        div()
                            .flex()
                            .gap(px(6.))
                            .child(mini_button("onboarding-back", "上一步", false).on_click(
                                cx.listener(|this, _, window, cx| {
                                    this.onboarding_step = 0;
                                    window.resize(size(
                                        px(this.panel_width()),
                                        px(this.height_for()),
                                    ));
                                    cx.notify();
                                }),
                            ))
                            .child(button("onboarding-skin-next", "→", "下一步").on_click(
                                cx.listener(|this, _, window, cx| {
                                    this.onboarding_step = 2;
                                    window.resize(size(
                                        px(this.panel_width()),
                                        px(this.height_for()),
                                    ));
                                    cx.notify();
                                }),
                            )),
                    );
            }
            _ => {
                content =
                    content
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(6.))
                                .py(px(10.))
                                .child(div().text_size(px(34.)).child("🐷"))
                                .child(
                                    div()
                                        .text_size(px(15.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(theme::TEXT))
                                        .child("基本操作"),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(5.))
                                .p(px(10.))
                                .rounded(px(12.))
                                .bg(rgb(theme::BG_INPUT))
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(rgb(theme::TEXT_BODY))
                                        .child("• 点图标打开状态、背包、商店、钓鱼"),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(rgb(theme::TEXT_BODY))
                                        .child("• 背包里喂食、洗澡、陪玩"),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(rgb(theme::TEXT_BODY))
                                        .child("• 设置里调面板、气泡和鱼篓"),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .gap(px(6.))
                                .mt(px(8.))
                                .child(mini_button("onboarding-back2", "上一步", false).on_click(
                                    cx.listener(|this, _, window, cx| {
                                        this.onboarding_step = 1;
                                        this.persist_onboarding_progress(1, window, cx);
                                    }),
                                ))
                                .child(button("onboarding-finish", "✓", "开始").on_click(
                                    cx.listener(|this, _, window, cx| {
                                        this.finish_onboarding(false, window, cx);
                                    }),
                                )),
                        );
            }
        }

        content
    }
}
