use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_skins(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.route = Route::Home;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });

        let mut entries: Vec<(String, String, String, String, String, bool)> = vec![(
            "default".to_string(),
            "默认小猪".to_string(),
            "🐷".to_string(),
            "熟悉的小猪。".to_string(),
            "dsh-piggy".to_string(),
            true,
        )];
        for skin in SKINS {
            let unlocked = if skin.source == "职业解锁" {
                self.dex_acquired(DexSection::Skins, skin.key).is_some()
            } else {
                true
            };
            entries.push((
                skin.key.to_string(),
                skin.label.to_string(),
                skin.emoji.to_string(),
                skin.description.to_string(),
                skin.source.to_string(),
                unlocked,
            ));
        }
        for skin in &self.view.custom_skins {
            entries.push((
                skin.key.clone(),
                skin.label.clone(),
                skin.emoji.clone(),
                skin.description.clone(),
                format!("玩家 · {}", skin.author),
                true,
            ));
        }

        let unlocked_count = entries.iter().filter(|entry| entry.5).count();
        let mut list = div().flex().flex_col();
        for (key, label, emoji, description, source, unlocked) in entries {
            let current = self.view.current_skin == key;
            let control = if current {
                div()
                    .flex_none()
                    .px(px(7.))
                    .py(px(3.))
                    .rounded(px(50.))
                    .border_2()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .bg(rgb(theme::PRIMARY))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(gpui::white())
                    .child("使用中")
                    .into_any_element()
            } else if !unlocked {
                div()
                    .flex_none()
                    .px(px(7.))
                    .py(px(3.))
                    .rounded(px(50.))
                    .border_2()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .bg(rgb(theme::BG_DISABLED))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT_DISABLED))
                    .child("🔒 职业解锁")
                    .into_any_element()
            } else {
                let key = key.clone();
                mini_button(
                    gpui::SharedString::from(format!("skin-use-{key}")),
                    "使用",
                    true,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_skin_change(&key, window, cx);
                }))
                .into_any_element()
            };
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .py(px(6.))
                    .border_b(px(1.5))
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .border_dashed()
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(34.))
                            .rounded(px(10.))
                            .bg(if unlocked {
                                rgb(TileColor::Purple.hex())
                            } else {
                                rgb(theme::BG_DISABLED)
                            })
                            .opacity(if unlocked { 1. } else { 0.5 })
                            .child(div().text_size(px(18.)).child(emoji)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(label),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(if unlocked {
                                        if description.is_empty() {
                                            source
                                        } else {
                                            format!("{description} · {source}")
                                        }
                                    } else {
                                        "完成对应职业工作后解锁".to_string()
                                    }),
                            ),
                    )
                    .child(control),
            );
        }

        let mut avatar_choices = div().flex().items_center().gap(px(3.));
        for emoji in ["🐷", "🐖", "🐽", "👑", "🐹"] {
            avatar_choices = avatar_choices.child(
                mini_button(
                    gpui::SharedString::from(format!("avatar-{emoji}")),
                    emoji,
                    self.view.avatar_kind == "emoji" && self.view.avatar_value == emoji,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_avatar_builtin(emoji, window, cx);
                })),
            );
        }
        avatar_choices = avatar_choices.child(
            mini_button("avatar-pick-local", "本地图片", false)
                .on_click(cx.listener(|this, _, _, cx| this.pick_avatar_image(cx))),
        );
        let avatar_block = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .mb(px(6.))
            .child(
                div()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(48.))
                    .rounded(px(13.))
                    .bg(rgb(theme::BG_INPUT))
                    .border_2()
                    .border_color(rgb(0xd4c4a8))
                    .child(self.avatar_inner(42.)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight(700.))
                            .text_color(rgb(theme::TEXT))
                            .child("头像"),
                    )
                    .child(avatar_choices),
            );

        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
            .child(avatar_block)
            .child(app_header(
                "🎨",
                "换肤",
                Some(
                    format!(
                        "{} / {}",
                        unlocked_count,
                        self.view.custom_skins.len() + SKINS.len() + 1
                    )
                    .into(),
                ),
                on_back,
            ))
            .child(
                div()
                    .mb(px(4.))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child("换肤会写回 piggy.save.json；形态优先显示。"),
            )
            .child(list)
    }
}
