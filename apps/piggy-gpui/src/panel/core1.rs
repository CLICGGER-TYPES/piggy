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
        let notice = import_notice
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
        let route = if view.hatched && view.onboarding_done {
            match std::env::var("PIGGY_START_ROUTE").as_deref() {
                Ok("online") => Route::App(AppKey::Online),
                Ok("stats") => Route::App(AppKey::Stats),
                _ => route,
            }
        } else {
            route
        };
        let online = OnlineUiState::new(&view.name, "");
        let pomodoro = pomodoro_from_save(save.as_ref(), now_ms());
        let platform = crate::platform::Platform::detect();
        let autostart_enabled = platform.autostart.enabled();
        let (quiet_start_min, quiet_end_min) = notify::quiet_bounds(&view.notify_quiet);
        Self {
            route,
            dev: crate::dev::DevMode::default(),
            home_page: 0,
            wardrobe_tab: 0,
            wardrobe_slot: piggy_core::wardrobe::WardrobeSlot::Base,
            wardrobe_pick: None,
            wardrobe_page: 0,
            pager: Pager::default(),
            device: pages::skins::DevicePreferences::load(),
            ext_selected: None,
            ext_remove: None,
            extensions_from_settings: false,
            view,
            notice,
            toast: None,
            toast_generation: 0,
            measured_height: None,
            panel_scroll: Default::default(),
            back_to_top: Default::default(),
            settings_section: None,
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
            // The shared entity starts its online clock before any panel
            // window is opened. Count the first interval from this point.
            farm_ui: Default::default(),
            mine_ui: Default::default(),
            game_tick_pending: false,
            last_online_poll: now_ms(),
            save,
            store,
            importing: false,
            retry_save: None,
            shop_shelf: None,
            shop_ext: None,
            shop_pick: None,
            wardrobe_shop_open: false,
            wardrobe_shop_return: false,
            wardrobe_shop_filter: None,
            wardrobe_shop_page: 0,
            wardrobe_shop_pick: None,
            wardrobe_shop_pager: 0,
            wardrobe_shop_results: Vec::new(),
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
            cloud_dir_input: None,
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
            update_sources: update_helpers::Sources::load(),
            update_check_id: 0,
            release_discovery_started: false,
            release_discovery_refreshing: false,
            release_discovery_available: false,
            stable_releases: update_helpers::offline_history_releases(),
            update_read_version: lock_root
                .as_deref()
                .and_then(update_helpers::read_update_read_version),
            history_page: 0,
            history_filter: Default::default(),
            history_busy: false,
            update_checking: false,
            update_check_failed: false,
            history_list_open: false,
            confirm_history_version: None,
            history_switch_status: None,
            source_editor: None,
            update_status: None,
            update_manifest: None,

            update_error: None,
            update_failures,
            update_progress: None,
            update_fallback: None,
            update_cancel: None,

            scene_ping_seq: 0,
            talk: Default::default(),
            desktop_feedback: None,
            desktop_celebration: None,
            work_events: Default::default(),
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
        pages::wardrobe_shop::HEIGHT
    }

    pub(crate) fn extensions_height(&self) -> f32 {
        if self.ext_selected.is_some() {
            450.
        } else {
            let notice = self.notice.as_ref().map_or(0., |_| self.notice_height());
            (NINE_GRID_HEIGHT + pages::GRID_FOOTER + notice).min(theme::PANEL_HEIGHT)
        }
    }

    // These views contain sibling tabs or transient selection rows. Measuring
    // their current child would resize and re-anchor the native window on every
    // switch. PanelFrame scrolls any overflow inside the shared viewport.
    pub(crate) fn fixed_viewport(&self) -> Option<f32> {
        match self.route {
            Route::App(AppKey::Settings)
                if self.settings_section == Some(SettingsSection::Updates) =>
            {
                Some(pages::settings::updates::HEIGHT)
            }
            Route::App(AppKey::Skins) => Some(pages::wardrobe_ui::HEIGHT),
            Route::App(AppKey::Dev) => Some(dev::HEIGHT),
            Route::App(AppKey::Shop) => Some(self.shop_height()),
            Route::App(AppKey::Extensions) => Some(self.extensions_height()),
            Route::App(AppKey::Bag) if self.bag_shelf == BagShelf::Overview => {
                Some(NINE_GRID_HEIGHT + pages::GRID_FOOTER)
            }
            Route::App(AppKey::Dex) if self.dex_section.is_none() => {
                Some(NINE_GRID_HEIGHT + pages::GRID_FOOTER)
            }
            Route::App(AppKey::Bag) if self.bag_tile_count() > HOME_PAGE_SIZE => {
                // Only the grid, footer and any visible stats persist across
                // pages. Selected details scroll into view below the grid.
                let stats = if self.bag_shelf.shows_stats() {
                    pages::bag::STAT_STRIP_HEIGHT
                } else {
                    0.
                };
                Some(NINE_GRID_HEIGHT + pages::GRID_FOOTER + stats)
            }
            Route::App(AppKey::Work) if self.work_trait.is_some() => Some(theme::PANEL_HEIGHT),
            Route::App(AppKey::Online) if self.online.show_security_opts => {
                Some(theme::PANEL_HEIGHT)
            }
            Route::App(AppKey::Fishing)
                if self.fishing_gear.is_some() && self.fishing_basket_back.is_none() =>
            {
                Some(theme::PANEL_HEIGHT)
            }
            _ => None,
        }
    }

    pub(crate) fn notice_height(&self) -> f32 {
        if self.retry_save.is_some() {
            70.
        } else {
            NOTICE_HEIGHT
        }
    }

    pub(crate) fn panel_zoom(&self) -> f32 {
        f32::from(self.view.panel_scale) / 100.
    }

    pub(crate) fn panel_size(&self) -> gpui::Size<gpui::Pixels> {
        let scaled = |value: f32| px((value * self.panel_zoom()).ceil());
        let width = if self.route == Route::App(AppKey::Mine) {
            crate::pages::game_ui::MINE_WIDTH
        } else {
            theme::PANEL_WIDTH
        };
        size(scaled(width), scaled(self.height_for()))
    }

    pub(crate) fn height_for(&self) -> f32 {
        if let Some(height) = self.fixed_viewport() {
            return height;
        }
        let notice = self.notice.as_ref().map_or(0., |_| self.notice_height());
        // Use a close estimate for the first frame only. PanelFrame then measures
        // the actual layout, including wrapping, banners, editors and empty states.
        let measured = self
            .measured_height
            .filter(|_| self.panel_location == Some(self.location()));
        if let Some(height) = measured {
            return height;
        }
        let height = match self.route {
            Route::Onboarding => NAMING_HEIGHT,
            Route::Home if self.view.hatched => HOME_HEIGHT,
            Route::Home => BOX_HEIGHT + if self.dev.enabled { 28. } else { 0. },
            Route::App(AppKey::Status) => STATUS_HEIGHT,
            Route::App(AppKey::Settings) if self.settings_section.is_some() => theme::PANEL_HEIGHT,
            Route::App(AppKey::Card) => CARD_HEIGHT + self.crown_extra_height(),
            Route::App(AppKey::Farm) => theme::PANEL_HEIGHT,
            Route::App(AppKey::Mine) => crate::pages::game_ui::MINE_HEIGHT,
            Route::App(AppKey::Fishing) if self.fishing_basket_back.is_none() => FISHING_HEIGHT,
            Route::App(AppKey::Fishing) => {
                NINE_GRID_HEIGHT
                    + if self.fish_sell_confirm.is_some() {
                        FISH_CONFIRM_HEIGHT
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Pomodoro) => {
                if self.pomodoro.active {
                    375.
                } else {
                    POMODORO_HEIGHT
                        + if self.pomodoro.break_ends_at.is_some() {
                            46.
                        } else {
                            0.
                        }
                }
            }
            Route::App(AppKey::Dex)
                if self.dex_section == Some(DexSection::Items) && self.dex_detail.is_none() =>
            {
                NINE_GRID_HEIGHT + pages::GRID_FOOTER + 64.
            }
            Route::App(AppKey::Dex) if self.dex_section.is_some() => 380.,
            Route::App(AppKey::Bag) => {
                self.bag_height()
                    + if self.bag_confirm.is_some() {
                        BAG_CONFIRM_HEIGHT
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Online)
                if self.online.state()
                    == piggy_room_client::client::ConnectionState::Disconnected =>
            {
                ONLINE_HEIGHT
            }
            Route::App(AppKey::Online | AppKey::Stats) => theme::PANEL_HEIGHT,
            Route::App(AppKey::Travel) => TRAVEL_HEIGHT,
            _ => NINE_GRID_HEIGHT,
        };
        let limit = if self.route == Route::App(AppKey::Mine) {
            crate::pages::game_ui::MINE_HEIGHT
        } else {
            theme::PANEL_HEIGHT
        };
        (height + notice).min(limit)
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
            item,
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
