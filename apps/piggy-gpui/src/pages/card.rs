use crate::*;
use gpui::prelude::*;
use piggy_ui::components::{card_dots, card_field};

impl PiggyPanel {
    fn start_card_edit(&mut self, field: CardField, window: &mut Window, cx: &mut Context<Self>) {
        let value = match field {
            CardField::Name => self.view.name.clone(),
            CardField::Catchphrase => self.view.catchphrase.clone(),
            CardField::Motto => self.view.motto.clone(),
        };
        let input = cx.new(|cx| {
            TextField::new(
                value,
                format!("输入{}", field.label()),
                Some(field.max_chars()),
                cx,
            )
        });
        let focus = input.read(cx).focus_handle(cx);
        self.card_edit = Some(CardEdit { field, input });
        window.focus(&focus);
        cx.notify();
    }

    pub(crate) fn commit_card_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(edit) = self.card_edit.take() else {
            return;
        };
        let field = edit.field;
        let text = edit.input.read(cx).content().trim().to_string();
        if text.is_empty() {
            self.card_edit = Some(edit);
            return;
        }

        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_card_field(save, field, &text);
        }
        let change = PendingChange::Card {
            field,
            text: text.clone(),
        };
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        match result {
            Ok(backed_up) => {
                self.notice = Some(if backed_up {
                    "已保存到 piggy.save.json（旧档已备份）".to_string()
                } else {
                    "已改（没有找到可写入的存档）".to_string()
                });
            }
            Err(error) => {
                self.notice = Some(format!("保存失败，可点重试：{error}"));
            }
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn cancel_card_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.card_edit = None;
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn card_pencil(
        &self,
        field: CardField,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        div()
            .id(gpui::SharedString::from(format!(
                "card-edit-{}",
                field.label()
            )))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(22.))
            .rounded(px(11.))
            .border_2()
            .border_color(rgb(0xd4c4a8))
            .bg(rgb(theme::BG_INPUT))
            .text_size(px(11.))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(theme::PRIMARY_SOFT)))
            .child("✏️")
            .on_click(cx.listener(move |this, _, window, cx| {
                this.start_card_edit(field, window, cx);
            }))
    }
}

impl PiggyPanel {
    pub(crate) fn render_card_editor(
        &mut self,
        label: Option<&'static str>,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(edit) = self.card_edit.as_ref() else {
            return div();
        };
        let field = edit.field;
        let input = edit.input.clone();
        let mut row = div().flex().items_center().gap(px(4.)).mt(px(7.));
        if let Some(label) = label {
            row = row.child(
                div()
                    .w(px(44.))
                    .flex_none()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT))
                    .child(label),
            );
        }
        row.child(div().flex_1().min_w_0().child(input))
            .child(
                mini_button(
                    gpui::SharedString::from(format!("card-save-{}", field.label())),
                    "好",
                    true,
                )
                .on_click(cx.listener(|this, _, window, cx| this.commit_card_edit(window, cx))),
            )
            .child(
                mini_button(
                    gpui::SharedString::from(format!("card-cancel-{}", field.label())),
                    "算了",
                    false,
                )
                .on_click(cx.listener(|this, _, window, cx| this.cancel_card_edit(window, cx))),
            )
    }

    pub(crate) fn render_card(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.card_edit = None;
            this.route = Route::Home;
            this.notice = None;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });

        let progress = level_progress(self.view.xp);
        let (title, title_emoji) = piggy_core::growth::title_for(progress.level);
        let birthday = self
            .view
            .birthday
            .map(|(month, day)| format!("{month} 月 {day} 日"))
            .unwrap_or_else(|| "—".to_string());
        let zodiac = self
            .view
            .zodiac
            .map(|zodiac| format!("{} {}", zodiac.emoji, zodiac.label))
            .unwrap_or_else(|| "—".to_string());
        let personality = self
            .view
            .personality
            .map(|personality| format!("{} {}", personality.emoji, personality.label))
            .unwrap_or_else(|| "—".to_string());
        let foot = format!(
            "养了 {} 天 · 证书 {} · 纪念品 {} · 毕业 {}",
            self.view.age_days, self.view.certificates, self.view.souvenirs, self.view.graduations
        );
        let editing = self.card_edit.as_ref().map(|edit| edit.field);

        let avatar = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(72.))
            .rounded(px(18.))
            .bg(rgb(theme::BG_INPUT))
            .border_2()
            .border_color(rgb(0xd4c4a8))
            .shadow(vec![theme::tile_shadow(3.)])
            .child(
                div()
                    .text_size(px(40.))
                    .line_height(px(42.))
                    .child(self.view.skin_emoji()),
            );

        let mut who = div().flex().flex_col().gap(px(3.)).min_w_0().flex_1();
        if editing == Some(CardField::Name) {
            who = who.child(self.render_card_editor(None, cx));
        } else {
            who = who.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(15.))
                            .font_weight(FontWeight(800.))
                            .line_height(px(20.))
                            .text_color(rgb(theme::TEXT))
                            .child(self.view.name.clone()),
                    )
                    .child(self.card_pencil(CardField::Name, cx)),
            );
        }
        who = who
            .child(
                div()
                    .truncate()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child(format!("Lv.{} {} {}", progress.level, title_emoji, title)),
            )
            .child(
                div()
                    .truncate()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child(self.view.stage_label),
            );

        let mut details = div().flex().flex_col();
        details = details
            .child(card_field("生日", birthday, false))
            .child(card_field("星座", zodiac, false))
            .child(card_field("性格", personality, false));
        if editing == Some(CardField::Catchphrase) {
            details = details.child(self.render_card_editor(Some("口头禅"), cx));
        } else {
            details = details.child(
                card_field("口头禅", self.view.catchphrase.clone(), false)
                    .child(self.card_pencil(CardField::Catchphrase, cx)),
            );
        }
        if editing == Some(CardField::Motto) {
            details = details.child(self.render_card_editor(Some("签名"), cx));
        } else {
            details = details.child(
                card_field("签名", format!("「{}」", self.view.motto), true)
                    .child(self.card_pencil(CardField::Motto, cx)),
            );
        }
        details = details.child(
            div()
                .mt(px(12.))
                .pt(px(9.))
                .border_t(px(1.5))
                .border_color(rgb(0xd4c4a8))
                .border_dashed()
                .text_center()
                .text_size(px(10.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::TEXT_2))
                .child(foot),
        );

        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
            .child(app_header("🪪", "居民卡", None, on_back))
            .child(
                div()
                    .relative()
                    .rounded(px(20.))
                    .border(px(1.5))
                    .border_color(rgb(0xd4c4a8))
                    .bg(rgb(0xf7f3df))
                    .overflow_hidden()
                    .child(card_dots())
                    .child(
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .p(px(14.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(12.))
                                    .mb(px(12.))
                                    .child(avatar)
                                    .child(who),
                            )
                            .child(details),
                    ),
            )
    }
}
