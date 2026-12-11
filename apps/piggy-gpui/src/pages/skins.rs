use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_skins(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.route = Route::Home;
            this.resize_panel(window, cx);
            cx.notify();
        });

        let mut entries: Vec<(String, String, String, String, String, bool)> = vec![(
            "default".to_string(),
            "默认小猪".to_string(),
            "🐷".to_string(),
            "熟悉的小猪。".to_string(),
            "内置".to_string(),
            true,
        )];
        for skin in &self.view.custom_skins {
            entries.push((
                skin.key.clone(),
                skin.label.clone(),
                skin.emoji.clone(),
                if skin.scenes.len() > 1 {
                    format!("{} · {} 个动作", skin.description, skin.scenes.len())
                } else {
                    skin.description.clone()
                },
                format!("玩家 · {}", skin.author),
                true,
            ));
        }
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

        let unlocked_count = entries.iter().filter(|entry| entry.5).count();
        let mut list = div().flex().flex_col().flex_none().gap(px(7.));
        for (key, label, emoji, description, source, unlocked) in entries {
            let current = self.view.current_skin == key;
            let art = Self::custom_skin_art_path(&key)
                .map(gpui::ImageSource::from)
                .or_else(|| super::skin_art::embedded_path(&key).map(Into::into));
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
                    .child("未解锁")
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
            let art_box: AnyElement = if let Some(path) = art {
                gpui::img(path)
                    .size(px(48.))
                    .grayscale(!unlocked)
                    .object_fit(gpui::ObjectFit::Contain)
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(1.))
                    .child(emoji_span(emoji.clone(), 20.))
                    .into_any_element()
            };
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(9.))
                    .min_h(px(62.))
                    .flex_none()
                    .py(px(7.))
                    .rounded(px(14.))
                    .border_2()
                    .border_color(rgb(if current {
                        0x9db0d6
                    } else {
                        theme::BORDER_LIGHT
                    }))
                    .bg(rgb(if current { 0xeaf1fb } else { theme::BG_INPUT }))
                    .shadow(vec![theme::soft_shadow()])
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(48.))
                            .opacity(if unlocked { 1. } else { 0.48 })
                            .child(art_box),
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
                                    .child(emoji_label(
                                        if unlocked {
                                            format!("{emoji} {label}")
                                        } else {
                                            format!("🔒 职业 · {label}")
                                        }
                                        .into(),
                                        11.,
                                    )),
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
                                            description
                                        }
                                    } else {
                                        format!("完成{}工作后解锁", label.trim_end_matches('猪'))
                                    }),
                            ),
                    )
                    .child(control),
            );
        }

        let content = panel_content().child(app_header(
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
        ));
        content
            .when(
                matches!(self.view.body_class.as_str(), "round" | "fat"),
                |content| {
                    content.child(
                        div()
                            .flex_none()
                            .mb(px(6.))
                            .text_color(rgb(theme::TEXT_2))
                            .child("穿皮肤会变普通体型；胖胖体型只有默认皮肤有"),
                    )
                },
            )
            .child(list)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(8.))
                    .mt(px(10.))
                    .p(px(9.))
                    .rounded(px(12.))
                    .border_2()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .bg(rgb(theme::BG_CONTENT))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .gap(px(3.))
                            .child(
                                div()
                                    .font_weight(FontWeight::BOLD)
                                    .child(emoji_label("📦 导入自己的皮肤".into(), 11.)),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(theme::TEXT_2))
                                    .child("选择 ZIP，导入成功后会自动使用。"),
                            ),
                    )
                    .child(
                        mini_button("skin-import", "选择 ZIP", true)
                            .on_click(cx.listener(|this, _, _, cx| this.pick_skin_zip(cx))),
                    ),
            )
            .into_any_element()
    }
}
