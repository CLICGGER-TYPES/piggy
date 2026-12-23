use crate::*;

impl PiggyPanel {
    pub(crate) fn bag_shelf_count(&self, shelf: BagShelf) -> i64 {
        match shelf {
            BagShelf::Diary => self.bag_diary().len() as i64,
            BagShelf::Fish => self.view.fish_bag,
            BagShelf::Wallet => self.wallets().count() as i64,
            BagShelf::Souvenir => self
                .view
                .souvenir_list
                .as_array()
                .map_or(0, |list| list.len() as i64),
            _ => self
                .view
                .inventory
                .iter()
                .filter(|(key, count)| {
                    *count > 0 && item_by_key(key).is_some_and(|item| shelf.contains(item.kind))
                })
                .map(|(_, count)| count)
                .sum(),
        }
    }

    pub(crate) fn bag_tile_count(&self) -> usize {
        let shelf = self.bag_shelf;
        match shelf {
            BagShelf::Overview => self.bag_categories().count(),
            BagShelf::Diary | BagShelf::Souvenir => self.bag_shelf_count(shelf) as usize,
            _ => self.bag_items(shelf).count(),
        }
    }

    pub(crate) fn bag_height(&self) -> f32 {
        let shelf = self.bag_shelf;
        let count = self.bag_tile_count();
        let stats = if count > 0 && shelf.shows_stats() {
            pages::bag::STAT_STRIP_HEIGHT
        } else {
            0.
        };
        let extra = match shelf {
            BagShelf::Diary if self.bag_diary_index.is_some() || count > HOME_PAGE_SIZE => 150.,
            BagShelf::Souvenir | BagShelf::Medicine | BagShelf::Promotion if count > 0 => 18.,
            _ => 0.,
        };
        NINE_GRID_HEIGHT + stats + pager_height(count) + extra
    }

    pub(crate) fn home_pages(&self) -> usize {
        (self.home_apps().count() + 1).div_ceil(HOME_PAGE_SIZE)
    }

    pub(crate) fn offline_change_from_candidate(&self, candidate: &NativeSave) -> PendingChange {
        PendingChange::Offline(PanelView::from_native(candidate))
    }

    pub(crate) fn status_hints(&self) -> Vec<&'static str> {
        let mut hints = Vec::new();
        if self.view.satiety < 30 {
            hints.push("🍚 饱食偏低，去背包喂点东西");
        }
        if self.view.happiness < 30 {
            hints.push("❤️ 心情低落，摸摸或玩耍");
        }
        if self.view.cleanliness < 30 {
            hints.push("🫧 清洁偏低，该洗澡了");
        }
        if self.view.health * 3 < self.view.max_health {
            hints.push("💚 健康偏低，注意休息");
        }
        hints
    }

    pub(crate) fn offline_status_text(&self) -> Option<String> {
        let report = self.offline_report.as_ref()?;
        offline_decay_text(report)
    }

    pub(crate) fn settle_offline_once(&mut self, cx: &mut Context<Self>) {
        if self.startup_settled {
            return;
        }
        self.startup_settled = true;
        let Some(mut candidate) = self.save.clone() else {
            return;
        };
        let report = settle_offline_with_fishing(
            &mut candidate,
            now_ms(),
            self.view.extension_enabled("fishing"),
        );
        self.offline_report = Some(report.clone());
        if !report.changed {
            cx.notify();
            return;
        }
        let change = self.offline_change_from_candidate(&candidate);
        let message = offline_notice(&report);
        self.notice = Some(match self.save_change(candidate, change) {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("{message}；保存失败，可点重试：{error}"),
        });
        cx.notify();
    }

    pub(crate) fn dex_acquired(&self, section: DexSection, key: &str) -> Option<i64> {
        if section == DexSection::Achievements {
            return self
                .view
                .achievements
                .iter()
                .find(|entry| entry.def.key == key && entry.acquired)
                .map(|entry| entry.progress.max(1));
        }
        let entries = self.view.dex.get(section.key())?.as_object()?;
        let entry = entries.get(key)?;
        let count = entry
            .get("count")
            .and_then(Value::as_i64)
            .unwrap_or(1)
            .max(1);
        Some(if section == DexSection::Skins {
            1
        } else {
            count
        })
    }

    pub(crate) fn dex_got(&self, section: DexSection) -> usize {
        match section {
            DexSection::Achievements => self
                .view
                .achievements
                .iter()
                .filter(|entry| entry.acquired)
                .count(),
            DexSection::Forms => FORMS
                .iter()
                .filter(|entry| self.dex_acquired(section, entry.key).is_some())
                .count(),
            DexSection::Skins => {
                SKINS
                    .iter()
                    .filter(|entry| {
                        self.dex_acquired(section, entry.key).is_some()
                            || (entry.key != "mint" && self.skin_unlocked(entry.key))
                    })
                    .count()
                    + self.view.custom_skins.len()
            }
            DexSection::Fish => FISH
                .iter()
                .filter(|entry| self.dex_acquired(section, entry.key).is_some())
                .count(),
            DexSection::Items => ITEMS
                .iter()
                .filter(|entry| entry.kind != ItemKind::Dress)
                .filter(|entry| self.dex_acquired(section, entry.key).is_some())
                .count(),
            DexSection::Souvenirs => self.dex_entries_len(section),
        }
    }

    pub(crate) fn dex_entries_len(&self, section: DexSection) -> usize {
        match section {
            DexSection::Achievements => piggy_core::achievements::ACHIEVEMENTS.len(),
            DexSection::Forms => FORMS.len(),
            DexSection::Skins => SKINS.len() + self.view.custom_skins.len(),
            DexSection::Fish => FISH.len(),
            DexSection::Items => ITEMS
                .iter()
                .filter(|entry| entry.kind != ItemKind::Dress)
                .count(),
            DexSection::Souvenirs => self
                .view
                .dex
                .get("souvenirs")
                .and_then(Value::as_object)
                .map(|map| map.len())
                .unwrap_or(0),
        }
    }

    pub(crate) fn apply_sound(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_sound_field(save, on);
        }
        let change = PendingChange::Sound(on);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        if on {
            self.play_sound(sound::Effect::Click);
        }
        self.notice = result.err().map(|error| format!("保存失败：{error}"));
        self.resize_panel(window, cx);
        cx.notify();
    }
}
