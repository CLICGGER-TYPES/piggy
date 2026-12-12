use crate::*;

impl PiggyPanel {
    #[cfg(test)]
    pub(crate) fn new() -> Self {
        Self::from_lock(None, piggy_core::panel_lock::PanelLock::unavailable())
    }

    pub(crate) fn from_lock(
        lock_root: Option<PathBuf>,
        panel_lock: piggy_core::panel_lock::PanelLock,
    ) -> Self {
        let panel_lock_owned = cfg!(test) || panel_lock.owned();
        if let Some(root) = lock_root.as_deref() {
            mark_update_healthy(root);
        }
        let event_signer = if !LEGACY_PANEL || !panel_lock_owned {
            None
        } else {
            lock_root.as_deref().and_then(|root| {
                piggy_core::event_auth::ProcessSigner::start(
                    root,
                    piggy_core::event_auth::Role::Panel,
                )
                .ok()
            })
        };
        let read_store = lock_root.clone().map(SaveStore::new);
        let store = if panel_lock_owned {
            read_store.clone()
        } else {
            None
        };
        let (mut save, import_notice) = load_startup_save(
            read_store.as_ref(),
            panel_lock_owned && !cfg!(test),
            now_ms(),
        );
        if let Some(candidate) = save.as_mut() {
            piggy_core::life::migrate(candidate);
        }
        let view = save
            .as_ref()
            .map(PanelView::from_native)
            .unwrap_or_else(PanelView::demo);
        let update_failures = lock_root
            .as_deref()
            .and_then(update_helpers::read_update_failures)
            .unwrap_or(0);
        let update_rollback = lock_root
            .as_deref()
            .and_then(piggy_core::update::take_rollback);
        let retry_state = lock_root
            .as_deref()
            .and_then(update_helpers::read_update_retry_state);
        let notice = update_rollback
            .as_ref()
            .map(|rollback| {
                format!(
                    "更新 v{} 启动失败，已回滚到 v{}（{}）",
                    rollback.version,
                    piggy_core::VERSION,
                    rollback.reason
                )
            })
            .or(import_notice)
            .or_else(|| {
                view.notify_warning
                    .clone()
                    .map(|error| format!("通知设置无效：{error}（已恢复默认）"))
            })
            .or_else(|| {
                panel_lock
                    .owner_pid()
                    .filter(|_| !panel_lock_owned)
                    .map(|pid| format!("已有面板实例运行（PID {pid}），本窗口只读。"))
            });
        let fish_sale_undo = match save_root() {
            Some(root) => {
                let path = root.join("piggy.fish-undo.json");
                let stack = read_fish_undo_stack(&path, now_ms());
                if stack.is_empty() {
                    let _ = std::fs::remove_file(&path);
                } else {
                    let _ = write_fish_undo_stack(&path, &stack);
                }
                stack
            }
            None => Vec::new(),
        };
        let route = if view.needs_name() {
            Route::Onboarding
        } else {
            Route::Home
        };
        let route = if view.hatched
            && view.onboarding_done
            && std::env::var("PIGGY_START_ROUTE").as_deref() == Ok("online")
        {
            Route::App(AppKey::Online)
        } else {
            route
        };
        let online = OnlineUiState::new(&view.name, "127.0.0.1:47824");
        let pomodoro = pomodoro_from_save(save.as_ref(), now_ms());
        let platform = crate::platform::Platform::detect();
        let autostart_enabled = platform.autostart.enabled();
        let (quiet_start_min, quiet_end_min) = notify::quiet_bounds(&view.notify_quiet);
        Self {
            route,
            dev: crate::dev::DevMode::default(),
            home_page: 0,
            pager: Pager::default(),
            device: pages::skins::DevicePreferences::load(),
            ext_remove: None,
            extensions_from_settings: false,
            home_hovered: None,
            view,
            notice,
            toast: None,
            toast_generation: 0,
            panel_location: None,
            panel_transition: (0, piggy_ui::components::EntryMotion::Open),
            bag_shelf: BagShelf::Overview,
            bag_diary_index: None,
            diary_care: Default::default(),
            bag_back: Route::Home,
            card_edit: None,
            owner_edit: None,
            personality_picker: false,
            avatar_edit: false,
            birthday_edit: None,
            last_online_poll: 0,
            save,
            store,
            retry_save: None,
            shop_shelf: None,
            shop_ext: None,
            shop_pick: None,
            dex_section: None,
            dex_detail: None,
            dex_browser: Default::default(),
            work_trait: None,
            work_pick: None,
            study_stage: None,
            switch_ask: None,
            pomodoro,
            pomodoro_custom: None,
            pomodoro_ticker_generation: None,
            frame_bench: FrameBench::from_env(),
            startup_logged: false,
            platform,
            autostart_enabled,
            quiet_start_min,
            quiet_end_min,
            quiet_start_input: None,
            quiet_end_input: None,
            proxy_input: None,
            notifier: notify::Notifier::load(
                lock_root.as_deref().unwrap_or_else(|| Path::new(".")),
            ),
            status_notify_prev: None,
            travel_generation: 0,
            study_generation: 0,
            work_generation: 0,
            interest_generation: 0,
            auto_fish_generation: 0,
            fishing_phase: FishingPhase::Idle,
            fishing_gear: None,
            fishing_fight_generation: 0,
            selected_fish: None,
            fishing_basket_back: None,
            update_status: None,
            update_manifest: None,
            update_installed: None,
            update_error: None,
            update_failures,
            update_progress: None,
            update_fallback: None,
            update_cancel: None,
            update_rollback,
            retry_state,
            retry_running: false,
            retry_watch_started: false,
            scene_ping_seq: 0,
            desktop_feedback: None,
            desktop_celebration: None,
            runtime_3d: crate::runtime_3d::Runtime3d::default(),
            desktop_action_at: 0,
            voice_sink: None,
            panel_lock,
            event_signer,
            _window_bounds_subscription: None,
            focus_lost_subscription: None,
            focus_lost_hooked: false,
            window_watch_since: None,
            window_save_pending: None,
            window_save_generation: 0,
            stats_range: StatsRange::Day,
            offline_report: None,
            bag_confirm: None,
            bag_confirm_qty: 1,
            bag_souvenir: None,
            bag_hold_direction: 0,
            bag_hold_generation: 0,
            fish_sell_confirm: None,
            fish_selected: Vec::new(),
            fish_sale_undo,
            undo_tick_running: false,
            box_pokes: 0,
            onboarding_input: None,
            fishing_seed: std::env::var("PIGGY_FISH_SEED")
                .ok()
                .and_then(|value| value.parse::<u64>().ok())
                .unwrap_or_else(|| now_ms() as u64),
            recall_confirm: false,
            startup_settled: false,
            online,
        }
    }

    pub(crate) fn shop_height(&self) -> f32 {
        let (count, extra) = if let Some(ext) = self.shop_ext.as_deref() {
            (
                self.view
                    .ext_shelves
                    .iter()
                    .find(|s| s.extension == ext)
                    .map_or(0, |s| s.items.len()),
                44.,
            )
        } else if let Some(shelf) = self.shop_shelf {
            (
                shelf.items().count(),
                18. + if self.shop_pick.is_some() { 76. } else { 0. },
            )
        } else {
            (
                ShopShelf::ALL.len() + self.view.ext_shelves.len(),
                if self.view.ext_shelves.is_empty() {
                    0.
                } else {
                    40.
                },
            )
        };
        NINE_GRID_HEIGHT + extra + pager_height(count)
    }

    pub(crate) fn notice_height(&self) -> f32 {
        if self.retry_save.is_some() {
            70.
        } else {
            NOTICE_HEIGHT
        }
    }

    pub(crate) fn panel_width(&self) -> f32 {
        theme::PANEL_WIDTH * (f32::from(self.view.panel_scale) / 100.)
    }

    pub(crate) fn height_for(&self) -> f32 {
        match self.route {
            Route::Onboarding => {
                NAMING_HEIGHT + self.notice.as_ref().map_or(0., |_| self.notice_height())
            }
            Route::Home => {
                (if self.view.hatched {
                    HOME_HEIGHT
                } else {
                    BOX_HEIGHT + if self.dev.enabled { 28. } else { 0. }
                }) + if self.notice.is_some() {
                    self.notice_height()
                } else {
                    0.
                }
            }
            Route::App(AppKey::Status) => {
                STATUS_HEIGHT
                    + if !self.view.hatched { 62. } else { 0. }
                    + if self.view.dead { 92. } else { 0. }
                    + if self.view.illness.is_some() {
                        124.
                    } else {
                        0.
                    }
                    + if self.activity_banner().is_some() {
                        82.
                    } else {
                        0.
                    }
                    + if self.view.daily.unclaimed > 0
                        || (self.view.birthday_today && !self.view.cake_taken)
                    {
                        28.
                    } else {
                        0.
                    }
                    + if self.view.memories.is_empty() {
                        0.
                    } else {
                        14. + 15. * self.view.memories.len().min(3) as f32
                    }
                    + self.status_hints().len() as f32 * 18.
                    + if self.offline_status_text().is_some() {
                        20.
                    } else {
                        0.
                    }
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Card) => {
                CARD_HEIGHT
                    + if self.card_edit.is_some() || self.birthday_edit.is_some() {
                        15.
                    } else {
                        0.
                    }
                    + if self.personality_picker { 76. } else { 0. }
                    + if self.owner_edit.is_some() { 15. } else { 0. }
                    + if self.avatar_edit { 116. } else { 0. }
                    + self.crown_extra_height()
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Extensions) => {
                EXTENSIONS_HEIGHT
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Fishing) => {
                if self.fishing_basket_back.is_none() {
                    return FISHING_HEIGHT
                        + self.notice.as_ref().map_or(0., |_| self.notice_height());
                }
                (145. + self.view.fish_bag.min(FISH_ROWS_SHOWN as i64) as f32 * 44.)
                    .clamp(NINE_GRID_HEIGHT, theme::PANEL_HEIGHT)
                    + if !self.fish_selected.is_empty() {
                        26.
                    } else {
                        0.
                    }
                    + if self
                        .fish_sale_undo
                        .iter()
                        .any(|undo| fish_undo_available(undo.at, now_ms()))
                    {
                        28.
                    } else {
                        0.
                    }
                    + if self.selected_fish.is_some() {
                        64.
                    } else {
                        0.
                    }
                    + if self.fish_sell_confirm.is_some() {
                        FISH_CONFIRM_HEIGHT
                    } else {
                        0.
                    }
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Skins) => {
                theme::PANEL_HEIGHT
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Travel) => {
                TRAVEL_HEIGHT
                    + if self.switch_ask.is_some() { 92. } else { 0. }
                    + if self.view.activity.is_some() {
                        30.
                    } else {
                        0.
                    }
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Pomodoro) => {
                POMODORO_HEIGHT + self.notice.as_ref().map_or(0., |_| self.notice_height())
            }
            Route::App(AppKey::Work) => {
                self.work_trait.map_or(NINE_GRID_HEIGHT, |key| {
                    let jobs = JOBS.iter().filter(|job| job.trait_key == key).count();
                    let detail = self
                        .work_pick
                        .and_then(piggy_core::jobs::job_by_key)
                        .map_or(0., |job| {
                            let requirements = 1
                                + job.lessons.len()
                                + usize::from(job.every.is_some())
                                + usize::from(job.any_of.is_some())
                                + usize::from(job.certificate.is_some());
                            104. + requirements as f32 * 18.
                        });
                    NINE_GRID_HEIGHT + pager_height(jobs) + detail
                }) + if self.view.work_activity.is_some() {
                    30.
                } else {
                    0.
                } + if self.switch_ask.is_some() { 92. } else { 0. }
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::Interests => {
                NINE_GRID_HEIGHT
                    + pager_height(INTERESTS.len())
                    + if self.switch_ask.is_some() { 92. } else { 0. }
                    + if self.view.interest_activity.is_some() {
                        30.
                    } else {
                        0.
                    }
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Study) => {
                NINE_GRID_HEIGHT
                    + if self.view.study_activity.is_some() || self.view.interest_activity.is_some()
                    {
                        30.
                    } else {
                        0.
                    }
                    + if self.switch_ask.is_some() { 92. } else { 0. }
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Dex) => {
                let base = match (&self.dex_detail, self.dex_section) {
                    (Some(_), Some(DexSection::Achievements)) => 392.,
                    (Some(_), Some(DexSection::Skins)) => 368.,
                    (Some(_), _) => 340.,
                    (_, Some(DexSection::Achievements)) => theme::PANEL_HEIGHT,
                    (_, Some(DexSection::Items)) => NINE_GRID_HEIGHT + 125.,
                    (_, Some(section)) => {
                        NINE_GRID_HEIGHT
                            + 18.
                            + pager_height(self.collection_entries(section).len())
                    }
                    (_, None) => NINE_GRID_HEIGHT + 40.,
                };
                base + if self.notice.is_some() {
                    self.notice_height()
                } else {
                    0.
                }
            }
            Route::App(AppKey::Dev) => {
                dev::HEIGHT + self.notice.as_ref().map_or(0., |_| self.notice_height())
            }
            Route::App(AppKey::Shop) => {
                self.shop_height()
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Stats) => STATS_HEIGHT,
            Route::App(AppKey::Online) => {
                ONLINE_HEIGHT
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Settings) => {
                pages::settings::HEIGHT
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Bag) => (self.bag_height()
                + if self.bag_confirm.is_some() {
                    BAG_CONFIRM_HEIGHT
                } else {
                    0.
                }
                + if self.bag_souvenir.is_some() {
                    104.
                } else {
                    0.
                }
                + if self.notice.is_some() {
                    self.notice_height()
                } else {
                    0.
                })
            .min(theme::PANEL_HEIGHT + BAG_CONFIRM_HEIGHT),
        }
    }

    pub(crate) fn adjust_bag_confirm_qty(&mut self, delta: i64) {
        let Some(key) = self.bag_confirm.clone() else {
            return;
        };
        let Some(item) = item_by_key(&key) else {
            return;
        };
        let available = self
            .view
            .inventory
            .iter()
            .find(|(inventory_key, _)| inventory_key == &key)
            .map(|(_, count)| *count)
            .unwrap_or(0);
        let max_qty = if item.default { 1 } else { available.max(1) };
        self.bag_confirm_qty = (self.bag_confirm_qty + delta).clamp(1, max_qty);
    }

    pub(crate) fn start_bag_hold(&mut self, direction: i64, cx: &mut Context<Self>) {
        self.bag_hold_direction = direction;
        self.bag_hold_generation = self.bag_hold_generation.wrapping_add(1);
        let generation = self.bag_hold_generation;
        self.adjust_bag_confirm_qty(direction);
        cx.notify();
        cx.spawn(async move |this, cx| {
            Timer::after(Duration::from_millis(400)).await;
            loop {
                let keep_going = this
                    .update(cx, |state, cx| {
                        if state.bag_hold_direction != direction
                            || state.bag_hold_generation != generation
                        {
                            return false;
                        }
                        state.adjust_bag_confirm_qty(direction);
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
                Timer::after(Duration::from_millis(120)).await;
            }
        })
        .detach();
    }

    pub(crate) fn stop_bag_hold(&mut self, cx: &mut Context<Self>) {
        if self.bag_hold_direction != 0 {
            self.bag_hold_direction = 0;
            self.bag_hold_generation = self.bag_hold_generation.wrapping_add(1);
            cx.notify();
        }
    }

    pub(crate) fn use_bag_item(&mut self, key: &str) -> String {
        self.use_bag_items(key, 1)
    }

    pub(crate) fn use_bag_items(&mut self, key: &str, quantity: i64) -> String {
        if self.view.dead || !self.view.hatched {
            return "猪猪现在不能使用物品。".to_string();
        }
        let Some(item) = item_by_key(key) else {
            return "这个物品不在目录里。".to_string();
        };
        if item.kind == ItemKind::Toy && self.view.satiety == 0 {
            return "太饿了，先吃点东西".into();
        }
        if item.kind == ItemKind::Bait {
            return format!("{} {}要在钓鱼页用。", item.emoji, item.label);
        }
        let available = self
            .view
            .inventory
            .iter()
            .find(|(inventory_key, _)| inventory_key == key)
            .map(|(_, count)| *count)
            .unwrap_or(0);
        let count = if item.default {
            1
        } else {
            let max = available.max(0);
            if max == 0 {
                return format!("{} {}数量不足。", item.emoji, item.label);
            }
            quantity.clamp(1, max)
        };
        let satiety =
            (i64::from(self.view.satiety) + i64::from(item.satiety) * count).clamp(0, 100);
        let happiness =
            (i64::from(self.view.happiness) + i64::from(item.happiness) * count).clamp(0, 100);
        let cleanliness =
            (i64::from(self.view.cleanliness) + i64::from(item.cleanliness) * count).clamp(0, 100);

        let mut inventory = self.view.inventory.clone();
        if !item.default {
            if let Some((_, current)) = inventory
                .iter_mut()
                .find(|(inventory_key, _)| inventory_key == key)
            {
                *current -= count;
            }
            inventory.retain(|(_, current)| *current > 0);
        }

        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            if let Some(pig) = save.pig.as_object_mut() {
                pig.insert("satiety".to_string(), Value::from(satiety as u8));
                pig.insert("happiness".to_string(), Value::from(happiness as u8));
                pig.insert("cleanliness".to_string(), Value::from(cleanliness as u8));
                if item.kind == ItemKind::Body {
                    if !pig.get("bodyWeight").is_some_and(Value::is_object) {
                        pig.insert("bodyWeight".into(), serde_json::json!({}));
                    }
                    let body = pig
                        .entry("bodyWeight")
                        .or_insert_with(|| serde_json::json!({}));
                    if let Some(body) = body.as_object_mut() {
                        if let Some(class) = piggy_core::items::body_class(key) {
                            body.insert("class".to_string(), Value::from(class));
                        }
                        match key {
                            "body-lock" => {
                                body.insert(
                                    "lockedClass".into(),
                                    Value::from(self.view.body_class.clone()),
                                );
                                body.remove("locked");
                            }
                            "body-reset" => {
                                body.remove("lockedClass");
                                body.remove("locked");
                            }
                            _ => {}
                        }
                    }
                }
            }
            let stat = match item.kind {
                ItemKind::Food => Some("feeds"),
                ItemKind::Bath => Some("baths"),
                ItemKind::Toy => Some("plays"),
                _ => None,
            };
            if let Some(stat) = stat {
                piggy_core::life::bump_stat(save, stat, count);
            }
            piggy_core::life::record_dex(save, "items", key, now_ms());
            if let Some(owner) = save.owner.as_object_mut() {
                let inventory_json: serde_json::Map<String, Value> = inventory
                    .iter()
                    .map(|(key, count)| (key.clone(), Value::from(*count)))
                    .collect();
                owner.insert("inventory".to_string(), Value::Object(inventory_json));
            }
        }
        let has_save = candidate.is_some();
        let change = PendingChange::Bag {
            satiety: satiety as u8,
            happiness: happiness as u8,
            cleanliness: cleanliness as u8,
            inventory: inventory.clone(),
        };
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };

        let mut parts = Vec::new();
        if item.satiety != 0 {
            parts.push(format!("饱食 {:+}", i64::from(item.satiety) * count));
        }
        if item.happiness != 0 {
            parts.push(format!("心情 {:+}", i64::from(item.happiness) * count));
        }
        if item.cleanliness != 0 {
            parts.push(format!("清洁 {:+}", i64::from(item.cleanliness) * count));
        }
        let effect = if parts.is_empty() {
            format!("{} {} ×{}：用掉了。", item.emoji, item.label, count)
        } else {
            format!(
                "{} {} ×{}：{}",
                item.emoji,
                item.label,
                count,
                parts.join(" · ")
            )
        };

        match result {
            Ok(_) => {
                if !matches!(item.kind, ItemKind::Food | ItemKind::Bath | ItemKind::Toy) {
                    self.play_sound(sound::Effect::Click);
                }
                if has_save {
                    format!("{effect}（已保存）")
                } else {
                    format!("{effect}（未找到可写入的存档）")
                }
            }
            Err(error) => format!("保存失败：{error}"),
        }
    }
}

impl PiggyPanel {
    fn crown_extra_height(&self) -> f32 {
        let Some(save) = self.save.as_ref() else {
            return 0.;
        };
        if !self.view.form.is_empty() {
            return 0.;
        }
        let owned = piggy_core::life::FORMS
            .iter()
            .filter(|form| {
                save.owner
                    .get("inventory")
                    .and_then(|inventory| inventory.get(form.item))
                    .and_then(Value::as_i64)
                    .unwrap_or(0)
                    > 0
            })
            .count();
        if owned > 1 {
            (owned - 1) as f32 * 30.
        } else {
            0.
        }
    }
}
