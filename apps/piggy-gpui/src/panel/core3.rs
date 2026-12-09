use crate::*;

impl PiggyPanel {
    pub(crate) fn bag_height(&self) -> f32 {
        let shelf = self.bag_shelf;
        let rows = if shelf == BagShelf::Souvenir {
            self.view
                .souvenir_list
                .as_array()
                .map(|list| list.len())
                .unwrap_or(0)
                .div_ceil(3)
        } else {
            let kind = shelf.kind();
            self.view
                .inventory
                .iter()
                .filter(|(key, _)| {
                    item_by_key(key)
                        .map(|item| Some(piggy_core::items::shelf_of(item.kind)) == kind)
                        .unwrap_or(false)
                })
                .count()
                .div_ceil(3)
        };
        let wrap_extra = if self.panel_width() < theme::PANEL_WIDTH {
            28.
        } else {
            0.
        };
        if rows == 0 {
            APP_HEIGHT
        } else {
            BAG_BASE_HEIGHT + 56. + wrap_extra + (rows.saturating_sub(1) as f32) * BAG_ROW_HEIGHT
        }
    }

    pub(crate) fn home_pages(&self) -> usize {
        AppKey::ALL.len().div_ceil(HOME_PAGE_SIZE)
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

    pub(crate) fn dialogue_bubble(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.view.quiet {
            return div().into_any_element();
        }
        let mood = mood_for(self.view.satiety, self.view.happiness, self.view.health);
        let line = self
            .dialogue_reply
            .clone()
            .unwrap_or_else(|| line_for(mood, self.dialogue_index).to_string());
        let text_size = 10. * f32::from(self.view.bubble_scale) / 100.;
        div()
            .mb(px(6.))
            .px(px(9.))
            .py(px(7.))
            .rounded(px(12.))
            .border_2()
            .border_color(rgb(theme::BORDER_LIGHT))
            .bg(rgb(theme::BG_INPUT))
            .text_size(px(text_size))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(theme::TEXT_BODY))
            .child(format!("🐷 {line}"))
            .child(div().flex().justify_end().mt(px(4.)).child(
                mini_button("dialogue-next", "换一句", false).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.dialogue_index = this.dialogue_index.wrapping_add(1);
                        cx.notify();
                    },
                )),
            ))
            .into_any_element()
    }

    pub(crate) fn dialogue_input_row(&mut self, cx: &mut Context<Self>) -> Div {
        if self.view.quiet {
            return div();
        }
        if self.dialogue_input.is_none() {
            self.dialogue_input =
                Some(cx.new(|cx| TextField::new(String::new(), "和猪猪说句话", Some(60), cx)));
        }
        let input = self.dialogue_input.clone().expect("input created");
        div()
            .flex()
            .items_center()
            .gap(px(4.))
            .mb(px(6.))
            .child(div().flex_1().min_w_0().child(input))
            .child(
                mini_button("dialogue-send", "说", true).on_click(cx.listener(|this, _, _, cx| {
                    let Some(input) = this.dialogue_input.as_ref() else {
                        return;
                    };
                    let text = input.read(cx).content().trim().to_string();
                    if text.is_empty() {
                        return;
                    }
                    let mood = mood_for(this.view.satiety, this.view.happiness, this.view.health);
                    let reply = reply_to(&text, mood);
                    this.pet_line(piggy_core::motion::PetMotionState::Speak, reply.clone());
                    this.dialogue_reply = Some(reply);
                    this.dialogue_input = None;
                    cx.notify();
                })),
            )
    }

    pub(crate) fn persist_onboarding_progress(
        &mut self,
        step: u8,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut candidate) = self.save.clone() else {
            return;
        };
        update_onboarding_progress_field(
            &mut candidate,
            step,
            &self.onboarding_name,
            &self.onboarding_skin,
        );
        stamp_last_seen(&mut candidate);
        match self.write_candidate(&candidate) {
            Ok(_) => {
                self.save = Some(candidate);
            }
            Err(error) => {
                self.notice = Some(format!("引导进度保存失败：{error}"));
            }
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn finish_onboarding(
        &mut self,
        skip: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = if skip {
            self.view.name.clone()
        } else {
            let typed = self.onboarding_name.trim().to_string();
            if typed.is_empty() {
                "猪猪".to_string()
            } else {
                typed
            }
        };
        let skin = if skip {
            self.view.current_skin.clone()
        } else {
            self.onboarding_skin.clone()
        };
        let change = PendingChange::Onboarding {
            name: name.clone(),
            skin: skin.clone(),
        };
        let result = match self.save.clone() {
            Some(mut candidate) => {
                update_onboarding_field(&mut candidate, &name, &skin);
                self.save_change(candidate, change)
            }
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        match result {
            Ok(_) => {
                self.route = Route::Home;
                self.onboarding_step = 0;
                self.onboarding_input = None;
                self.notice = Some(format!("欢迎，{name}！点图标开始和小猪生活。"));
                window.resize(size(px(self.panel_width()), px(self.height_for())));
                cx.notify();
            }
            Err(error) => {
                self.notice = Some(format!("新手引导保存失败，可重试：{error}"));
                cx.notify();
            }
        }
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
            sound::play_click(self.view.volume);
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
        window.resize(size(px(self.panel_width()), px(self.height_for())));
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
        window.resize(size(px(self.panel_width()), px(self.height_for())));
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
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }
}
