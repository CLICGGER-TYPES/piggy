use crate::*;
use gpui::prelude::*;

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
