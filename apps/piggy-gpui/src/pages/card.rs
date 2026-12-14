use crate::*;
use gpui::prelude::*;
use piggy_ui::components::{card_field, themed_card_dots};

fn edit_row(label: &'static str, editor: Div) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .mt(px(7.))
        .child(
            div()
                .w(px(44.))
                .flex_none()
                .text_size(px(10.5))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(label),
        )
        .child(div().flex_1().min_w_0().child(editor))
}

impl PiggyPanel {
    pub(crate) fn close_card_editors(&mut self) {
        self.card_edit = None;
        self.birthday_edit = None;
        self.owner_edit = None;
        self.personality_picker = false;
        self.avatar_edit = false;
    }

    pub(crate) fn start_card_edit(
        &mut self,
        field: CardField,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_card_editors();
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
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn start_owner_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_card_editors();
        let input =
            cx.new(|cx| TextField::new(self.view.owner_name.clone(), "猪怎么称呼你", Some(12), cx));
        let focus = input.read(cx).focus_handle(cx);
        self.owner_edit = Some(input);
        window.focus(&focus);
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn commit_owner_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(input) = self.owner_edit.clone() else {
            return;
        };
        let text = input.read(cx).content().trim().to_string();
        self.owner_edit = None;
        if text.is_empty() {
            self.notice = Some("称呼不能为空".into());
            cx.notify();
            return;
        }
        self.apply_owner_name(&text, window, cx);
    }

    pub(crate) fn owner_editor(&self, cx: &mut Context<Self>) -> Div {
        let Some(input) = self.owner_edit.clone() else {
            return div();
        };
        div()
            .flex()
            .items_center()
            .gap(px(4.))
            .child(div().flex_1().min_w_0().child(input))
            .child(
                mini_button("owner-save", "好", true).on_click(
                    cx.listener(|this, _, window, cx| this.commit_owner_edit(window, cx)),
                ),
            )
            .child(
                mini_button("owner-cancel", "算了", false).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.owner_edit = None;
                        this.resize_panel(window, cx);
                        cx.notify();
                    },
                )),
            )
    }

    pub(crate) fn start_birthday_edit(&mut self, cx: &mut Context<Self>) {
        self.close_card_editors();
        let (month, day) = self.view.birthday.unwrap_or((1, 1));
        let month = cx.new(|cx| TextField::new(month.to_string(), "月", Some(2), cx));
        let day = cx.new(|cx| TextField::new(day.to_string(), "日", Some(2), cx));
        self.birthday_edit = Some((month, day));
        cx.notify();
    }

    pub(crate) fn commit_birthday_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((month, day)) = self.birthday_edit.clone() else {
            return;
        };
        let parse = |input: &Entity<TextField>| -> Option<u8> {
            input.read(cx).content().trim().parse::<u8>().ok()
        };
        let Some(month) = parse(&month) else {
            self.notice = Some("月份要是 1–12".into());
            cx.notify();
            return;
        };
        let Some(day) = parse(&day) else {
            self.notice = Some("日期要填数字".into());
            cx.notify();
            return;
        };
        if !valid_birthday(month, day) {
            self.notice = Some("请输入有效的月和日".into());
            self.resize_panel(window, cx);
            cx.notify();
            return;
        }
        self.birthday_edit = None;
        self.apply_profile_edit(None, Some(month), Some(day), window, cx);
    }

    fn birthday_editor(&self, cx: &mut Context<Self>) -> Div {
        let Some((month, day)) = self.birthday_edit.clone() else {
            return div();
        };
        div()
            .flex()
            .items_center()
            .gap(px(3.))
            .flex_wrap()
            .child(div().w(px(38.)).child(month))
            .child(div().text_size(px(10.)).child("月"))
            .child(div().w(px(38.)).child(day))
            .child(div().text_size(px(10.)).child("日"))
            .child(
                mini_button("birthday-save", "好", true).on_click(
                    cx.listener(|this, _, window, cx| this.commit_birthday_edit(window, cx)),
                ),
            )
            .child(
                mini_button("birthday-cancel", "算了", false).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.birthday_edit = None;
                        this.resize_panel(window, cx);
                        cx.notify();
                    },
                )),
            )
    }

    fn profile_picker(&self, cx: &mut Context<Self>) -> Div {
        let mut row = div().flex().flex_wrap().gap(px(4.)).mt(px(3.));
        for personality in piggy_core::profile::PERSONALITIES {
            let key = personality.key;
            row = row.child(
                mini_button(
                    gpui::SharedString::from(format!("personality-{key}")),
                    format!("{} {}", personality.emoji, personality.label),
                    self.view.personality.map(|p| p.key) == Some(key),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.personality_picker = false;
                    this.apply_profile_edit(Some(key), None, None, window, cx);
                })),
            );
        }
        row
    }

    fn crown_block(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(save) = self.save.as_ref() else {
            return div().into_any_element();
        };
        if let Some(form) = piggy_core::life::form_info(&self.view.form) {
            return key_value_row("形态", format!("{} {}", form.emoji, form.label))
                .into_any_element();
        }
        let mut column = div().flex().flex_col().gap(px(4.)).mt(px(6.));
        let mut shown = false;
        for form in piggy_core::life::FORMS {
            let owned = save
                .owner
                .get("inventory")
                .and_then(|i| i.get(form.item))
                .and_then(Value::as_i64)
                .unwrap_or(0);
            if owned <= 0 {
                continue;
            }
            shown = true;
            if piggy_core::life::form_requirements_met(save, &form) {
                let key = form.key;
                let verb = if form.item == "crown" {
                    "加冕"
                } else {
                    "签约"
                };
                let label = format!("{} {} {}", form.emoji, verb, form.label);
                column = column.child(
                    mini_button(
                        gpui::SharedString::from(format!("crown-{key}")),
                        label,
                        true,
                    )
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.apply_crown(key, window, cx)),
                    ),
                );
            } else {
                let mut needs = Vec::new();
                if form.intel > 0 {
                    needs.push(format!("智力 {}", form.intel));
                }
                if form.charm > 0 {
                    needs.push(format!("魅力 {}", form.charm));
                }
                if form.strong > 0 {
                    needs.push(format!("武力 {}", form.strong));
                }
                if form.jobs > 0 {
                    needs.push(format!("打工 {}", form.jobs));
                }
                if form.plays > 0 {
                    needs.push(format!("玩耍 {}", form.plays));
                }
                column = column.child(
                    div()
                        .text_size(px(9.5))
                        .text_color(rgb(theme::TEXT_2))
                        .child(format!(
                            "{} {}：成年猪后还差 {}",
                            form.emoji,
                            form.label,
                            needs.join(" / ")
                        )),
                );
            }
        }
        if shown {
            column.into_any_element()
        } else {
            div().into_any_element()
        }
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
            Ok(_) => self.notice = Some(format!("{}已更新", field.label())),
            Err(error) => {
                self.notice = Some(format!("保存失败，可点重试：{error}"));
            }
        }
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn cancel_card_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.card_edit = None;
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn card_pencil(
        &self,
        field: CardField,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        self.profile_pencil(gpui::SharedString::from(format!(
            "card-edit-{}",
            field.label()
        )))
        .on_click(cx.listener(move |this, _, window, cx| {
            this.start_card_edit(field, window, cx);
        }))
    }

    fn resident_theme(&self) -> (u32, u32, u32, &'static str) {
        if self
            .save
            .as_ref()
            .is_some_and(|save| piggy_core::life::resident_sex(save) == "male")
        {
            (0xe7eefc, 0x9bb5f0, 0x648be446, "♂")
        } else {
            (0xfce7ed, 0xf2a7be, 0xd66f993f, "♀")
        }
    }

    fn profile_pencil(&self, id: impl Into<gpui::ElementId>) -> gpui::Stateful<Div> {
        let (_, border, _, _) = self.resident_theme();
        div()
            .id(id)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(23.))
            .rounded_full()
            .border_2()
            .border_color(rgb(border))
            .bg(rgb(0xfffbe7))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(theme::PRIMARY_SOFT)))
            .child(emoji_span("✏️", 11.))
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
        let on_back = cx.listener(Self::back_click);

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
            .map(|zodiac| {
                format!(
                    "{}\u{fe0f} {}",
                    zodiac.emoji.trim_end_matches('\u{fe0f}'),
                    zodiac.label
                )
            })
            .unwrap_or_else(|| "—".to_string());
        let personality = self
            .view
            .personality
            .map(|personality| format!("{} {}", personality.emoji, personality.label))
            .unwrap_or_else(|| "—".to_string());
        let foot = format!(
            "养了 {} 天 · 证书 {} · 纪念品 {} · 毕业 {}",
            self.view.age_days,
            self.view.certificates(),
            self.view.souvenirs,
            self.view.graduations
        );
        let editing = self.card_edit.as_ref().map(|edit| edit.field);

        let (card_bg, card_border, dot, sex) = self.resident_theme();
        let avatar = div()
            .relative()
            .group("resident-avatar")
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(72.))
            .rounded(px(18.))
            .bg(rgb(theme::BG_INPUT))
            .border_2()
            .border_color(rgb(card_border))
            .shadow(vec![theme::tile_shadow(3.)])
            .child(self.avatar_inner(60.))
            .child(
                self.profile_pencil("resident-avatar-edit")
                    .absolute()
                    .left(px(2.))
                    .bottom(px(2.))
                    .opacity(0.)
                    .group_hover("resident-avatar", |style| style.opacity(1.))
                    .on_click(cx.listener(|this, _, window, cx| {
                        let open = !this.avatar_edit;
                        this.close_card_editors();
                        this.avatar_edit = open;
                        this.resize_panel(window, cx);
                        cx.notify();
                    })),
            );

        let mut who = div().flex().flex_col().gap(px(3.)).min_w_0().flex_1();
        if editing == Some(CardField::Name) {
            who = who.child(self.render_card_editor(None, cx));
        } else {
            who = who.child(
                div()
                    .flex()
                    .items_center()
                    .relative()
                    .pr(px(25.))
                    .min_h(px(23.))
                    .group("card-name")
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(15.))
                            .font_weight(FontWeight(800.))
                            .line_height(px(20.))
                            .text_color(rgb(theme::TEXT))
                            .child(format!("{} {sex}", self.view.name)),
                    )
                    .child(
                        self.card_pencil(CardField::Name, cx)
                            .absolute()
                            .right(px(0.))
                            .top(px(0.))
                            .opacity(0.)
                            .group_hover("card-name", |style| style.opacity(1.)),
                    ),
            );
        }
        who = who
            .child(
                div()
                    .truncate()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child(inline_label(
                        format!("Lv.{} {} {}", progress.level, title_emoji, title),
                        10.5,
                    )),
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
        if self.birthday_edit.is_some() {
            details = details.child(edit_row("生日", self.birthday_editor(cx)));
        } else {
            details = details.child(
                card_field("生日", birthday, false)
                    .relative()
                    .group("card-birthday")
                    .child(
                        self.profile_pencil("birthday-edit")
                            .absolute()
                            .right(px(3.))
                            .top(px(1.))
                            .opacity(0.)
                            .group_hover("card-birthday", |style| style.opacity(1.))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.start_birthday_edit(cx);
                                this.resize_panel(window, cx);
                            })),
                    ),
            );
        }
        details = details.child(card_field("星座", zodiac, false));
        if self.personality_picker {
            details = details.child(piggy_ui::components::enter(
                "personality-menu",
                piggy_ui::components::EntryMotion::Menu,
                f32::from(self.view.anim_intensity) / 100.,
                edit_row("性格", self.profile_picker(cx)).into_any_element(),
            ));
        } else {
            details = details.child(
                card_field("性格", personality, false)
                    .relative()
                    .group("card-personality")
                    .child(
                        self.profile_pencil("personality-edit")
                            .absolute()
                            .right(px(3.))
                            .top(px(1.))
                            .opacity(0.)
                            .group_hover("card-personality", |style| style.opacity(1.))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.close_card_editors();
                                this.personality_picker = true;
                                this.resize_panel(window, cx);
                                cx.notify();
                            })),
                    ),
            );
        }
        details = details.child(if self.owner_edit.is_some() {
            edit_row("叫你", self.owner_editor(cx))
        } else {
            card_field("叫你", "（悄悄记着，不写出来）".into(), false)
                .relative()
                .group("resident-owner")
                .child(
                    self.profile_pencil("resident-owner-edit")
                        .absolute()
                        .right(px(3.))
                        .top(px(1.))
                        .opacity(0.)
                        .group_hover("resident-owner", |style| style.opacity(1.))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.start_owner_edit(window, cx);
                        })),
                )
        });
        for (field, group, value) in [
            (
                CardField::Catchphrase,
                "resident-catchphrase",
                self.view.catchphrase.clone(),
            ),
            (
                CardField::Motto,
                "resident-motto",
                format!("「{}」", self.view.motto),
            ),
        ] {
            details = details.child(if editing == Some(field) {
                self.render_card_editor(Some(field.label()), cx)
            } else {
                card_field(field.label(), value, field == CardField::Motto)
                    .relative()
                    .group(group)
                    .child(
                        self.card_pencil(field, cx)
                            .absolute()
                            .right(px(3.))
                            .top(px(if field == CardField::Motto { 3. } else { 1. }))
                            .opacity(0.)
                            .group_hover(group, |style| style.opacity(1.)),
                    )
            });
        }
        details = details.child(self.crown_block(cx));
        details = details.child(
            div()
                .mt(px(12.))
                .pt(px(9.))
                .border_t(px(1.5))
                .border_color(rgb(card_border))
                .border_dashed()
                .text_center()
                .text_size(px(10.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::TEXT_2))
                .child(foot),
        );

        let content = self
            .panel_frame(cx)
            .header(app_header("🪪", "居民卡", None, on_back));
        content.child(
            div()
                .relative()
                .rounded(px(20.))
                .border(px(1.5))
                .border_color(rgb(card_border))
                .bg(rgb(card_bg))
                .overflow_hidden()
                .child(themed_card_dots(dot))
                .child(piggy_ui::components::holographic_shine(
                    "resident-shine",
                    f32::from(self.view.anim_intensity) / 100.,
                ))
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
                        .when(self.avatar_edit, |card| card.child(self.avatar_choices(cx)))
                        .child(details),
                ),
        )
    }
}
