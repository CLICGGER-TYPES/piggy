use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_skins(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if self.skin_guide {
            return self.render_skin_guide(cx);
        }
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
        let mut list = div().flex().flex_col().gap(px(6.));
        for (key, label, emoji, description, source, unlocked) in entries {
            let current = self.view.current_skin == key;
            let art = Self::custom_skin_art_path(&key).or_else(|| super::skin_art::art_path(&key));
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
            let art_box: AnyElement = if let Some(path) = art {
                gpui::img(path)
                    .size(px(46.))
                    .object_fit(gpui::ObjectFit::Contain)
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(1.))
                    .child(div().text_size(px(20.)).child(emoji))
                    .child(
                        div()
                            .text_size(px(7.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("立绘待补"),
                    )
                    .into_any_element()
            };
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(8.))
                    .py(px(7.))
                    .rounded(px(14.))
                    .border_2()
                    .border_color(rgb(if current {
                        theme::PRIMARY_ACTIVE
                    } else {
                        theme::BORDER_LIGHT
                    }))
                    .bg(rgb(if current {
                        theme::PRIMARY_SOFT
                    } else {
                        theme::BG_INPUT
                    }))
                    .shadow(vec![theme::soft_shadow()])
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(54.))
                            .rounded(px(12.))
                            .bg(rgb(0xf3ead6))
                            .opacity(if unlocked { 1. } else { 0.35 })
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

        let mut content = panel_content().child(app_header(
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
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
            .child(avatar_block)
            .child(
                div()
                    .mb(px(4.))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child("形态优先显示；厨师、宇航员完成对应工作解锁。"),
            )
            .child(
                if self.view.body_class == "round" || self.view.body_class == "fat" {
                    div()
                        .mb(px(4.))
                        .text_size(px(9.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_2))
                        .child("穿皮肤会变普通体型；胖胖体型只有默认皮肤有")
                        .into_any_element()
                } else {
                    div().into_any_element()
                },
            )
            .child(
                div()
                    .flex()
                    .gap(px(5.))
                    .mb(px(5.))
                    .child(
                        mini_button("skin-import", "📦 导入 ZIP", true)
                            .on_click(cx.listener(|this, _, _, cx| this.pick_skin_zip(cx))),
                    )
                    .child(
                        mini_button("skin-guide", "📐 制作指南", false).on_click(cx.listener(
                            |this, _, window, cx| {
                                this.skin_guide = true;
                                this.notice = None;
                                window.resize(size(px(this.panel_width()), px(this.height_for())));
                                cx.notify();
                            },
                        )),
                    ),
            )
            .child(list)
            .into_any_element()
    }

    fn render_skin_guide(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.skin_guide = false;
            this.notice = None;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });
        let poses = [
            ("idle.png", "必须", "平时待着；缺少可选动作时也用它"),
            ("eat.png", "必须", "吃东西"),
            ("bathe.png", "必须", "洗澡"),
            ("play.png", "必须", "玩耍"),
            ("pet.png", "必须", "被摸摸"),
            ("relaxed.png", "可选", "放松、番茄钟陪你专注"),
            ("work.png", "可选", "打工"),
            ("study.png", "可选", "上学"),
            ("trip.png", "可选", "旅行"),
            ("fish.png", "可选", "钓鱼"),
            ("sleep.png", "可选", "打盹时横躺睡觉"),
        ];
        let mut rows = div().flex().flex_col().gap(px(3.));
        for (file, need, when) in poses {
            rows = rows.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .py(px(2.))
                    .border_b(px(1.))
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .border_dashed()
                    .child(
                        div()
                            .w(px(64.))
                            .flex_none()
                            .text_size(px(9.5))
                            .font_weight(FontWeight::BOLD)
                            .child(file),
                    )
                    .child(
                        div()
                            .w(px(30.))
                            .flex_none()
                            .text_size(px(9.))
                            .text_color(if need == "必须" {
                                rgb(theme::TEXT)
                            } else {
                                rgb(theme::TEXT_2)
                            })
                            .child(need),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(9.))
                            .text_color(rgb(theme::TEXT_2))
                            .child(when),
                    ),
            );
        }
        let rules = [
            "透明底 PNG，推荐长边 256px，最多 1024px",
            "猪的身体居中、脚底贴同一条线，切换动作才不会跳",
            "单张 ≤ 96 KB，整个 ZIP ≤ 2 MB",
            "ZIP 打开直接看到 skin.json 和 PNG，不要再套文件夹",
            "key 只能用小写字母、数字、短横线",
        ];
        let mut rule_list = div().flex().flex_col().gap(px(2.)).mt(px(4.));
        for rule in rules {
            rule_list = rule_list.child(
                div()
                    .text_size(px(9.5))
                    .text_color(rgb(theme::TEXT_BODY))
                    .child(format!("• {rule}")),
            );
        }
        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
            .child(app_header("📐", "制作皮肤", Some("11 张图".into()), on_back))
            .child(
                div()
                    .mb(px(4.))
                    .text_size(px(9.5))
                    .line_height(px(14.))
                    .text_color(rgb(theme::TEXT_2))
                    .child("一套皮肤 = 一个 ZIP：skin.json + 动作 PNG。前 5 张必须有，后 6 张可选。"),
            )
            .child(rows)
            .child(rule_list)
            .child(
                div()
                    .mt(px(6.))
                    .p(px(7.))
                    .rounded(px(10.))
                    .bg(rgb(theme::BG_INPUT))
                    .child(
                        div()
                            .text_size(px(9.5))
                            .font_weight(FontWeight::BOLD)
                            .child("skin.json"),
                    )
                    .child(
                        div()
                            .mt(px(2.))
                            .text_size(px(9.))
                            .line_height(px(13.))
                            .text_color(rgb(theme::TEXT_BODY))
                            .child("{\n  \"key\": \"my-blue-pig\",\n  \"label\": \"蓝莓猪\",\n  \"author\": \"你的名字\",\n  \"emoji\": \"🫐\"\n}"),
                    ),
            )
            .into_any_element()
    }
}
