use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn selected_fishing_bait(&self) -> Option<(&str, i64)> {
        let key = self.view.fishing_bait.as_str();
        self.view
            .inventory
            .iter()
            .find(|(inventory_key, _)| inventory_key == key)
            .filter(|(_, count)| *count > 0)
            .map(|(_, count)| (key, *count))
    }

    pub(crate) fn buy_fishing_bait(
        &mut self,
        key: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let result = buy_bait(&mut candidate, key, 5, now_ms());
        let (label, total) = match result {
            Ok(result) => result,
            Err(reason) => {
                self.notice = Some(reason);
                cx.notify();
                return;
            }
        };
        let coins = candidate
            .owner
            .get("coins")
            .and_then(Value::as_i64)
            .unwrap_or(self.view.coins);
        let inventory = candidate
            .owner
            .get("inventory")
            .and_then(Value::as_object)
            .map(|inventory| {
                inventory
                    .iter()
                    .filter_map(|(key, value)| {
                        let count = value.as_i64().unwrap_or(0);
                        (count > 0).then(|| (key.clone(), count))
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_else(|| self.view.inventory.clone());
        let change = PendingChange::BaitBuy { coins, inventory };
        self.notice = Some(match self.save_change(candidate, change) {
            Ok(_) => format!("买了 {label} ×5：-{total}🪙（已保存）"),
            Err(error) => format!("鱼饵购买保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn apply_fishing_spot(
        &mut self,
        key: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let already_owned = self.view.owned_spots.iter().any(|owned| owned == key);
        let result = if already_owned {
            switch_spot(&mut candidate, key)
        } else {
            buy_spot(&mut candidate, key, now_ms())
        };
        let spot = match result {
            Ok(spot) => spot,
            Err(reason) => {
                self.notice = Some(reason);
                cx.notify();
                return;
            }
        };
        let coins = candidate
            .owner
            .get("coins")
            .and_then(Value::as_i64)
            .unwrap_or(self.view.coins);
        let owned = owned_spots(&candidate);
        let change = PendingChange::Spot {
            key: key.to_string(),
            coins,
            owned,
        };
        let message = if already_owned {
            format!("已切换到{}", spot.label)
        } else {
            format!("购买并切换到{}：-{}🪙", spot.label, spot.price)
        };
        self.notice = Some(match self.save_change(candidate, change) {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("钓点保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn apply_fishing_rod(
        &mut self,
        level: u8,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let already_owned = self.view.owned_rods.contains(&level);
        let result = if already_owned {
            switch_rod(&mut candidate, level)
        } else {
            buy_rod(&mut candidate, level, now_ms())
        };
        let rod = match result {
            Ok(rod) => rod,
            Err(reason) => {
                self.notice = Some(reason);
                cx.notify();
                return;
            }
        };
        let coins = candidate
            .owner
            .get("coins")
            .and_then(Value::as_i64)
            .unwrap_or(self.view.coins);
        let owned = owned_rods(&candidate);
        let change = PendingChange::Rod {
            level,
            coins,
            owned: owned.clone(),
        };
        let message = if !already_owned {
            format!("购买并换上了{}：-{}🪙", rod.label, rod.price)
        } else {
            format!("已换上{}", rod.label)
        };
        self.notice = Some(match self.save_change(candidate, change) {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("鱼竿保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn apply_fishing_bait(
        &mut self,
        key: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        if let Err(reason) = select_bait(&mut candidate, key) {
            self.notice = Some(reason);
            cx.notify();
            return;
        }
        let change = PendingChange::BaitSelect(key.to_string());
        self.notice = Some(match self.save_change(candidate, change) {
            Ok(_) => {
                let label = item_by_key(key).map(|item| item.label).unwrap_or("鱼饵");
                format!("鱼饵已选：{label}（已保存）")
            }
            Err(error) => format!("鱼饵保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn cast_fishing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.view.fish_bag >= self.view.fish_bag_cap as i64 {
            self.notice = Some(format!(
                "鱼篓已满（{}/{}），先卖几条鱼再抛竿。",
                self.view.fish_bag, self.view.fish_bag_cap
            ));
            window.resize(size(px(self.panel_width()), px(self.height_for())));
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
                .or_insert_with(|| Value::from(serde_json::json!({})));
            if let Some(fishing) = fishing.as_object_mut() {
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
        let preview = FishingPreview {
            key: fish.key.to_string(),
            label: fish.label.to_string(),
            emoji: fish.emoji,
            rarity: fish.rarity,
            fight: match std::env::var("PIGGY_FIGHT_MODE").as_deref() {
                Ok("ring") => piggy_core::fishing::fight::FightMode::Ring,
                Ok("bar") => piggy_core::fishing::fight::FightMode::Bar,
                Ok("pull") => piggy_core::fishing::fight::FightMode::Pull,
                _ => {
                    piggy_core::fishing::fight::pick_mode(self.fishing_seed ^ fish.key.len() as u64)
                }
            },
        };
        let bait_label = item_by_key(&bait_key)
            .map(|item| item.label)
            .unwrap_or("鱼饵");
        self.notice = Some(format!(
            "{} 鱼咬钩了！点「提竿」（消耗 1 个{bait_label}）",
            preview.emoji
        ));
        self.fishing_phase = FishingPhase::Bite(preview);
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn hook_fishing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let FishingPhase::Bite(fish) = self.fishing_phase.clone() else {
            return;
        };
        let rod = RODS
            .iter()
            .find(|rod| u32::from(rod.level) == u32::from(self.view.fishing_rod))
            .unwrap_or(&RODS[0]);
        let (gain, decay, seconds) = fish_fight_params(&fish.key, fish.rarity, rod);
        let mode = fish.fight;
        self.fishing_phase = FishingPhase::Fight {
            fish,
            mode,
            misses: 0,
            progress: 20,
            gain,
            decay,
            pulls: 0,
            ends_at: Instant::now() + Duration::from_secs(seconds),
        };
        self.notice = Some("上钩了！快速连点「拉！」，别让它跑掉。".to_string());
        self.start_fishing_fight_timer(cx);
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn start_fishing_fight_timer(&mut self, cx: &mut Context<Self>) {
        self.fishing_fight_generation = self.fishing_fight_generation.wrapping_add(1);
        let generation = self.fishing_fight_generation;
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_millis(500)).await;
                let keep_going = this
                    .update(cx, |state, cx| {
                        if state.fishing_fight_generation != generation {
                            return false;
                        }
                        let FishingPhase::Fight {
                            fish,
                            mode,
                            misses,
                            progress,
                            gain,
                            decay,
                            pulls,
                            ends_at,
                        } = state.fishing_phase.clone()
                        else {
                            return false;
                        };
                        if Instant::now() >= ends_at {
                            state.fishing_phase = FishingPhase::Idle;
                            state.notice = Some("鱼脱钩了…再抛一竿试试。".to_string());
                            cx.notify();
                            return false;
                        }
                        let progress = if mode == piggy_core::fishing::fight::FightMode::Ring {
                            progress
                        } else {
                            progress.saturating_sub(decay)
                        };
                        if progress == 0 {
                            state.fishing_phase = FishingPhase::Idle;
                            state.notice = Some("鱼脱钩了…再抛一竿试试。".to_string());
                            cx.notify();
                            false
                        } else {
                            state.fishing_phase = FishingPhase::Fight {
                                fish,
                                mode,
                                misses,
                                progress,
                                gain,
                                decay,
                                pulls,
                                ends_at,
                            };
                            cx.notify();
                            true
                        }
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn pull_fishing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let FishingPhase::Fight {
            fish,
            mode,
            misses,
            progress,
            gain,
            decay,
            pulls,
            ends_at,
        } = self.fishing_phase.clone()
        else {
            return;
        };
        if Instant::now() >= ends_at {
            self.fishing_phase = FishingPhase::Idle;
            self.notice = Some("鱼脱钩了…再抛一竿试试。".to_string());
            cx.notify();
            return;
        }
        let rod = RODS
            .iter()
            .find(|rod| u32::from(rod.level) == u32::from(self.view.fishing_rod))
            .unwrap_or(&RODS[0]);
        let chance = fish_escape_chance(&fish.key, rod, &self.view.fishing_bait, pulls);
        let (seed, roll) = fishing_roll(self.fishing_seed);
        self.fishing_seed = seed;
        let (next, misses) = match mode {
            piggy_core::fishing::fight::FightMode::Ring => {
                if roll < 0.35 {
                    let misses = misses + 1;
                    if misses >= 3 {
                        self.fishing_phase = FishingPhase::Idle;
                        self.fishing_fight_generation =
                            self.fishing_fight_generation.wrapping_add(1);
                        self.notice = Some("圆盘空了三次，鱼跑掉了。".to_string());
                        cx.notify();
                        return;
                    }
                    (progress, misses)
                } else {
                    (progress.saturating_add(25), misses)
                }
            }
            piggy_core::fishing::fight::FightMode::Bar => {
                if roll < 0.12 {
                    (progress.saturating_sub(8), misses)
                } else {
                    (progress.saturating_add(18), misses)
                }
            }
            piggy_core::fishing::fight::FightMode::Pull => {
                if roll < chance {
                    self.fishing_phase = FishingPhase::Idle;
                    self.fishing_fight_generation = self.fishing_fight_generation.wrapping_add(1);
                    self.notice = Some(format!("鱼挣脱了！逃脱风险 {:.0}%", chance * 100.));
                    cx.notify();
                    return;
                }
                (progress.saturating_add(gain), misses)
            }
        };
        if next >= 100 {
            self.fishing_phase = FishingPhase::Idle;
            self.fishing_fight_generation = self.fishing_fight_generation.wrapping_add(1);
            self.settle_manual_fish(fish, window, cx);
        } else {
            self.fishing_phase = FishingPhase::Fight {
                fish,
                mode,
                misses,
                progress: next,
                gain,
                decay,
                pulls: pulls.saturating_add(1),
                ends_at,
            };
            cx.notify();
        }
    }

    pub(crate) fn settle_manual_fish(
        &mut self,
        fish: FishingPreview,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let Some(catch) = award_manual_fish(&mut candidate, &fish.key, now_ms()) else {
            self.notice = Some("鱼获写入失败。".to_string());
            cx.notify();
            return;
        };
        let dex = candidate
            .owner
            .get("dex")
            .cloned()
            .unwrap_or_else(|| self.view.dex.clone());
        let fish_list = candidate
            .pig
            .get("fishing")
            .and_then(|fishing| fishing.get("bag"))
            .cloned()
            .unwrap_or_else(|| self.view.fish_list.clone());
        let change = PendingChange::FishCatch { dex, fish_list };
        let message = format!("钓到「{}」{}", catch.label, catch.emoji);
        self.fishing_phase = FishingPhase::Caught(fish);
        let result = self.save_change(candidate, change);
        self.notice = Some(match result {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("鱼获保存失败，可点重试：{error}"),
        });
        cx.spawn(async move |this, cx| {
            Timer::after(Duration::from_secs(5)).await;
            let _ = this.update(cx, |state, cx| {
                if matches!(state.fishing_phase, FishingPhase::Caught(_)) {
                    state.fishing_phase = FishingPhase::Idle;
                    cx.notify();
                }
            });
        })
        .detach();
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn prune_fish_undo(&mut self) {
        let now = now_ms();
        let before = self.fish_sale_undo.len();
        self.fish_sale_undo
            .retain(|undo| fish_undo_available(undo.at, now));
        if self.fish_sale_undo.len() != before {
            self.persist_fish_undo();
        }
    }

    pub(crate) fn persist_fish_undo(&self) {
        let Some(root) = save_root() else {
            return;
        };
        let path = root.join("piggy.fish-undo.json");
        if self.fish_sale_undo.is_empty() {
            let _ = std::fs::remove_file(&path);
        } else {
            let _ = write_fish_undo_stack(&path, &self.fish_sale_undo);
        }
    }

    pub(crate) fn ensure_undo_timer(&mut self, cx: &mut Context<Self>) {
        if self.undo_tick_running || self.fish_sale_undo.is_empty() {
            return;
        }
        self.undo_tick_running = true;
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_secs(1)).await;
                let keep_going = this
                    .update(cx, |state, cx| {
                        state.prune_fish_undo();
                        if state.fish_sale_undo.is_empty() {
                            state.undo_tick_running = false;
                            false
                        } else {
                            cx.notify();
                            true
                        }
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn undo_fish_sale(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.prune_fish_undo();
        let Some(undo) = self.fish_sale_undo.pop() else {
            self.notice = Some("没有可撤销的卖鱼记录。".to_string());
            cx.notify();
            return;
        };
        let mut candidate = undo.snapshot.clone();
        stamp_last_seen(&mut candidate);
        match self.write_candidate(&candidate) {
            Ok(_) => {
                self.view = PanelView::from_native(&candidate);
                self.save = Some(candidate);
                self.retry_save = None;
                self.fish_selected.clear();
                self.notice = Some(format!(
                    "已撤销卖鱼：退回 {} 条鱼 / -{}🪙",
                    undo.count, undo.coins
                ));
                self.persist_fish_undo();
                self.ensure_undo_timer(cx);
            }
            Err(error) => {
                self.fish_sale_undo.push(undo);
                self.persist_fish_undo();
                self.notice = Some(format!("撤销失败，可重试：{error}"));
            }
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn sell_selected_fish(
        &mut self,
        indices: Vec<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let snapshot = self.save.clone();
        let mut undo_stack: Vec<FishSaleUndo> = std::mem::take(&mut self.fish_sale_undo);
        let Some(mut candidate) = self.save.clone() else {
            self.fish_sale_undo = undo_stack;
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let batch = match sell_fish_selected(&mut candidate, &indices, now_ms()) {
            Ok(batch) => batch,
            Err(reason) => {
                self.fish_sell_confirm = None;
                self.fish_selected.clear();
                self.notice = Some(reason);
                window.resize(size(px(self.panel_width()), px(self.height_for())));
                cx.notify();
                return;
            }
        };
        let coins = candidate
            .owner
            .get("coins")
            .and_then(Value::as_i64)
            .unwrap_or(self.view.coins);
        let fish_list = candidate
            .pig
            .get("fishing")
            .and_then(|fishing| fishing.get("bag"))
            .cloned()
            .unwrap_or_else(|| self.view.fish_list.clone());
        let change = PendingChange::FishAction {
            coins,
            satiety: self.view.satiety,
            happiness: self.view.happiness,
            fish_list,
        };
        let message = format!("卖掉 {} 条鱼：+{}🪙", batch.count, batch.coins);
        self.fish_sell_confirm = None;
        self.fish_selected.clear();
        let result = self.save_change(candidate, change);
        if result.is_ok()
            && let Some(snapshot) = snapshot
        {
            undo_stack.push(FishSaleUndo {
                snapshot,
                at: now_ms(),
                count: batch.count,
                coins: batch.coins,
            });
            if undo_stack.len() > 5 {
                undo_stack.remove(0);
            }
            self.fish_sale_undo = undo_stack;
            self.persist_fish_undo();
            self.ensure_undo_timer(cx);
        } else if result.is_err() {
            self.fish_sale_undo = undo_stack;
            self.persist_fish_undo();
        }
        self.notice = Some(match result {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("批量卖鱼保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn sell_caught_fish(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let snapshot = self.save.clone();
        let mut undo_stack: Vec<FishSaleUndo> = std::mem::take(&mut self.fish_sale_undo);
        let Some(mut candidate) = self.save.clone() else {
            self.fish_sale_undo = undo_stack;
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let sale = match sell_fish(&mut candidate, index, now_ms()) {
            Ok(sale) => sale,
            Err(reason) => {
                self.notice = Some(reason);
                cx.notify();
                return;
            }
        };
        let coins = candidate
            .owner
            .get("coins")
            .and_then(Value::as_i64)
            .unwrap_or(self.view.coins);
        let fish_list = candidate
            .pig
            .get("fishing")
            .and_then(|fishing| fishing.get("bag"))
            .cloned()
            .unwrap_or_else(|| self.view.fish_list.clone());
        let change = PendingChange::FishAction {
            coins,
            satiety: self.view.satiety,
            happiness: self.view.happiness,
            fish_list,
        };
        self.fish_selected.clear();
        let price = sale.price;
        let message = format!("卖掉「{}」：+{}🪙", sale.label, price);
        let result = self.save_change(candidate, change);
        if result.is_ok()
            && let Some(snapshot) = snapshot
        {
            undo_stack.push(FishSaleUndo {
                snapshot,
                at: now_ms(),
                count: 1,
                coins: price,
            });
            if undo_stack.len() > 5 {
                undo_stack.remove(0);
            }
            self.fish_sale_undo = undo_stack;
            self.persist_fish_undo();
            self.ensure_undo_timer(cx);
        } else if result.is_err() {
            self.fish_sale_undo = undo_stack;
            self.persist_fish_undo();
        }
        self.notice = Some(match result {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("卖鱼保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn feed_caught_fish(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let feed = match feed_fish(&mut candidate, index, now_ms()) {
            Ok(feed) => feed,
            Err(reason) => {
                self.notice = Some(reason);
                cx.notify();
                return;
            }
        };
        let satiety = candidate
            .pig
            .get("satiety")
            .and_then(Value::as_u64)
            .map(|value| value.min(100) as u8)
            .unwrap_or(self.view.satiety);
        let happiness = candidate
            .pig
            .get("happiness")
            .and_then(Value::as_u64)
            .map(|value| value.min(100) as u8)
            .unwrap_or(self.view.happiness);
        let fish_list = candidate
            .pig
            .get("fishing")
            .and_then(|fishing| fishing.get("bag"))
            .cloned()
            .unwrap_or_else(|| self.view.fish_list.clone());
        let change = PendingChange::FishAction {
            coins: self.view.coins,
            satiety,
            happiness,
            fish_list,
        };
        let message = format!(
            "喂了「{}」：饱食 +{} · 心情 +{}",
            feed.label, feed.satiety, feed.happiness
        );
        self.notice = Some(match self.save_change(candidate, change) {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("喂鱼保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }
}
