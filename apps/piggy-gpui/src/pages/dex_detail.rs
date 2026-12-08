use crate::*;
use gpui::prelude::*;
use piggy_ui::components::card_dots;

impl PiggyPanel {
    pub(crate) fn render_dex_detail(&mut self, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        let Some(detail) = self.dex_detail.clone() else {
            return panel_content();
        };
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.dex_detail = None;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });
        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }

        let section = detail.section;
        let acquired = self.dex_acquired(section, &detail.key);
        let (label, emoji, description, source, rarity) = match section {
            DexSection::Achievements => {
                let view = self
                    .view
                    .achievements
                    .iter()
                    .find(|entry| entry.def.key == detail.key);
                match view {
                    Some(entry) => (
                        entry.def.label.to_string(),
                        entry.def.emoji.to_string(),
                        entry.def.description.to_string(),
                        format!(
                            "{} · 进度 {}/{} {}",
                            entry.def.group, entry.progress, entry.def.target, entry.def.unit
                        ),
                        String::new(),
                    ),
                    None => (
                        detail.key.clone(),
                        "🏆".to_string(),
                        String::new(),
                        "成就".to_string(),
                        String::new(),
                    ),
                }
            }
            DexSection::Forms | DexSection::Skins | DexSection::Fish => {
                let entry = match section {
                    DexSection::Forms => FORMS.iter().find(|entry| entry.key == detail.key),
                    DexSection::Skins => SKINS.iter().find(|entry| entry.key == detail.key),
                    _ => FISH.iter().find(|entry| entry.key == detail.key),
                };
                let custom = if section == DexSection::Skins {
                    self.view
                        .custom_skins
                        .iter()
                        .find(|entry| entry.key == detail.key)
                } else {
                    None
                };
                entry
                    .map(|entry| {
                        (
                            entry.label.to_string(),
                            entry.emoji.to_string(),
                            entry.description.to_string(),
                            entry.source.to_string(),
                            entry.rarity.to_string(),
                        )
                    })
                    .or_else(|| {
                        custom.map(|entry| {
                            (
                                entry.label.clone(),
                                entry.emoji.clone(),
                                entry.description.clone(),
                                format!("玩家 · {}", entry.author),
                                String::new(),
                            )
                        })
                    })
                    .unwrap_or_else(|| {
                        (
                            detail.key.clone(),
                            section.emoji().to_string(),
                            String::new(),
                            section.label().to_string(),
                            String::new(),
                        )
                    })
            }
            DexSection::Items => match item_by_key(&detail.key) {
                Some(item) => {
                    let kind = match item.kind {
                        ItemKind::Food => "食物",
                        ItemKind::Bath => "洗浴",
                        ItemKind::Toy => "玩具",
                        ItemKind::Bait => "鱼饵",
                        ItemKind::Medicine => "药品",
                        ItemKind::Promotion => "晋升",
                        ItemKind::Revive => "复活",
                        ItemKind::Dress => "家当",
                        ItemKind::Body => "体型药",
                    };
                    (
                        item.label.to_string(),
                        item.emoji.to_string(),
                        format!("{kind}类道具，售价 {} 金币。", item.price),
                        kind.to_string(),
                        String::new(),
                    )
                }
                None => (
                    detail.key.clone(),
                    "🎒".to_string(),
                    String::new(),
                    "道具".to_string(),
                    String::new(),
                ),
            },
            DexSection::Souvenirs => {
                let record = self
                    .view
                    .dex
                    .get("souvenirs")
                    .and_then(|dex| dex.get(&detail.key))
                    .cloned()
                    .unwrap_or(Value::Null);
                (
                    record
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or(&detail.key)
                        .to_string(),
                    record
                        .get("emoji")
                        .and_then(Value::as_str)
                        .unwrap_or("🧳")
                        .to_string(),
                    record
                        .get("description")
                        .and_then(Value::as_str)
                        .unwrap_or("旅行带回来的纪念品。")
                        .to_string(),
                    "纪念品".to_string(),
                    String::new(),
                )
            }
        };
        let unlocked = acquired.is_some();
        let count = acquired.unwrap_or(0);
        let title = if unlocked {
            format!("{emoji} {label}")
        } else {
            format!("🔒 未知{}", section.label())
        };
        let description_text = if unlocked {
            if description.is_empty() {
                "还没有写下这段说明。".to_string()
            } else {
                description
            }
        } else {
            "尚未解锁，继续玩就能收录。".to_string()
        };

        let info = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(7.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(96.))
                    .rounded(px(22.))
                    .bg(rgb(section.color().hex()))
                    .shadow(vec![theme::tile_shadow(4.)])
                    .opacity(if unlocked { 1. } else { 0.35 })
                    .child(
                        div()
                            .text_size(px(48.))
                            .line_height(px(52.))
                            .child(if unlocked {
                                emoji.clone()
                            } else {
                                "❔".to_string()
                            }),
                    ),
            )
            .child(
                div()
                    .text_size(px(15.))
                    .font_weight(FontWeight(800.))
                    .text_color(rgb(theme::TEXT))
                    .child(title),
            )
            .child(
                div()
                    .flex()
                    .gap(px(6.))
                    .text_size(px(10.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child(if unlocked { "已收录" } else { "未解锁" })
                    .child(format!("· {source}"))
                    .child(if rarity.is_empty() {
                        "".to_string()
                    } else {
                        format!("· {}", rarity_label(&rarity))
                    }),
            )
            .child(
                div()
                    .mt(px(2.))
                    .text_center()
                    .text_size(px(10.5))
                    .line_height(px(17.))
                    .text_color(rgb(theme::TEXT_BODY))
                    .child(description_text),
            )
            .child({
                let mut facts = div()
                    .w_full()
                    .mt(px(6.))
                    .pt(px(8.))
                    .border_t(px(1.5))
                    .border_color(rgb(0xd4c4a8))
                    .border_dashed()
                    .child(key_value_row("分类", section.label()))
                    .child(key_value_row("获得次数", format!("{count} 次")))
                    .child(key_value_row("来源", source));
                if !rarity.is_empty() {
                    facts = facts.child(key_value_row("稀有度", rarity_label(&rarity)));
                }
                facts
            });

        let card = div()
            .relative()
            .rounded(px(20.))
            .border(px(1.5))
            .border_color(rgb(0xd4c4a8))
            .bg(rgb(0xf7f3df))
            .overflow_hidden()
            .child(card_dots())
            .child(div().relative().flex().flex_col().p(px(14.)).child(info));

        content
            .child(app_header(
                section.emoji(),
                section.label(),
                Some(if unlocked { "已收录" } else { "未解锁" }.into()),
                on_back,
            ))
            .child(card)
    }
}
