use crate::*;

impl PiggyPanel {
    pub(crate) fn cast_fishing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.view.fish_bag >= self.view.fish_bag_cap as i64 {
            self.notice = Some(format!(
                "鱼篓已满（{}/{}），先卖几条鱼再抛竿。",
                self.view.fish_bag, self.view.fish_bag_cap
            ));
            self.resize_panel(window, cx);
            cx.notify();
            return;
        }
        if !matches!(self.fishing_phase, FishingPhase::Idle) {
            return;
        }
        if self.view.satiety < 1 {
            self.notice = Some("太饿了，先吃点东西再钓。".to_string());
            cx.notify();
            return;
        }
        let Some((bait_key, _)) = self.selected_fishing_bait() else {
            self.notice = Some("没有鱼饵，先去商店买一点。".to_string());
            cx.notify();
            return;
        };
        if self.has_activity() {
            self.request_switch(SwitchTarget::Fishing, window, cx);
            return;
        }
        let bait_key = bait_key.to_string();
        let fight_mode = match std::env::var("PIGGY_FIGHT_MODE").as_deref() {
            Ok("ring") => piggy_core::fishing::fight::FightMode::Ring,
            Ok("bar") => piggy_core::fishing::fight::FightMode::Bar,
            Ok("pull") => piggy_core::fishing::fight::FightMode::Pull,
            _ => piggy_core::fishing::fight::pick_mode(self.fishing_seed),
        };
        let Some(fish) = pick_fish_with_boost(
            &self.view.fishing_spot,
            now_ms() as u64,
            bait_boost(&bait_key),
        ) else {
            self.notice = Some("这个钓点现在没有鱼。".to_string());
            cx.notify();
            return;
        };
        let mut inventory = self.view.inventory.clone();
        if let Some((_, count)) = inventory
            .iter_mut()
            .find(|(inventory_key, _)| inventory_key == &bait_key)
        {
            *count = (*count - 1).max(0);
        }
        inventory.retain(|(_, count)| *count > 0);
        let mut candidate = self.save.clone();
        if let Some(owner) = candidate
            .as_mut()
            .and_then(|save| save.owner.as_object_mut())
        {
            let mut object = serde_json::Map::new();
            for (key, count) in &inventory {
                object.insert(key.clone(), Value::from(*count));
            }
            owner.insert("inventory".to_string(), Value::Object(object));
        }
        if let Some(pig) = candidate.as_mut().and_then(|save| save.pig.as_object_mut()) {
            let fishing = pig
                .entry("fishing")
                .or_insert_with(|| serde_json::json!({}));
            if let Some(fishing) = fishing.as_object_mut() {
                fishing.insert("bait".to_string(), Value::from(bait_key.clone()));
                fishing.insert("lastFightMode".to_string(), Value::from(fight_mode.key()));
                fishing.insert("lastFightAt".to_string(), Value::from(now_ms()));
            }
        }
        let change = PendingChange::BaitUsed {
            inventory: inventory.clone(),
        };
        match candidate {
            Some(candidate) => {
                if let Err(error) = self.save_change(candidate, change) {
                    self.notice = Some(format!("鱼饵保存失败，可点重试：{error}"));
                    cx.notify();
                    return;
                }
            }
            None => self.apply_change(change),
        }
        self.view.fishing_bait.clone_from(&bait_key);
        self.fishing_gear = None;
        let preview = FishingPreview {
            key: fish.key.to_string(),
            label: fish.label.to_string(),
            emoji: fish.emoji,
            rarity: fish.rarity,
            fight: fight_mode,
        };
        let bait_label = item_by_key(&bait_key)
            .map(|item| item.label)
            .unwrap_or("鱼饵");
        self.notice = Some(format!("抛竿了，等鱼咬钩（消耗 1 个{bait_label}）"));
        self.fishing_phase = FishingPhase::Waiting(preview);
        self.fishing_fight_generation = self.fishing_fight_generation.wrapping_add(1);
        let generation = self.fishing_fight_generation;
        let (min, max) = match self.view.fishing_rod {
            4.. => (1500, 4000),
            3 => (2000, 5000),
            2 => (2500, 6500),
            _ => (3000, 8000),
        };
        let (seed, _) = fishing_roll(self.fishing_seed);
        self.fishing_seed = seed;
        let wait = Duration::from_millis(min + seed % (max - min + 1));
        cx.spawn(async move |this, cx| {
            Timer::after(wait).await;
            let _ = this.update(cx, |state, cx| {
                if state.fishing_fight_generation == generation {
                    state.reveal_fishing_bite(cx);
                }
            });
        })
        .detach();
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn reveal_fishing_bite(&mut self, cx: &mut Context<Self>) {
        if let FishingPhase::Waiting(fish) = &self.fishing_phase {
            self.fishing_phase = FishingPhase::Bite(fish.clone());
            if self.route == Route::App(AppKey::Fishing) {
                self.notice = Some("鱼咬钩了！点「提竿」".into());
            }
            cx.notify();
        }
    }

    pub(crate) fn leave_fishing(&mut self) {
        self.fishing_gear = None;
        if !self.dev.enabled
            || !matches!(
                self.fishing_phase,
                FishingPhase::Waiting(_) | FishingPhase::Bite(_)
            )
        {
            self.fishing_phase = FishingPhase::Idle;
            self.fishing_fight_generation = self.fishing_fight_generation.wrapping_add(1);
        }
    }
}
