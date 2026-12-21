use crate::pages::catalog_ui::{PAGE_SIZE, catalog_tile, pagination};
use crate::pages::skins::catalog;
use crate::*;
use gpui::prelude::*;
use piggy_core::wardrobe::{
    SavedWardrobeOutfit, WardrobePartMeta, WardrobeSlot, WardrobeSource, WardrobeState,
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, OnceLock},
};
static WARDROBE_IMAGES: OnceLock<Mutex<BTreeMap<String, Arc<gpui::Image>>>> = OnceLock::new();
pub(crate) fn wardrobe_thumbnail(
    slots: &BTreeMap<WardrobeSlot, String>,
) -> Option<Arc<gpui::Image>> {
    let key = format!("{slots:?}");
    let cache = WARDROBE_IMAGES.get_or_init(|| Mutex::new(BTreeMap::new()));
    if let Some(image) = cache.lock().ok()?.get(&key).cloned() {
        return Some(image);
    }
    let bytes = crate::pages::skins::composer().compose(catalog(), slots, false)?;
    let image = Arc::new(gpui::Image::from_bytes(
        gpui::ImageFormat::Png,
        bytes.to_vec(),
    ));
    if let Ok(mut cache) = cache.lock() {
        if cache.len() >= 64 {
            cache.clear();
        }
        cache.insert(key, image.clone());
    }
    Some(image)
}

pub(super) fn part_thumbnail(part: &WardrobePartMeta) -> Option<Arc<gpui::Image>> {
    let mut slots = BTreeMap::from([(WardrobeSlot::Base, "peach".into())]);
    slots.insert(part.slot, part.id.clone());
    wardrobe_thumbnail(&slots)
}

pub(super) const SLOTS: [(WardrobeSlot, &str); 6] = [
    (WardrobeSlot::Base, "肤色"),
    (WardrobeSlot::Outfit, "服饰"),
    (WardrobeSlot::Head, "头饰"),
    (WardrobeSlot::Face, "面饰"),
    (WardrobeSlot::Prop, "手持"),
    (WardrobeSlot::Back, "背饰"),
];

impl PiggyPanel {
    fn validate_outfit(&self, state: &mut WardrobeState) -> Result<(), String> {
        catalog().unlock_free_parts(state);
        // Validate before committing. Never replace a working outfit with a broken pack.
        if state.active
            && (!self.view.wardrobe.active || self.view.wardrobe.equipped != state.equipped)
        {
            if !catalog().can_wear(state) {
                return Err("搭配含缺失或未解锁的部件，已保留原穿搭。".into());
            }
            for blink in [false, true] {
                if super::skins::composer()
                    .compose(catalog(), &state.equipped, blink)
                    .is_none()
                {
                    return Err("无法读取穿搭图片，已保留原穿搭。".into());
                }
            }
        }
        Ok(())
    }

    fn commit_wardrobe(&mut self, mut state: WardrobeState) -> Result<bool, String> {
        self.validate_outfit(&mut state)?;
        let Some(mut save) = self.save.clone() else {
            self.view.wardrobe = state;
            return Ok(false);
        };
        save.pig["wardrobe"] = serde_json::to_value(&state).map_err(|e| e.to_string())?;
        let view = PanelView::from_native(&save);
        self.save_change(save, PendingChange::View(view))?;
        Ok(true)
    }

    fn persist_wardrobe(&mut self, state: WardrobeState, cx: &mut Context<Self>) {
        self.notice = match self.commit_wardrobe(state) {
            Ok(true) => None,
            Ok(false) => Some("穿搭已应用，当前没有可写入的存档。".into()),
            Err(error) => Some(error),
        };
        cx.notify();
    }

    pub(crate) fn apply_wardrobe_slots(
        &mut self,
        slots: &BTreeMap<WardrobeSlot, String>,
        cx: &mut Context<Self>,
    ) {
        let mut state = self.view.wardrobe.clone();
        state.equipped = slots.clone();
        state.set_active(true);
        self.persist_wardrobe(state, cx);
    }

    fn wardrobe_tabs(&self, cx: &mut Context<Self>) -> Div {
        let mut tabs = div()
            .flex()
            .gap(px(3.))
            .p(px(3.))
            .rounded_full()
            .bg(rgb(0xefe7d6));
        for (index, title) in [(0, "自由搭"), (1, "套装"), (2, "经典皮肤")] {
            let selected = self.wardrobe_tab == index;
            tabs = tabs.child(
                div()
                    .id(("wardrobe-tab", index as usize))
                    .flex_1()
                    .h(px(28.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .when(selected, |item| {
                        item.bg(rgb(0xfffbf0)).shadow(vec![theme::tile_shadow(2.)])
                    })
                    .text_size(px(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(if selected {
                        rgb(theme::TEXT)
                    } else {
                        rgb(theme::TEXT_MUTED)
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.wardrobe_tab = index;
                        this.change_wardrobe_page(0);
                        cx.notify();
                    }))
                    .child(title),
            );
        }
        tabs
    }

    fn change_wardrobe_page(&mut self, page: usize) {
        self.wardrobe_page = page;
        self.wardrobe_pick = None;
        self.notice = None;
    }

    fn open_part_shop(
        &mut self,
        part: &WardrobePartMeta,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.route = Route::App(AppKey::Shop);
        self.shop_shelf = None;
        self.shop_ext = None;
        self.shop_pick = None;
        self.wardrobe_shop_open = true;
        self.wardrobe_shop_return = true;
        self.wardrobe_shop_page = if part.source == WardrobeSource::BlindBox {
            2
        } else {
            0
        };
        self.wardrobe_shop_filter = Some(part.slot);
        self.wardrobe_shop_pick = (part.source == WardrobeSource::Shop).then(|| part.id.clone());
        self.wardrobe_shop_pager = catalog()
            .parts
            .values()
            .filter(|p| p.slot == part.slot && p.source == WardrobeSource::Shop)
            .position(|p| p.id == part.id)
            .unwrap_or_default()
            / PAGE_SIZE;
        self.notice = None;
        self.resize_panel(window, cx);
        cx.notify();
    }

    fn buy_and_wear(&mut self, part: &WardrobePartMeta) -> Result<(), String> {
        let mut state = self.view.wardrobe.clone();
        let mut coins = self.view.coins;
        catalog()
            .buy_wardrobe_part(&mut state, &mut coins, &part.id)
            .map_err(|e| e.to_string())?;
        state.equipped.insert(part.slot, part.id.clone());
        state.set_active(true);
        self.validate_outfit(&mut state)?;
        self.save_wardrobe_trade(state, coins)?;
        self.wardrobe_pick = None;
        Ok(())
    }

    fn locked_part_card(&self, part: &'static WardrobePartMeta, cx: &mut Context<Self>) -> Div {
        let short = i64::from(part.price) - self.view.coins;
        let (price, action) = match part.source {
            WardrobeSource::Shop => (
                format!("{} 🪙", part.price),
                Some(if short > 0 {
                    format!("去商店 (差 {short}🪙)")
                } else {
                    "购买并穿戴".to_owned()
                }),
            ),
            WardrobeSource::BlindBox => ("盲盒限定".into(), Some("去抽盲盒".into())),
            WardrobeSource::Career => ("职业解锁".into(), None),
            _ => ("扩展解锁".into(), None),
        };
        div()
            .flex()
            .items_center()
            .gap(px(5.))
            .p(px(7.))
            .rounded(px(12.))
            .bg(rgb(0xfff2dc))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(12.))
                            .child(part.label.clone()),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(10.))
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child(format!(
                                "{} · {price}",
                                super::catalog_ui::rarity_label(part.rarity)
                            )),
                    ),
            )
            .when_some(action, |card, label| {
                card.child(
                    mini_button("wardrobe-unlock", label, true).on_click(cx.listener(
                        move |this, _, window, cx| {
                            if part.source == WardrobeSource::Shop && short <= 0 {
                                this.notice = this.buy_and_wear(part).err();
                                cx.notify();
                            } else {
                                this.open_part_shop(part, window, cx);
                            }
                        },
                    )),
                )
            })
    }

    fn wardrobe_free_tab(&self, cx: &mut Context<Self>) -> Div {
        let mut slots = div()
            .flex()
            .gap(px(2.))
            .px(px(2.))
            .h(px(28.))
            .items_center();
        for (slot, label) in SLOTS {
            slots = slots.child(
                div()
                    .id(("wardrobe-slot", slot as usize))
                    .flex_1()
                    .h(px(26.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(10.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if self.wardrobe_slot == slot {
                        rgb(theme::PRIMARY_ACTIVE)
                    } else {
                        rgb(theme::TEXT_MUTED)
                    })
                    .when(self.wardrobe_slot == slot, |item| {
                        item.bg(rgb(0xf5eee1)).rounded_full()
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.wardrobe_slot = slot;
                        this.change_wardrobe_page(0);
                        cx.notify();
                    }))
                    .child(label),
            );
        }
        let slot = self.wardrobe_slot;
        let parts = catalog()
            .parts
            .values()
            .filter(|p| p.slot == slot)
            .collect::<Vec<_>>();
        let pages = parts.len().div_ceil(PAGE_SIZE).max(1);
        let page = self.wardrobe_page.min(pages - 1);
        let mut grid = div().grid().grid_cols(3).gap(px(5.));
        let mut locked = None;
        for part in parts.into_iter().skip(page * PAGE_SIZE).take(PAGE_SIZE) {
            let state = &self.view.wardrobe;
            let equipped = state.active && state.equipped.get(&slot) == Some(&part.id);
            let owned =
                part.source == WardrobeSource::Free || state.unlocked_parts.contains(&part.id);
            let selected = !owned && self.wardrobe_pick.as_ref() == Some(&part.id);
            if selected {
                locked = Some(part);
            }
            let badge = if equipped {
                Some(("使用中".into(), true))
            } else if !owned {
                Some(("🔒".into(), false))
            } else {
                None
            };
            grid = grid.child(
                catalog_tile(
                    format!("wardrobe-part-{}", part.id),
                    part_thumbnail(part),
                    &part.label,
                    selected,
                    badge,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if !owned {
                        this.wardrobe_pick = Some(part.id.clone());
                        this.notice = None;
                        cx.notify();
                        return;
                    }
                    this.wardrobe_pick = None;
                    let mut outfit = this.view.wardrobe.equipped.clone();
                    if equipped && slot != WardrobeSlot::Base {
                        outfit.remove(&slot);
                    } else {
                        outfit.insert(slot, part.id.clone());
                    }
                    this.apply_wardrobe_slots(&outfit, cx);
                })),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(slots)
            .child(grid)
            .child(pagination(page, pages, Self::change_wardrobe_page, cx))
            .when_some(locked, |body, part| {
                body.child(self.locked_part_card(part, cx))
            })
    }

    fn wardrobe_preview(&self, cx: &mut Context<Self>) -> Div {
        let active = self.view.wardrobe.active;
        let art = if active {
            wardrobe_thumbnail(&self.view.wardrobe.equipped).map(gpui::ImageSource::from)
        } else {
            let key = &self.view.current_skin;
            Self::custom_skin_art_path(key)
                .map(Into::into)
                .or_else(|| super::skin_art::embedded_path(key).map(Into::into))
        };
        let art = art.unwrap_or_else(|| gpui::ImageSource::from("piggy-skin/default"));
        let controls = div()
            .flex()
            .gap(px(4.))
            .child(
                mini_button("wardrobe-random", "🎲 随机", true).on_click(cx.listener(
                    |this, _, _, cx| {
                        let catalog = catalog();
                        let mut state = this.view.wardrobe.clone();
                        catalog.unlock_free_parts(&mut state);
                        let mut random = [0u8; 6];
                        if getrandom::getrandom(&mut random).is_err() {
                            random.copy_from_slice(&now_ms().to_le_bytes()[..6]);
                        }
                        state.equipped.clear();
                        for (slot, _) in SLOTS {
                            let choices: Vec<_> = catalog
                                .parts
                                .values()
                                .filter(|part| {
                                    part.slot == slot && state.unlocked_parts.contains(&part.id)
                                })
                                .collect();
                            if !choices.is_empty() {
                                let item = choices[random[slot as usize] as usize % choices.len()];
                                state.equipped.insert(slot, item.id.clone());
                            }
                        }
                        state.set_active(true);
                        this.wardrobe_pick = None;
                        this.persist_wardrobe(state, cx);
                    },
                )),
            )
            .child(
                mini_button("wardrobe-reset", "↺ 还原", false).on_click(cx.listener(
                    |this, _, _, cx| {
                        let mut state = this.view.wardrobe.clone();
                        state.equipped = BTreeMap::from([(WardrobeSlot::Base, "peach".into())]);
                        state.set_active(true);
                        this.wardrobe_pick = None;
                        this.persist_wardrobe(state, cx);
                    },
                )),
            );
        let state = &self.view.wardrobe;
        let label = if active {
            catalog()
                .presets
                .iter()
                .find(|p| p.slots == state.equipped)
                .map(|p| p.label.clone())
                .unwrap_or_else(|| {
                    state
                        .equipped
                        .values()
                        .filter_map(|id| catalog().parts.get(id).map(|p| p.label.as_str()))
                        .collect::<Vec<_>>()
                        .join("、")
                })
        } else {
            SKINS
                .iter()
                .find(|s| s.key == self.view.current_skin)
                .map(|s| s.label.to_owned())
                .or_else(|| {
                    self.view
                        .custom_skins
                        .iter()
                        .find(|s| s.key == self.view.current_skin)
                        .map(|s| s.label.clone())
                })
                .unwrap_or_else(|| "素颜默认".to_owned())
        };
        let count = if active { state.equipped.len() } else { 0 };
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .h(px(88.))
            .px(px(10.))
            .rounded(px(16.))
            .bg(rgb(0xfff3de))
            .border_1()
            .border_color(rgb(theme::BORDER_LIGHT))
            .child(
                gpui::img(art)
                    .size(px(74.))
                    .flex_shrink_0()
                    .object_fit(gpui::ObjectFit::Contain),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(12.))
                            .child(label),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child(format!("已搭 {count} 件")),
                    )
                    .child(controls),
            )
    }

    fn wardrobe_presets_tab(&self, cx: &mut Context<Self>) -> Div {
        let presets = &catalog().presets;
        let pages = presets.len().div_ceil(PAGE_SIZE).max(1);
        let page = self.wardrobe_page.min(pages - 1);
        let mut grid = div().grid().grid_cols(3).gap(px(5.));
        let mut detail = None;
        for preset in presets.iter().skip(page * PAGE_SIZE).take(PAGE_SIZE) {
            let state = &self.view.wardrobe;
            let total = preset.slots.len();
            let owned = preset
                .slots
                .values()
                .filter(|id| state.unlocked_parts.contains(*id))
                .count();
            let complete = owned == total;
            let selected = if complete {
                state.active && state.equipped == preset.slots
            } else {
                self.wardrobe_pick.as_ref() == Some(&preset.id)
            };
            let badge = if complete {
                "已集齐".to_owned()
            } else {
                format!("{owned}/{total}")
            };
            grid = grid.child(
                catalog_tile(
                    format!("preset-{}", preset.id),
                    wardrobe_thumbnail(&preset.slots),
                    &preset.label,
                    selected,
                    Some((badge, complete)),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if complete {
                        this.wardrobe_pick = None;
                        this.apply_wardrobe_slots(&preset.slots, cx);
                    } else {
                        this.wardrobe_pick = Some(preset.id.clone());
                        this.notice = None;
                        cx.notify();
                    }
                })),
            );
            if selected && !complete {
                let mut partial = preset.slots.clone();
                partial.retain(|_, id| state.unlocked_parts.contains(id));
                partial
                    .entry(WardrobeSlot::Base)
                    .or_insert_with(|| "peach".into());
                let missing = preset
                    .slots
                    .values()
                    .filter(|id| !state.unlocked_parts.contains(*id))
                    .filter_map(|id| catalog().parts.get(id))
                    .min_by_key(|p| p.source != WardrobeSource::Shop);
                let buttons = div()
                    .grid()
                    .grid_cols(2)
                    .gap(px(6.))
                    .child(
                        mini_button("preset-wear-owned", "试穿已有", false).on_click(cx.listener(
                            move |this, _, _, cx| this.apply_wardrobe_slots(&partial, cx),
                        )),
                    )
                    .when_some(missing, |row, part| {
                        row.child(mini_button("preset-find", "去商店补齐", true).on_click(
                            cx.listener(move |this, _, window, cx| {
                                this.open_part_shop(part, window, cx)
                            }),
                        ))
                    });
                detail = Some(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .p(px(8.))
                        .rounded(px(12.))
                        .bg(rgb(0xfff2dc))
                        .child(
                            div()
                                .text_size(px(11.))
                                .child(format!("还缺 {} 件 · {}", total - owned, preset.label))
                                .truncate(),
                        )
                        .child(buttons),
                );
            }
        }
        div()
            .flex()
            .flex_col()
            .gap(px(7.))
            .child(grid)
            .child(pagination(page, pages, Self::change_wardrobe_page, cx))
            .children(detail)
    }

    fn wardrobe_custom_tab(&self, cx: &mut Context<Self>) -> Div {
        let mut list = div().flex().flex_col().gap(px(6.));
        for outfit in &self.view.wardrobe.saved_outfits {
            let id = outfit.id.clone();
            let slots = outfit.slots.clone();
            let name = outfit.label.clone();
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(11.))
                            .child(name),
                    )
                    .child(
                        mini_button(
                            gpui::SharedString::from(format!("outfit-use-{id}")),
                            "应用",
                            false,
                        )
                        .on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.apply_wardrobe_slots(&slots, cx)
                            }),
                        ),
                    )
                    .child(
                        mini_button(
                            gpui::SharedString::from(format!("outfit-delete-{id}")),
                            "删除",
                            false,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let mut state = this.view.wardrobe.clone();
                            state.saved_outfits.retain(|outfit| outfit.id != id);
                            this.wardrobe_pick = None;
                            this.persist_wardrobe(state, cx);
                        })),
                    ),
            );
        }
        let skins = std::iter::once(("default", "素颜默认", true))
            .chain(
                SKINS
                    .iter()
                    .map(|skin| (skin.key, skin.label, self.skin_unlocked(skin.key))),
            )
            .chain(
                self.view
                    .custom_skins
                    .iter()
                    .map(|skin| (skin.key.as_str(), skin.label.as_str(), true)),
            )
            .collect::<Vec<_>>();
        let pages = skins.len().div_ceil(PAGE_SIZE).max(1);
        let page = self.wardrobe_page.min(pages - 1);
        let mut classics = div().grid().grid_cols(3).gap(px(5.));
        for (key, label, unlocked) in skins.into_iter().skip(page * PAGE_SIZE).take(PAGE_SIZE) {
            let art: Option<gpui::ImageSource> = Self::custom_skin_art_path(key)
                .map(Into::into)
                .or_else(|| super::skin_art::embedded_path(key).map(Into::into));
            let selected = !self.view.wardrobe.active && self.view.current_skin == key;
            let key = key.to_owned();
            classics =
                classics.child(
                    catalog_tile(
                        format!("classic-{key}"),
                        art,
                        label,
                        selected,
                        (!unlocked).then(|| ("🔒".into(), false)),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.apply_skin_change(&key, window, cx)
                    })),
                );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(7.))
            .child(classics)
            .child(pagination(page, pages, Self::change_wardrobe_page, cx))
            .when(self.view.wardrobe.active, |body| {
                body.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(theme::TEXT_MUTED))
                                .child(format!(
                                    "我的搭配 · {}",
                                    self.view.wardrobe.saved_outfits.len()
                                )),
                        )
                        .child(mini_button("outfit-save", "保存当前搭配", false).on_click(
                            cx.listener(|this, _, _, cx| {
                                let mut state = this.view.wardrobe.clone();
                                if !state.active {
                                    this.notice =
                                        Some("请先在自由穿搭或套装库穿上分层搭配。".into());
                                    cx.notify();
                                    return;
                                }
                                let id = format!("outfit-{}", now_ms());
                                state.saved_outfits.push(SavedWardrobeOutfit {
                                    id,
                                    label: format!("我的搭配 {}", state.saved_outfits.len() + 1),
                                    slots: state.equipped.clone(),
                                });
                                this.wardrobe_pick = None;
                                this.persist_wardrobe(state, cx);
                            }),
                        )),
                )
            })
            .when(!self.view.wardrobe.saved_outfits.is_empty(), |body| {
                body.child(list)
            })
            .child(
                mini_button("skin-import", "📦 导入皮肤 / 穿搭包 ZIP", true)
                    .w_full()
                    .on_click(cx.listener(|this, _, _, cx| this.pick_skin_zip(cx))),
            )
    }

    pub(crate) fn render_wardrobe(&mut self, cx: &mut Context<Self>) -> PanelFrame {
        let total = catalog().parts.len();
        let owned = catalog()
            .parts
            .keys()
            .filter(|id| self.view.wardrobe.unlocked_parts.contains(*id))
            .count();
        let content = self.panel_frame(cx).header(app_header(
            "🎨",
            "穿搭",
            Some(format!("已解锁 {owned}/{total}").into()),
            cx.listener(Self::back_click),
        ));
        let body = match self.wardrobe_tab {
            1 => self.wardrobe_presets_tab(cx),
            2 => self.wardrobe_custom_tab(cx),
            _ => self.wardrobe_free_tab(cx),
        };
        content.child(
            div()
                .flex()
                .flex_col()
                .gap(px(7.))
                .child(self.wardrobe_preview(cx))
                .child(self.wardrobe_tabs(cx))
                .child(body),
        )
    }
}

#[cfg(test)]
mod tests;
