use crate::*;
use gpui::prelude::*;

use super::dex::{CollectionEntry, collection_art, foil, item_kind_label, lock_badge};

impl PiggyPanel {
    pub(super) fn render_dex_detail(
        &self,
        content: PanelFrame,
        detail: &DexDetail,
        cx: &mut Context<Self>,
    ) -> PanelFrame {
        let section = detail.section;
        let Some(entry) = (if section == DexSection::Items {
            item_by_key(&detail.key)
                .filter(|item| item.kind != ItemKind::Dress)
                .map(|item| {
                    let count = self.dex_acquired(section, item.key).unwrap_or(0);
                    CollectionEntry {
                        key: item.key.into(),
                        name: item.label.into(),
                        emoji: item.emoji.into(),
                        description: if item.default {
                            "默认物品 · 免费使用".into()
                        } else {
                            format!("商店购买 · {} 金币", item.price)
                        },
                        note: item_kind_label(item.kind).into(),
                        unlocked: count > 0,
                        count,
                    }
                })
        } else {
            self.collection_entries(section)
                .into_iter()
                .find(|entry| entry.key == detail.key)
        }) else {
            return content
                .header(app_header(
                    section.emoji(),
                    section.label(),
                    None,
                    cx.listener(Self::back_click),
                ))
                .child(empty_state("这一页还没有收录内容。"));
        };

        let on_back = cx.listener(|this, _, window, cx| this.dex_back(window, cx));
        let flash = matches!(section, DexSection::Forms | DexSection::Skins);
        let title = if entry.unlocked {
            format!("{} {}", entry.emoji, entry.name)
        } else {
            format!("🔒 未知{}", section.label())
        };
        let art = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .h(px(125.))
            .rounded(px(12.))
            .overflow_hidden()
            .bg(if entry.unlocked {
                gpui::rgba(0xffffffa6)
            } else {
                gpui::rgba(0xe4e3e0ff)
            })
            .border_1()
            .border_color(gpui::rgba(0xffffffb8))
            .when(entry.unlocked && flash, |face| {
                face.child(piggy_ui::components::holographic_shine(
                    "dex-detail-shine",
                    f32::from(self.view.anim_intensity) / 100.,
                ))
            })
            .child(collection_art(section, &entry, 112.))
            .when(!entry.unlocked, |art| {
                art.child(
                    div()
                        .absolute()
                        .inset(px(0.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(lock_badge(26.)),
                )
            });
        let mut card = div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(9.))
            .p(px(11.))
            .rounded(px(18.))
            .border_2()
            .border_color(rgb(if entry.unlocked {
                theme::BORDER_LIGHT
            } else {
                0xb4b0a7
            }))
            .bg(if flash {
                foil(0, entry.unlocked)
            } else {
                rgb(theme::BG_CONTENT).into()
            })
            .shadow(vec![theme::tile_shadow(3.)])
            .child(art)
            .child(
                div()
                    .flex()
                    .justify_center()
                    .text_size(px(14.))
                    .font_weight(FontWeight(800.))
                    .child(emoji_label(title.into(), 14.)),
            );
        if entry.unlocked {
            let record = self
                .view
                .dex
                .get(section.key())
                .and_then(|bucket| bucket.get(&entry.key));
            let date = record
                .and_then(|record| record["firstAt"].as_i64())
                .and_then(|at| Local.timestamp_millis_opt(at).single())
                .map(|date| format!("首次发现 {}", date.format("%Y/%m/%d")));
            let size = record
                .and_then(|record| record["maxSizeCm"].as_f64())
                .map(|cm| format!(" · 最大 {cm:.1} cm"))
                .unwrap_or_default();
            card = card
                .child(detail_note(&entry.note, &entry.description))
                .child(
                    div()
                        .pt(px(7.))
                        .border_t_1()
                        .border_dashed()
                        .border_color(gpui::rgba(0x57452a4c))
                        .text_center()
                        .text_size(px(10.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(theme::TEXT_2))
                        .child(format!(
                            "{}获得 {} 次{size}",
                            date.map(|date| format!("{date} · ")).unwrap_or_default(),
                            entry.count
                        )),
                );
            if section == DexSection::Skins {
                let current = self.skin_in_use(&entry.key);
                let key = entry.key;
                card = card.child(div().flex().justify_center().child(if current {
                    div()
                        .text_size(px(11.))
                        .font_weight(FontWeight::BOLD)
                        .child("使用中")
                        .into_any_element()
                } else {
                    mini_button("dex-use-skin", "使用这款皮肤", true)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.apply_skin_change(&key, window, cx)
                        }))
                        .into_any_element()
                }));
            }
        } else {
            let hint = match (section, entry.key.as_str()) {
                (DexSection::Forms, "king") => {
                    "当阅历足以服众，三种本事不再偏科，金色会选择它的主人。"
                }
                (DexSection::Forms, "devil") => {
                    "当力量与魅力并肩长大，嬉闹声足够多时，一纸约定会来敲门。"
                }
                (DexSection::Skins, "chef" | "astronaut") => {
                    "完成对应职业的工作，它就会出现在衣柜里。"
                }
                (DexSection::Skins, _) => "在穿搭的套装页查看缺少的单品，集齐后即可穿上。",
                (DexSection::Fish, _) => "水面、钟声和抛竿的远近，都会悄悄改变相遇。",
                (DexSection::Souvenirs, _) => "离开熟悉的屋檐走远一些，风会把答案带回来。",
                _ => "有些相遇藏在货架、礼物，或一次意外收获里。",
            };
            card = card.child(detail_note("解锁谜面", hint));
        }
        content
            .header(app_header(
                section.emoji(),
                section.label(),
                Some(
                    if entry.unlocked {
                        "已收录"
                    } else {
                        "未解锁"
                    }
                    .into(),
                ),
                on_back,
            ))
            .child(card)
    }
}

fn detail_note(title: &str, description: &str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(3.))
        .rounded(px(10.))
        .px(px(10.))
        .py(px(8.))
        .bg(gpui::rgba(0xfffdf5ad))
        .text_color(rgb(theme::TEXT_BODY))
        .child(
            div()
                .font_weight(FontWeight::BOLD)
                .text_size(px(10.))
                .child(title.to_owned()),
        )
        .child(
            div()
                .text_size(px(11.))
                .line_height(px(16.))
                .child(description.to_owned()),
        )
}
