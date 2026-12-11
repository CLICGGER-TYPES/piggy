use crate::*;

impl PiggyPanel {
    pub(crate) fn write_candidate(&self, candidate: &NativeSave) -> Result<bool, String> {
        match &self.store {
            Some(store) => store
                .write_native_with_backup(candidate, now_ms())
                .map(|backup| backup.is_some())
                .map_err(|error| error.to_string()),
            None => Err("没有可写入的存档".to_string()),
        }
    }

    pub(crate) fn apply_change(&mut self, change: PendingChange) {
        match change {
            PendingChange::Card { field, text } => match field {
                CardField::Name => self.view.name = text,
                CardField::Catchphrase => self.view.catchphrase = text,
                CardField::Motto => self.view.motto = text,
            },
            PendingChange::TimeScale(scale) => self.view.time_scale = scale,
            PendingChange::OfflineFeed(on) => self.view.offline_feed = on,
            PendingChange::Sound(on) => self.view.sound_on = on,
            PendingChange::PanelScale(scale) => self.view.panel_scale = scale,
            PendingChange::BubbleScale(scale) => self.view.bubble_scale = scale,
            PendingChange::SceneScale(scale) => self.view.scene_scale = scale,
            PendingChange::FishBagCap(cap) => self.view.fish_bag_cap = cap,
            PendingChange::View(view) => self.view = view,
            PendingChange::Extension { key, on, view } => {
                self.view = view;
                self.sync_disabled_extension(key, on);
            }
            PendingChange::DevLifecycle {
                view,
                reset_resident,
                offline,
            } => {
                self.view = view;
                if reset_resident {
                    self.reset_dev_resident_views();
                }
                if let Some(offline) = offline {
                    self.offline_report = Some(offline);
                    self.reload_pomodoro_clock();
                }
            }
            PendingChange::WindowPosition { x, y } => {
                self.view.window_x = x;
                self.view.window_y = y;
            }
            PendingChange::Quiet(on) => self.view.quiet = on,
            PendingChange::NotifyEnabled(on) => self.view.notify_enabled = on,
            PendingChange::NotifyQuiet(value) => self.view.notify_quiet = value,
            PendingChange::NotifyInterval(seconds) => self.view.notify_interval_secs = seconds,
            PendingChange::Avatar { kind, value } => {
                self.view.avatar_kind = kind;
                self.view.avatar_value = value;
            }
            PendingChange::Bag {
                satiety,
                happiness,
                cleanliness,
                inventory,
            } => {
                self.view.satiety = satiety;
                self.view.happiness = happiness;
                self.view.cleanliness = cleanliness;
                self.view.inventory = inventory;
            }
            PendingChange::Pet(happiness) => self.view.happiness = happiness,
            PendingChange::Purchase { coins, inventory } => {
                self.view.coins = coins;
                self.view.inventory = inventory;
            }
            PendingChange::Extensions { values, removed } => {
                self.view.extensions = values;
                self.view.extensions_removed = removed;
            }
            PendingChange::Pomodoro { coins, happiness } => {
                self.view.coins = coins;
                self.view.happiness = happiness;
            }
            PendingChange::PomodoroClock => {}
            PendingChange::Skin(key) => self.view.current_skin = key,
            PendingChange::StudyStart { coins, activity } => {
                self.view.coins = coins;
                self.view.study_activity = StudyActivity::from_value(&activity);
            }
            PendingChange::WorkStart { activity } => {
                self.view.work_activity = WorkActivity::from_value(&activity);
            }
            PendingChange::InterestStart { coins, activity } => {
                self.view.coins = coins;
                self.view.interest_activity = InterestActivity::from_value(&activity);
            }
            PendingChange::AutoFish { on, at, every } => {
                self.view.auto_fish = on;
                self.view.auto_fish_at = at;
                self.view.auto_fish_every = every;
            }
            PendingChange::AutoFishCatch { dex, at, fish_list } => {
                self.view.dex = dex;
                self.view.auto_fish_at = at;
                self.view.fish_list = fish_list;
                self.view.fish_bag = self
                    .view
                    .fish_list
                    .as_array()
                    .map(|bag| bag.len() as i64)
                    .unwrap_or(0);
            }
            PendingChange::FishCatch { dex, fish_list } => {
                self.view.dex = dex;
                self.view.fish_list = fish_list;
                self.view.fish_bag = self
                    .view
                    .fish_list
                    .as_array()
                    .map(|bag| bag.len() as i64)
                    .unwrap_or(0);
            }
            PendingChange::BaitUsed { inventory } => {
                self.view.inventory = inventory;
            }
            PendingChange::Rod {
                level,
                coins,
                owned,
            } => {
                self.view.fishing_rod = level;
                self.view.owned_rods = owned;
                self.view.coins = coins;
            }
            PendingChange::BaitSelect(key) => {
                self.view.fishing_bait = key;
            }
            PendingChange::Spot { key, coins, owned } => {
                self.view.fishing_spot = key;
                self.view.owned_spots = owned;
                self.view.coins = coins;
            }
            PendingChange::BaitBuy { coins, inventory } => {
                self.view.coins = coins;
                self.view.inventory = inventory;
            }
            PendingChange::FishAction {
                coins,
                satiety,
                happiness,
                fish_list,
            } => {
                self.view.coins = coins;
                self.view.satiety = satiety;
                self.view.happiness = happiness;
                self.view.fish_list = fish_list;
                self.view.fish_bag = self
                    .view
                    .fish_list
                    .as_array()
                    .map(|bag| bag.len() as i64)
                    .unwrap_or(0);
            }
            PendingChange::Travel {
                coins,
                happiness,
                satiety,
                souvenirs,
                dex,
                activity,
            } => {
                self.view.coins = coins;
                self.view.happiness = happiness;
                self.view.satiety = satiety;
                self.view.souvenir_list = souvenirs;
                self.view.souvenirs = self
                    .view
                    .souvenir_list
                    .as_array()
                    .map(|entries| entries.len() as i64)
                    .unwrap_or(0);
                self.view.dex = dex;
                self.view.activity = activity.as_ref().and_then(TripActivity::from_value);
                self.view.study_activity = activity.as_ref().and_then(StudyActivity::from_value);
                self.view.work_activity = activity.as_ref().and_then(WorkActivity::from_value);
                self.view.interest_activity =
                    activity.as_ref().and_then(InterestActivity::from_value);
            }
            PendingChange::SellSouvenir { coins, souvenirs } => {
                self.view.coins = coins;
                self.view.souvenir_list = souvenirs;
                self.view.souvenirs = self
                    .view
                    .souvenir_list
                    .as_array()
                    .map(|entries| entries.len() as i64)
                    .unwrap_or(0);
            }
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
            } => {
                self.view.coins = coins;
                self.view.happiness = happiness;
                self.view.satiety = satiety;
                self.view.cleanliness = cleanliness;
                self.view.lessons = lessons;
                self.view.pig_interests = pig_interests;
                self.view.auto_fish = auto_fish;
                self.view.auto_fish_at = auto_fish_at;
                self.view.auto_fish_every = auto_fish_every;
                self.view.fish_list = fish_list;
                self.view.fish_bag = self
                    .view
                    .fish_list
                    .as_array()
                    .map(|bag| bag.len() as i64)
                    .unwrap_or(0);
                self.view.intel = intel;
                self.view.charm = charm;
                self.view.strong = strong;
                self.view.souvenir_list = souvenirs;
                self.view.souvenirs = self
                    .view
                    .souvenir_list
                    .as_array()
                    .map(|entries| entries.len() as i64)
                    .unwrap_or(0);
                self.view.dex = dex;
                self.view.activity = activity.as_ref().and_then(TripActivity::from_value);
                self.view.study_activity = activity.as_ref().and_then(StudyActivity::from_value);
                self.view.work_activity = activity.as_ref().and_then(WorkActivity::from_value);
                self.view.interest_activity =
                    activity.as_ref().and_then(InterestActivity::from_value);
            }
        }
    }

    pub(crate) fn save_change(
        &mut self,
        mut candidate: NativeSave,
        change: PendingChange,
    ) -> Result<bool, String> {
        self.fish_sale_undo.clear();
        self.persist_fish_undo();
        stamp_last_seen(&mut candidate);
        record_coin_stats(&mut candidate, &self.save, self.view.coins, now_ms());
        record_status_sample(&mut candidate, now_ms());
        let achievements = piggy_core::achievements::settle(&mut candidate, now_ms());
        let event = if matches!(change, PendingChange::Bag { .. }) {
            let stat = |pig: &Value, key: &str| pig["stats"][key].as_i64().unwrap_or(0);
            [("feeds", "fed"), ("baths", "bathed"), ("plays", "played")]
                .into_iter()
                .find_map(|(counter, action)| {
                    let previous = self
                        .save
                        .as_ref()
                        .map_or(0, |save| stat(&save.pig, counter));
                    (stat(&candidate.pig, counter) > previous).then_some(action)
                })
        } else {
            pages::window_scene::scene_event_kind(&change, &self.view)
        };
        let previous_level = level_progress(self.view.xp).level;
        let next_level = level_progress(candidate.pig["xp"].as_i64().unwrap_or(self.view.xp)).level;
        let previous_coins = self
            .save
            .as_ref()
            .and_then(|save| save.owner["coins"].as_i64());
        let coins_changed = previous_coins
            .zip(candidate.owner["coins"].as_i64())
            .is_some_and(|(previous, next)| previous != next);
        match self.write_candidate(&candidate) {
            Ok(backed_up) => {
                let was_hatched = self.view.hatched;
                self.save = Some(candidate);
                self.apply_change(change);
                self.update_early_life_route(was_hatched);
                let saved = self.save.as_ref().expect("save was just written");
                self.view.achievements = piggy_core::achievements::view(saved);
                self.view.needed_cure = piggy_core::life::current_illness(saved)
                    .map(|illness| illness.cure_key.to_string());
                let (class, locked) =
                    PanelView::body_weight(saved, self.view.xp, self.view.weight_g);
                self.view.body_class = class.to_string();
                self.view.body_locked = locked;
                self.view.worn = saved
                    .pig
                    .get("worn")
                    .and_then(Value::as_array)
                    .map(|entries| {
                        entries
                            .iter()
                            .filter_map(Value::as_str)
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default();
                if !achievements.is_empty() {
                    self.view.memories = piggy_core::life::memories(
                        self.save.as_ref().expect("save was just written"),
                    );
                }
                if let (Some(kind), Some(store), Some(signer)) =
                    (event, &self.store, &self.event_signer)
                {
                    let seq = now_ms();
                    let nonce = piggy_core::event_auth::new_nonce();
                    let signature = signer.sign(seq, kind, seq, &nonce);
                    let _ = store.publish_scene_event(kind, seq, seq, &nonce, &signature);
                }
                if let Some(kind) = event {
                    self.react_to_care(kind);
                }
                if self.view.hatched
                    && ((was_hatched && next_level > previous_level) || !achievements.is_empty())
                {
                    self.play_sound(sound::Effect::LevelUp);
                    self.pet_celebration();
                } else if coins_changed {
                    self.play_sound(sound::Effect::Coin);
                }
                self.retry_save = None;
                Ok(backed_up)
            }
            Err(error) => {
                self.retry_save = Some(PendingSave { candidate, change });
                Err(error)
            }
        }
    }

    pub(crate) fn retry_pending_save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pending) = self.retry_save.take() else {
            return;
        };
        match self.write_candidate(&pending.candidate) {
            Ok(_) => {
                let was_hatched = self.view.hatched;
                let dev_lifecycle = matches!(&pending.change, PendingChange::DevLifecycle { .. });
                self.save = Some(pending.candidate);
                self.apply_change(pending.change);
                self.update_early_life_route(was_hatched);
                if dev_lifecycle {
                    if self.dev.enabled {
                        self.route = Route::App(AppKey::Dev);
                    }
                    self.ensure_pomodoro_state(cx);
                }
                self.notice = Some("重试成功，已保存".to_string());
                if self.view.activity.is_some() {
                    self.start_travel_timer(cx);
                }
                if self.view.study_activity.is_some() {
                    self.start_study_timer(cx);
                }
                if self.view.work_activity.is_some() {
                    self.start_work_timer(cx);
                }
                if self.view.interest_activity.is_some() {
                    self.start_interest_timer(cx);
                }
                if self.view.auto_fish {
                    self.start_auto_fish_timer(cx);
                }
            }
            Err(error) => {
                self.retry_save = Some(pending);
                self.notice = Some(format!("重试仍失败：{error}"));
            }
        }
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn notice_block(&mut self, message: String, cx: &mut Context<Self>) -> AnyElement {
        let mut banner = notice(NoticeKind::Info, None::<String>, message)
            .mx(px(theme::CONTENT_PAD_X))
            .mt(px(8.))
            .mb(px(0.))
            .bg(rgb(theme::BG_INPUT))
            .shadow(vec![theme::soft_shadow()]);
        if self.retry_save.is_some() {
            banner = banner.child(div().flex().justify_end().mt(px(4.)).child(
                mini_button("retry-save", "重试保存", true).on_click(
                    cx.listener(|this, _, window, cx| this.retry_pending_save(window, cx)),
                ),
            ));
        }
        if self.toast.is_some() {
            piggy_ui::components::toast(
                self.toast_generation,
                banner,
                f32::from(self.view.anim_intensity) / 100.,
            )
        } else {
            banner.into_any_element()
        }
    }

    pub(crate) fn buy_item(&mut self, key: &str, quantity: u32) -> String {
        let Some(item) = item_by_key(key) else {
            return "这个商品不在目录里。".to_string();
        };
        if item.price <= 0 {
            return format!("{} {}是自带物品，不卖。", item.emoji, item.label);
        }
        let mut quantity = i64::from(quantity.max(1));
        if item.kind == ItemKind::Dress {
            quantity = 1;
            let level = piggy_core::growth::level_for(self.view.xp);
            let need = piggy_core::items::dress_level(key);
            if i64::from(level) < need {
                return format!("{} 需要 Lv.{need}，现在 Lv.{level}。", item.label);
            }
            if self
                .view
                .inventory
                .iter()
                .any(|(inventory_key, count)| inventory_key == key && *count > 0)
            {
                return format!("{} 已经拥有了。", item.label);
            }
        }
        let total = item.price * quantity;
        if self.view.coins < total {
            return format!("金币不够：{} ×{quantity} 需要 {total} 金币。", item.label);
        }

        let coins = self.view.coins - total;
        let mut inventory = self.view.inventory.clone();
        if let Some((_, count)) = inventory
            .iter_mut()
            .find(|(inventory_key, _)| inventory_key == key)
        {
            *count += quantity;
        } else {
            inventory.push((key.to_string(), quantity));
        }

        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut()
            && let Some(owner) = save.owner.as_object_mut()
        {
            owner.insert("coins".to_string(), Value::from(coins));
            let inventory_json: serde_json::Map<String, Value> = inventory
                .iter()
                .map(|(key, count)| (key.clone(), Value::from(*count)))
                .collect();
            owner.insert("inventory".to_string(), Value::Object(inventory_json));
        }
        if let Some(save) = candidate.as_mut() {
            piggy_core::life::record_dex(save, "items", key, now_ms());
        }
        let has_save = candidate.is_some();
        let change = PendingChange::Purchase { coins, inventory };
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        match result {
            Ok(_) => {
                if has_save {
                    format!(
                        "买了 {} {} ×{quantity}（-{total} 金币，已保存）",
                        item.emoji, item.label
                    )
                } else {
                    format!(
                        "买了 {} {} ×{quantity}（-{total} 金币，未找到可写入的存档）",
                        item.emoji, item.label
                    )
                }
            }
            Err(error) => format!("购买未保存，可点重试：{error}"),
        }
    }

    pub(crate) fn pet_from_scene(&mut self) -> String {
        let happiness = (self.view.happiness + 10).min(100);
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut()
            && let Some(pig) = save.pig.as_object_mut()
        {
            pig.insert("happiness".to_string(), Value::from(happiness));
            piggy_core::life::bump_stat(save, "pets", 1);
        }
        let change = PendingChange::Pet(happiness);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        match result {
            Ok(_) => "摸摸头，心情 +10".to_string(),
            Err(error) => format!("摸摸保存失败，可点重试：{error}"),
        }
    }

    pub(crate) fn apply_dress_toggle(
        &mut self,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(item) = item_by_key(key) else {
            return;
        };
        if item.kind != ItemKind::Dress {
            return;
        }
        let worn = self.view.worn.iter().any(|entry| entry == key);
        let mut worn_list = self.view.worn.clone();
        if worn {
            worn_list.retain(|entry| entry != key);
        } else {
            worn_list.push(key.to_string());
        }
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut()
            && let Some(pig) = save.pig.as_object_mut()
        {
            pig.insert("worn".to_string(), Value::from(worn_list.clone()));
        }
        let view = candidate
            .as_ref()
            .map(PanelView::from_native)
            .unwrap_or_else(|| self.view.clone());
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, PendingChange::View(view)),
            None => {
                self.view.worn = worn_list.clone();
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) => {
                if worn {
                    format!("{} 收进衣柜了。", item.label)
                } else {
                    format!("穿上了 {}。", item.label)
                }
            }
            Err(error) => format!("家当保存失败，可点重试：{error}"),
        });
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn apply_pet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.view.dead || !self.view.hatched {
            self.notice = Some("猪猪现在不能互动".into());
            cx.notify();
            return;
        }
        let happiness = (self.view.happiness + 10).min(100);
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut()
            && let Some(pig) = save.pig.as_object_mut()
        {
            pig.insert("happiness".to_string(), Value::from(happiness));
        }
        let change = PendingChange::Pet(happiness);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        let message = match result {
            Ok(true) => "❤️ 摸摸：心情 +10（已保存）".to_string(),
            Ok(false) => "❤️ 摸摸：心情 +10（未找到可写入的存档）".to_string(),
            Err(error) => format!("保存失败，可点重试：{error}"),
        };
        self.notice = Some(message);
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn apply_time_scale(
        &mut self,
        scale: u8,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_time_scale_field(save, scale);
        }
        let change = PendingChange::TimeScale(scale);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        match result {
            Ok(backed_up) => {
                self.notice = Some(if backed_up {
                    "时间倍率已保存（旧档已备份）".to_string()
                } else {
                    "时间倍率已改（没有找到可写入的存档）".to_string()
                });
            }
            Err(error) => self.notice = Some(format!("保存失败：{error}")),
        }
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn apply_offline_feed(
        &mut self,
        on: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_offline_feed_field(save, on);
        }
        let change = PendingChange::OfflineFeed(on);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        match result {
            Ok(backed_up) => {
                self.notice = Some(if backed_up {
                    "离线喂食设置已保存（旧档已备份）".to_string()
                } else {
                    "离线喂食已改（没有找到可写入的存档）".to_string()
                });
            }
            Err(error) => self.notice = Some(format!("保存失败：{error}")),
        }
        self.resize_panel(window, cx);
        cx.notify();
    }
}
