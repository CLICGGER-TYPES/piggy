use crate::pages::catalog_ui::{PAGE_SIZE, catalog_grid, catalog_tile, pagination};
use crate::pages::skins::catalog;
use crate::*;
use gpui::prelude::*;
use piggy_core::wardrobe::{
    SavedWardrobeOutfit, WardrobePartMeta, WardrobeSlot, WardrobeSource, WardrobeState,
};
use std::{collections::BTreeMap, sync::Arc};
mod thumbnails;
use thumbnails::classic_art;
pub(super) use thumbnails::wardrobe_thumbnail;

// Keep the same footprint for both tabs, including short final pages.
// PanelFrame takes 65 px including header, border and padding.
const PREVIEW: f32 = 72.;
const TAB_GAP: f32 = 4.;
const ACTION_HEIGHT: f32 = 40.;
pub(crate) const HEIGHT: f32 = 65.
    + PREVIEW
    + 32.
    + 2. * 5.
    + 28.
    + super::catalog_ui::GRID_HEIGHT
    + 22.
    + ACTION_HEIGHT
    + 3. * TAB_GAP;

// Keep old clients and room peers on the same look when a preset is worn.
// A custom mix has no lossless single-key representation.
pub(super) fn write_wardrobe(save: &mut NativeSave, state: &WardrobeState) -> Result<(), String> {
    if state.active {
        let key = piggy_core::wardrobe::classic_key(&state.equipped).unwrap_or("default");
        save.pig["skin"] = key.into();
    }
    save.pig["wardrobe"] = serde_json::to_value(state).map_err(|e| e.to_string())?;
    Ok(())
}

fn preview_status(state: &WardrobeState, skin: &str) -> String {
    if state.active
        && (state.equipped.len() > 1
            || state
                .equipped
                .get(&WardrobeSlot::Base)
                .is_some_and(|id| id != "peach"))
    {
        format!("已搭 {} 件", state.equipped.len())
    } else if !state.active && !skin.is_empty() && skin != "default" {
        "导入外观".into()
    } else {
        "素颜默认".into()
    }
}

fn collection_progress(text: String) -> Div {
    div()
        .h(px(28.))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(11.))
        .text_color(rgb(theme::TEXT_MUTED))
        .child(text)
}

pub(super) fn part_thumbnail(part: &WardrobePartMeta) -> Option<Arc<gpui::RenderImage>> {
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
        write_wardrobe(&mut save, &state)?;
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
            .p(px(2.))
            .rounded_full()
            .bg(rgb(0xefe7d6));
        for (index, title) in [(0, "自由搭"), (1, "套装")] {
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
                        if this.wardrobe_tab == index {
                            return;
                        }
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
            .px(px(7.))
            .h(px(ACTION_HEIGHT))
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
                        if this.wardrobe_slot == slot {
                            return;
                        }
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
        let mut grid = catalog_grid();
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
            .gap(px(TAB_GAP))
            .child(slots)
            .child(grid)
            .child(pagination(page, pages, Self::change_wardrobe_page, cx))
            .child(match locked {
                Some(part) => self.locked_part_card(part, cx),
                None => self.wardrobe_actions(cx),
            })
    }

    fn wardrobe_preview(&self, cx: &mut Context<Self>) -> Div {
        let active = self.view.wardrobe.active;
        let art = if active {
            wardrobe_thumbnail(&self.view.wardrobe.equipped).map(gpui::ImageSource::from)
        } else {
            classic_art(&self.view.current_skin)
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
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .h(px(PREVIEW))
            .px(px(10.))
            .rounded(px(16.))
            .bg(rgb(0xfff3de))
            .border_1()
            .border_color(rgb(theme::BORDER_LIGHT))
            .child(
                gpui::img(art)
                    .size(px(64.))
                    .flex_shrink_0()
                    .object_fit(gpui::ObjectFit::Contain),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(12.))
                            .child(preview_status(&self.view.wardrobe, &self.view.current_skin)),
                    )
                    .child(controls),
            )
    }

    fn wardrobe_presets_tab(&self, cx: &mut Context<Self>) -> Div {
        let presets = &catalog().presets;
        let complete_count = presets
            .iter()
            .filter(|preset| {
                preset
                    .slots
                    .values()
                    .all(|id| self.view.wardrobe.unlocked_parts.contains(id))
            })
            .count();
        let saved = &self.view.wardrobe.saved_outfits;
        let total_entries = presets.len() + saved.len() + 1 + self.view.custom_skins.len();
        let pages = total_entries.div_ceil(PAGE_SIZE);
        let page = self.wardrobe_page.min(pages - 1);
        let mut grid = catalog_grid();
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
                let career = missing.is_some_and(|part| part.source == WardrobeSource::Career);
                let buttons = div()
                    .grid()
                    .grid_cols(2)
                    .gap(px(6.))
                    .child(
                        mini_button("preset-wear-owned", "试穿已有", false).on_click(cx.listener(
                            move |this, _, _, cx| this.apply_wardrobe_slots(&partial, cx),
                        )),
                    )
                    .when_some(missing.filter(|_| !career), |row, part| {
                        row.child(mini_button("preset-find", "去商店补齐", true).on_click(
                            cx.listener(move |this, _, window, cx| {
                                this.open_part_shop(part, window, cx)
                            }),
                        ))
                    });
                detail = Some(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px(px(6.))
                        .h(px(ACTION_HEIGHT))
                        .rounded(px(12.))
                        .bg(rgb(0xfff2dc))
                        .child(
                            div()
                                .text_size(px(11.))
                                .child(if career {
                                    "职业解锁".into()
                                } else {
                                    format!("还缺 {} 件", total - owned)
                                })
                                .truncate(),
                        )
                        .child(buttons),
                );
            }
        }
        // Share the six-tile pager with personal outfits and imported ZIPs.
        let visible = page * PAGE_SIZE..(page + 1) * PAGE_SIZE;
        for (i, outfit) in saved.iter().enumerate() {
            if !visible.contains(&(presets.len() + i)) {
                continue;
            }
            let slots = outfit.slots.clone();
            let id = outfit.id.clone();
            let picked = self.wardrobe_pick.as_ref() == Some(&id);
            grid = grid.child(
                catalog_tile(
                    format!("outfit-use-{id}"),
                    wardrobe_thumbnail(&slots),
                    &outfit.label,
                    self.view.wardrobe.active && self.view.wardrobe.equipped == slots,
                    Some(("自存".into(), true)),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.wardrobe_pick = Some(id.clone());
                    this.apply_wardrobe_slots(&slots, cx);
                })),
            );
            if picked {
                let id = outfit.id.clone();
                detail = Some(
                    div()
                        .h(px(ACTION_HEIGHT))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            mini_button("outfit-delete", "删除这套收藏", false).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    let mut state = this.view.wardrobe.clone();
                                    state.saved_outfits.retain(|item| item.id != id);
                                    this.wardrobe_pick = None;
                                    this.persist_wardrobe(state, cx);
                                }),
                            ),
                        ),
                );
            }
        }
        let imports = std::iter::once(("default", "素颜默认")).chain(
            self.view
                .custom_skins
                .iter()
                .map(|skin| (skin.key.as_str(), skin.label.as_str())),
        );
        for (i, (key, label)) in imports.enumerate() {
            if !visible.contains(&(presets.len() + saved.len() + i)) {
                continue;
            }
            let key = key.to_owned();
            grid = grid.child(
                catalog_tile(
                    format!("imported-{key}"),
                    classic_art(&key),
                    label,
                    self.skin_in_use(&key),
                    None,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.wardrobe_pick = None;
                    this.apply_skin_change(&key, window, cx);
                })),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(TAB_GAP))
            .child(collection_progress(format!(
                "已集齐 {complete_count} / {} 套",
                presets.len()
            )))
            .child(grid)
            .child(pagination(page, pages, Self::change_wardrobe_page, cx))
            .child(detail.unwrap_or_else(|| self.wardrobe_actions(cx)))
    }

    fn wardrobe_actions(&self, cx: &mut Context<Self>) -> Div {
        let active = self.view.wardrobe.active;
        let import = if active {
            "导入 ZIP"
        } else {
            "📦 导入皮肤 / 穿搭包 ZIP"
        };
        div()
            .flex()
            .h(px(ACTION_HEIGHT))
            .items_center()
            .justify_between()
            .child(
                mini_button("skin-import", import, true)
                    .when(!active, |button| button.w_full())
                    .on_click(cx.listener(|this, _, _, cx| this.pick_skin_zip(cx))),
            )
            .when(active, |row| {
                row.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child(format!(
                            "我的搭配 · {}",
                            self.view.wardrobe.saved_outfits.len()
                        )),
                )
                .child(
                    mini_button("outfit-save", "保存当前搭配", false).on_click(cx.listener(
                        |this, _, _, cx| {
                            let mut state = this.view.wardrobe.clone();
                            if !state.active {
                                this.notice = Some("请先在自由穿搭或套装库穿上分层搭配。".into());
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
                        },
                    )),
                )
            })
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
            _ => self.wardrobe_free_tab(cx),
        };
        content.child(
            div()
                .flex()
                .flex_col()
                .gap(px(5.))
                .child(self.wardrobe_preview(cx))
                .child(self.wardrobe_tabs(cx))
                .child(body),
        )
    }
}

#[cfg(test)]
mod tests;
