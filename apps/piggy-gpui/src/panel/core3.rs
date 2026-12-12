use crate::*;

impl PiggyPanel {
    pub(crate) fn bag_diary(&self) -> Vec<String> {
        let mut entries: Vec<_> = self
            .save
            .as_ref()
            .and_then(|save| save.pig.get("diary"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|row| {
                let body = row
                    .as_str()
                    .or_else(|| row.get("body").and_then(Value::as_str));
                let notes = row
                    .get("careNotes")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str);
                let text = body
                    .into_iter()
                    .filter(|body| !body.is_empty())
                    .chain(notes)
                    .collect::<Vec<_>>()
                    .join("\n");
                if text.is_empty() {
                    return None;
                }
                Some(if let Some(day) = row.get("day").and_then(Value::as_str) {
                    format!("{day} · {text}")
                } else {
                    text
                })
            })
            .collect();
        if entries.is_empty() {
            entries.clone_from(&self.view.memories);
        }
        entries
    }

    pub(crate) fn bag_shelf_count(&self, shelf: BagShelf) -> i64 {
        match shelf {
            BagShelf::Diary => self.bag_diary().len() as i64,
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

    pub(crate) fn bag_height(&self) -> f32 {
        let shelf = self.bag_shelf;
        if shelf == BagShelf::Overview {
            let has_bait = self.bag_shelf_count(BagShelf::Bait) > 0;
            return if self.view.fish_bag > 0 && has_bait {
                384.
            } else {
                NINE_GRID_HEIGHT
            };
        }
        if shelf == BagShelf::Diary {
            let entries = self.bag_diary().len();
            return if entries == 0 {
                NINE_GRID_HEIGHT
            } else {
                (180. + entries.div_ceil(3) as f32 * 75.)
                    .clamp(NINE_GRID_HEIGHT, theme::PANEL_HEIGHT)
            };
        }
        let items = if shelf == BagShelf::Souvenir {
            self.view.souvenir_list.as_array().map_or(0, Vec::len)
        } else {
            self.view
                .inventory
                .iter()
                .filter(|(key, count)| {
                    *count > 0 && item_by_key(key).is_some_and(|item| shelf.contains(item.kind))
                })
                .count()
        };
        let stat_height = if shelf.shows_stats() {
            pages::bag::STAT_STRIP_HEIGHT
        } else {
            0.
        };
        if items == 0 {
            return (stat_height
                + if shelf.shop_shelf().is_some() {
                    142.
                } else {
                    APP_HEIGHT
                })
            .max(NINE_GRID_HEIGHT);
        }
        let cure_height = if self
            .view
            .needed_cure
            .as_deref()
            .and_then(item_by_key)
            .is_some_and(|item| shelf.contains(item.kind))
        {
            22.
        } else {
            0.
        };
        (63. + items.div_ceil(3) as f32 * 75. + cure_height + stat_height).max(NINE_GRID_HEIGHT)
    }

    pub(crate) fn home_pages(&self) -> usize {
        self.home_apps().count().div_ceil(HOME_PAGE_SIZE)
    }

    pub(crate) fn offline_change_from_candidate(&self, candidate: &NativeSave) -> PendingChange {
        let coins = candidate
            .owner
            .get("coins")
            .and_then(Value::as_i64)
            .unwrap_or(self.view.coins);
        let happiness = candidate
            .pig
            .get("happiness")
            .and_then(Value::as_u64)
            .map(|value| value.min(100) as u8)
            .unwrap_or(self.view.happiness);
        let satiety = candidate
            .pig
            .get("satiety")
            .and_then(Value::as_u64)
            .map(|value| value.min(100) as u8)
            .unwrap_or(self.view.satiety);
        let cleanliness = candidate
            .pig
            .get("cleanliness")
            .and_then(Value::as_u64)
            .map(|value| value.min(100) as u8)
            .unwrap_or(self.view.cleanliness);
        let lessons = candidate
            .pig
            .get("lessons")
            .cloned()
            .unwrap_or_else(|| self.view.lessons.clone());
        let pig_interests = candidate
            .pig
            .get("interests")
            .cloned()
            .unwrap_or_else(|| self.view.pig_interests.clone());
        let auto_fish = candidate
            .pig
            .get("autoFish")
            .and_then(Value::as_bool)
            .unwrap_or(self.view.auto_fish);
        let auto_fish_at = candidate
            .pig
            .get("autoFishAt")
            .and_then(Value::as_i64)
            .unwrap_or(self.view.auto_fish_at);
        let auto_fish_every = candidate
            .pig
            .get("autoFishEvery")
            .and_then(Value::as_i64)
            .unwrap_or(self.view.auto_fish_every);
        let fish_list = candidate
            .pig
            .get("fishing")
            .and_then(|fishing| fishing.get("bag"))
            .cloned()
            .unwrap_or_else(|| self.view.fish_list.clone());
        let trait_value = |key: &str, fallback: i32| {
            candidate
                .pig
                .get("traits")
                .and_then(|traits| traits.get(key))
                .and_then(Value::as_i64)
                .map(|value| value.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32)
                .unwrap_or(fallback)
        };
        let intel = trait_value("intel", self.view.intel);
        let charm = trait_value("charm", self.view.charm);
        let strong = trait_value("strong", self.view.strong);
        let souvenirs = candidate
            .owner
            .get("souvenirs")
            .cloned()
            .unwrap_or_else(|| self.view.souvenir_list.clone());
        let dex = candidate
            .owner
            .get("dex")
            .cloned()
            .unwrap_or_else(|| self.view.dex.clone());
        let activity = candidate
            .pig
            .get("activity")
            .filter(|activity| activity.is_object())
            .cloned();
        PendingChange::Offline {
            coins,
            happiness,
            satiety,
            cleanliness,
            lessons,
            pig_interests,
            auto_fish,
            auto_fish_at,
            auto_fish_every,
            fish_list,
            intel,
            charm,
            strong,
            souvenirs,
            dex,
            activity,
        }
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
        let report = settle_offline(&mut candidate, now_ms());
        self.offline_report = Some(report.clone());
        if !report.changed {
            cx.notify();
            return;
        }
        let change = self.offline_change_from_candidate(&candidate);
        let message = offline_notice(&report);
        self.pet_line(
            piggy_core::motion::PetMotionState::Speak,
            "你回来啦，我一直在这儿。".into(),
        );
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
        Some(count)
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
                    .filter(|entry| self.dex_acquired(section, entry.key).is_some())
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
        match result {
            Ok(backed_up) => {
                self.notice = Some(if !self.view.sound_on {
                    "音效已关".to_string()
                } else if backed_up {
                    "音效已开（旧档已备份）".to_string()
                } else {
                    "音效已开（没有找到可写入的存档）".to_string()
                });
            }
            Err(error) => self.notice = Some(format!("保存失败：{error}")),
        }
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn apply_panel_scale(
        &mut self,
        scale: u8,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_panel_scale_field(save, scale);
        }
        let change = PendingChange::PanelScale(scale);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) => format!("面板尺寸已设为 {scale}%（已保存）"),
            Err(error) => format!("保存失败：{error}"),
        });
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn apply_bubble_scale(
        &mut self,
        scale: u8,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_bubble_scale_field(save, scale);
        }
        let change = PendingChange::BubbleScale(scale);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) => format!("气泡大小已设为 {scale}%（已保存）"),
            Err(error) => format!("保存失败：{error}"),
        });
        self.resize_panel(window, cx);
        cx.notify();
    }
}
