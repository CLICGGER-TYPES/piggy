use crate::pages::skins::catalog;
use crate::*;
use gpui::prelude::*;
use piggy_core::wardrobe::{SavedWardrobeOutfit, WardrobeSlot, WardrobeState};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, OnceLock},
};
static WARDROBE_IMAGES: OnceLock<Mutex<BTreeMap<String, Arc<gpui::Image>>>> = OnceLock::new();
fn composed_image(slots: &BTreeMap<WardrobeSlot, String>) -> Option<Arc<gpui::Image>> {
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

const SLOTS: [(WardrobeSlot, &str); 6] = [
    (WardrobeSlot::Base, "底色"),
    (WardrobeSlot::Head, "头饰"),
    (WardrobeSlot::Outfit, "服装"),
    (WardrobeSlot::Face, "脸饰"),
    (WardrobeSlot::Back, "背饰"),
    (WardrobeSlot::Prop, "小物"),
];

impl PiggyPanel {
    fn commit_wardrobe(&mut self, mut state: WardrobeState) -> Result<bool, String> {
        catalog().unlock_free_parts(&mut state);
        // Validate before committing. Never replace a working outfit with a broken pack.
        if state.active
            && (!self.view.wardrobe.active || self.view.wardrobe.equipped != state.equipped)
        {
            if !catalog().can_wear(&state) {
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

    fn apply_wardrobe_slots(
        &mut self,
        slots: &BTreeMap<WardrobeSlot, String>,
        cx: &mut Context<Self>,
    ) {
        let mut state = self.view.wardrobe.clone();
        state.equipped = slots.clone();
        state.set_active(true);
        self.persist_wardrobe(state, cx);
    }

    fn wardrobe_slot_row(&self, cx: &mut Context<Self>) -> Div {
        let mut row = div().grid().grid_cols(3).gap(px(5.));
        for (slot, label) in SLOTS {
            let selected = self.wardrobe_slot == slot;
            row = row.child(
                mini_button(
                    gpui::SharedString::from(format!("wardrobe-slot-{slot:?}")),
                    format!(
                        "{label}{}",
                        if self.view.wardrobe.active
                            && self.view.wardrobe.equipped.contains_key(&slot)
                        {
                            " ✓"
                        } else {
                            ""
                        }
                    ),
                    selected,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.wardrobe_slot = slot;
                    cx.notify();
                })),
            );
        }
        row
    }

    fn free_part_grid(&self, cx: &mut Context<Self>) -> Div {
        let slot = self.wardrobe_slot;
        let mut grid = div().grid().grid_cols(3).gap(px(6.));
        for part in catalog().parts.values().filter(|part| part.slot == slot) {
            let id = part.id.clone();
            let label = part.label.clone();
            let selected =
                self.view.wardrobe.active && self.view.wardrobe.equipped.get(&slot) == Some(&id);
            let unlocked = self.view.wardrobe.unlocked_parts.contains(&id)
                || part.source == piggy_core::wardrobe::WardrobeSource::Free;

            let mut preview = BTreeMap::from([(WardrobeSlot::Base, "peach".to_string())]);
            preview.insert(slot, id.clone());
            grid = grid.child(
                look_tile(
                    format!("wardrobe-part-{id}"),
                    &preview,
                    &label,
                    selected,
                    unlocked,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if !unlocked {
                        this.notice = Some("该部件暂不可用".into());
                        cx.notify();
                        return;
                    }
                    let mut state = this.view.wardrobe.clone();
                    if selected && slot != WardrobeSlot::Base {
                        state.equipped.remove(&slot);
                    } else {
                        state.equipped.insert(slot, id.clone());
                    }
                    state.set_active(true);
                    this.persist_wardrobe(state, cx);
                })),
            );
        }
        grid
    }

    fn wardrobe_tabs(&self, cx: &mut Context<Self>) -> Div {
        let mut tabs = div().flex().flex_wrap().justify_center().gap(px(4.));
        for (index, title) in [(0, "👗 自由穿搭"), (1, "✨ 套装库"), (2, "📦 扩展与自定")]
        {
            tabs = tabs.child(
                mini_button(
                    gpui::SharedString::from(format!("wardrobe-tab-{index}")),
                    title,
                    self.wardrobe_tab == index,
                )
                .px(px(5.))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.wardrobe_tab = index;
                    cx.notify();
                })),
            );
        }
        tabs
    }

    fn wardrobe_free_tab(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(9.))
            .child(self.wardrobe_slot_row(cx))
            .child(self.free_part_grid(cx))
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child("点选单品试穿，再点一次卸下。底色始终保留。"),
            )
    }

    fn wardrobe_preview(&self, cx: &mut Context<Self>) -> Div {
        let active = self.view.wardrobe.active;
        let art = if active {
            composed_image(&self.view.wardrobe.equipped).map(gpui::ImageSource::from)
        } else {
            let key = &self.view.current_skin;
            Self::custom_skin_art_path(key)
                .map(Into::into)
                .or_else(|| super::skin_art::embedded_path(key).map(Into::into))
        };
        let missing = !catalog().parts.contains_key("peach");
        let art = art.unwrap_or_else(|| gpui::ImageSource::from("piggy-skin/default"));
        let controls = div()
            .flex()
            .flex_col()
            .gap(px(9.))
            .child(
                mini_button("wardrobe-random", "🎲 随机穿搭", true).on_click(cx.listener(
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
                        this.persist_wardrobe(state, cx);
                    },
                )),
            )
            .child(
                mini_button("wardrobe-reset", "🧹 还原素颜", false).on_click(cx.listener(
                    |this, _, _, cx| {
                        let mut state = this.view.wardrobe.clone();
                        state.equipped = BTreeMap::from([(WardrobeSlot::Base, "peach".into())]);
                        state.set_active(true);
                        this.persist_wardrobe(state, cx);
                    },
                )),
            );
        div()
            .flex()
            .items_center()
            .justify_around()
            .rounded(px(16.))
            .bg(rgb(0xfff3de))
            .border_1()
            .border_color(rgb(theme::BORDER_LIGHT))
            .child(
                gpui::img(art)
                    .size(px(110.))
                    .object_fit(gpui::ObjectFit::Contain),
            )
            .child(if missing {
                div()
                    .w(px(112.))
                    .text_size(px(12.))
                    .child("穿搭资源缺失，可在套装库切换经典皮肤。")
            } else {
                controls
            })
    }

    fn wardrobe_presets_tab(&self, cx: &mut Context<Self>) -> Div {
        let mut content = div().flex().flex_col().gap(px(8.));
        let mut themes = vec!["全部主题".to_string()];
        for preset in &catalog().presets {
            if !themes.contains(&preset.theme) {
                themes.push(preset.theme.clone());
            }
        }
        let mut filters = div().flex().flex_wrap().gap(px(5.));
        for theme in themes {
            let selected = self.wardrobe_theme == theme;
            let key = theme.clone();
            filters = filters.child(
                mini_button(
                    gpui::SharedString::from(format!("wardrobe-theme-{theme}")),
                    theme.clone(),
                    selected,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.wardrobe_theme = key.clone();
                    this.wardrobe_page = 0;
                    cx.notify();
                })),
            );
        }
        let mut row = div().grid().grid_cols(3).gap(px(6.));
        let presets = catalog()
            .presets
            .iter()
            .filter(|preset| {
                self.wardrobe_theme == "全部主题" || preset.theme == self.wardrobe_theme
            })
            .collect::<Vec<_>>();
        let pages = presets.len().div_ceil(6);
        let page = self.wardrobe_page.min(pages.saturating_sub(1));
        for preset in presets.into_iter().skip(page * 6).take(6) {
            let selected = self.view.wardrobe.active && self.view.wardrobe.equipped == preset.slots;
            let unlocked = preset
                .slots
                .values()
                .all(|id| self.view.wardrobe.unlocked_parts.contains(id));
            row = row.child(
                look_tile(
                    format!("wardrobe-preset-{}", preset.id),
                    &preset.slots,
                    &preset.label,
                    selected,
                    unlocked,
                )
                .on_click(
                    cx.listener(move |this, _, _, cx| this.apply_wardrobe_slots(&preset.slots, cx)),
                ),
            );
        }
        content = content.child(filters).child(row);
        if pages > 1 {
            content =
                content.child(
                    div()
                        .flex()
                        .justify_between()
                        .items_center()
                        .child(mini_button("wardrobe-prev", "‹ 上一页", false).on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.wardrobe_page = (page + pages - 1) % pages;
                                cx.notify();
                            }),
                        ))
                        .child(
                            div()
                                .text_size(px(12.))
                                .child(format!("{} / {}", page + 1, pages)),
                        )
                        .child(mini_button("wardrobe-next", "下一页 ›", false).on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.wardrobe_page = (page + 1) % pages;
                                cx.notify();
                            }),
                        )),
                );
        }
        let mut classics = div().flex().flex_wrap().gap(px(6.));
        classics = classics.child(
            mini_button(
                "classic-skin-default",
                "素颜默认",
                !self.view.wardrobe.active && self.view.current_skin == "default",
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.apply_skin_change("default", window, cx);
            })),
        );
        for skin in SKINS {
            let key = skin.key;
            let title = if self.skin_unlocked(key) {
                skin.label.to_string()
            } else {
                format!("🔒 {}", skin.label)
            };
            classics = classics.child(
                mini_button(
                    gpui::SharedString::from(format!("classic-skin-{key}")),
                    title,
                    !self.view.wardrobe.active && self.view.current_skin == key,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_skin_change(key, window, cx);
                })),
            );
        }
        content
            .child(div().font_weight(FontWeight::BOLD).child("经典皮肤"))
            .child(classics)
    }

    fn wardrobe_custom_tab(&self, cx: &mut Context<Self>) -> Div {
        let mut list = div().flex().flex_col().gap(px(6.));
        let loaded = if catalog().pack_names.is_empty() {
            "尚无外部穿搭包".to_string()
        } else {
            format!("已加载穿搭包：{}", catalog().pack_names.join("、"))
        };
        for outfit in &self.view.wardrobe.saved_outfits {
            let id = outfit.id.clone();
            let slots = outfit.slots.clone();
            let name = outfit.label.clone();
            list = list.child(
                div()
                    .flex()
                    .justify_between()
                    .child(name)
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
                            this.persist_wardrobe(state, cx);
                        })),
                    ),
            );
        }
        for skin in &self.view.custom_skins {
            let key = skin.key.clone();
            let label = skin.label.clone();
            list = list.child(
                mini_button(
                    gpui::SharedString::from(format!("classic-imported-{key}")),
                    format!("🖼 {label}"),
                    !self.view.wardrobe.active && self.view.current_skin == key,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_skin_change(&key, window, cx);
                })),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                mini_button("outfit-save", "保存当前搭配", true).on_click(cx.listener(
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
                        this.persist_wardrobe(state, cx);
                    },
                )),
            )
            .child(list)
            .child(
                mini_button("skin-import", "📦 导入玩家 ZIP", false)
                    .on_click(cx.listener(|this, _, _, cx| this.pick_skin_zip(cx))),
            )
            .child(div().child(format!(
                "{loaded} · {} 个部件 · {} 套预设",
                catalog().parts.len(),
                catalog().presets.len()
            )))
    }

    pub(crate) fn render_wardrobe(&mut self, cx: &mut Context<Self>) -> PanelFrame {
        let content = self
            .panel_frame(cx)
            .header(app_header(
                "👗",
                "穿搭小猪",
                None,
                cx.listener(Self::back_click),
            ))
            .child(self.wardrobe_preview(cx))
            .child(self.wardrobe_tabs(cx));
        let body = match self.wardrobe_tab {
            1 => self.wardrobe_presets_tab(cx),
            2 => self.wardrobe_custom_tab(cx),
            _ => self.wardrobe_free_tab(cx),
        };
        content.child(body)
    }
}

fn look_tile(
    id: String,
    slots: &BTreeMap<WardrobeSlot, String>,
    label: &str,
    selected: bool,
    unlocked: bool,
) -> gpui::Stateful<Div> {
    let image = composed_image(slots);
    let text = if !unlocked {
        format!("🔒 {label}")
    } else if selected {
        format!("✓ {label}")
    } else {
        label.to_owned()
    };
    div()
        .id(gpui::SharedString::from(id))
        .flex()
        .flex_col()
        .items_center()
        .cursor_pointer()
        .rounded(px(13.))
        .border_2()
        .py(px(4.))
        .bg(rgb(if selected { 0xffecd2 } else { 0xfffaf1 }))
        .border_color(rgb(if selected {
            theme::PRIMARY_ACTIVE
        } else {
            theme::BORDER_LIGHT
        }))
        .hover(|tile| tile.bg(rgb(0xffefd9)).border_color(rgb(theme::PRIMARY)))
        .child(match image {
            Some(image) => gpui::img(image)
                .size(px(57.))
                .object_fit(gpui::ObjectFit::Contain)
                .into_any_element(),
            None => div()
                .h(px(57.))
                .flex()
                .items_center()
                .text_size(px(11.))
                .child("资源缺失")
                .into_any_element(),
        })
        .child(div().text_size(px(10.)).max_w_full().truncate().child(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_outfit_round_trips_across_classic_switch_and_deletion() {
        let dir = tempfile::tempdir().unwrap();
        let store = SaveStore::new(dir.path());
        let mut panel = PiggyPanel::new();
        let save = store.create_first_run(0).unwrap();
        panel.store = Some(store.clone());
        panel.view = PanelView::from_native(&save);
        panel.save = Some(save);
        let mut state = panel.view.wardrobe.clone();
        assert!(!state.active);
        assert!(state.unlocked_parts.contains("palette"));
        state.active = true;
        state.equipped.insert(WardrobeSlot::Head, "beret".into());
        state.saved_outfits.push(SavedWardrobeOutfit {
            id: "mine".into(),
            label: "春游".into(),
            slots: state.equipped.clone(),
        });
        assert!(panel.commit_wardrobe(state.clone()).unwrap());
        let read = || PanelView::from_native(&store.read_native().unwrap().unwrap()).wardrobe;
        assert_eq!(read(), state);
        let mut bad = state.clone();
        bad.equipped.insert(WardrobeSlot::Head, "palette".into());
        assert!(panel.commit_wardrobe(bad).is_err());
        assert_eq!(read(), state);
        panel.commit_skin_selection("default").unwrap();
        let mut saved = read();
        assert!(!saved.active);
        saved.equipped = saved.saved_outfits.remove(0).slots;
        saved.active = true;
        panel.commit_wardrobe(saved.clone()).unwrap();
        assert_eq!(read(), saved);
        assert!(read().saved_outfits.is_empty());
    }
}
