use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn start_scene_ping_watcher(&mut self, cx: &mut Context<Self>) {
        if !self.panel_lock.owned() {
            return;
        }
        // Ignore a ping left over from the previous run; only react to new clicks.
        let mut last = read_scene_ping()
            .map(|(seq, _, _, _, _)| seq)
            .unwrap_or(self.scene_ping_seq);
        let cooldown_ms = panel_action_cooldown_ms();
        let mut last_action_ms = 0i64;
        let mut replay = save_root().map(|root| {
            piggy_core::event_auth::PersistentReplayCache::open(
                root.join("piggy.nonce-ledger-panel.jsonl"),
                event_window_ms(),
                now_ms(),
            )
        });
        let verify_root = save_root();
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_millis(250)).await;
                if !this
                    .update(cx, |state, _| {
                        state.panel_lock.refresh(std::process::id(), now_ms())
                    })
                    .unwrap_or(false)
                {
                    break;
                }
                let Some((seq, kind, ts, nonce, signature)) = read_scene_ping() else {
                    continue;
                };
                if seq == last {
                    continue;
                }
                last = seq;
                let Some(root) = &verify_root else {
                    continue;
                };
                if !piggy_core::event_auth::verify_signature(
                    root,
                    piggy_core::event_auth::Role::Scene,
                    seq,
                    &kind,
                    ts,
                    &nonce,
                    &signature,
                ) || !replay
                    .as_mut()
                    .is_some_and(|cache| cache.accept(&nonce, ts, now_ms()))
                {
                    continue;
                }
                let actionable = matches!(kind.as_str(), "pet" | "feed" | "clicked");
                let now = now_ms();
                let allowed = !actionable || action_allowed(last_action_ms, now, cooldown_ms);
                if actionable && allowed {
                    last_action_ms = now;
                }
                let _ = this.update(cx, |state, cx| {
                    state.scene_ping_seq = seq;
                    if !allowed {
                        cx.notify();
                        return;
                    }
                    let reply = match kind.as_str() {
                        "feed" => {
                            let food_key = state
                                .view
                                .inventory
                                .iter()
                                .find(|(key, count)| {
                                    *count > 0
                                        && item_by_key(key)
                                            .is_some_and(|item| item.kind == ItemKind::Food)
                                })
                                .map(|(key, _)| key.clone());
                            match food_key {
                                Some(key) => state.use_bag_item(&key),
                                None => "背包里没有食物了。".to_string(),
                            }
                        }
                        "pet" | "clicked" => state.pet_from_scene(),
                        _ => "桌宠动了一下。".to_string(),
                    };
                    if state.desktop_feedback.is_none() {
                        state.pet_line(piggy_core::motion::PetMotionState::Speak, reply);
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(crate) fn apply_scene_scale(
        &mut self,
        scale: u8,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_scene_scale_field(save, scale);
        }
        let change = PendingChange::SceneScale(scale);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        match result {
            Ok(_) => {
                self.notice = Some("小猪尺寸已保存".to_string());
            }
            Err(error) => {
                self.notice = Some(format!("保存失败，可点重试：{error}"));
            }
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn watch_window_bounds(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.window_watch_since = Some(Instant::now());
        self._window_bounds_subscription =
            Some(cx.observe_window_bounds(window, |this, window, cx| {
                if this
                    .window_watch_since
                    .is_none_or(|since| since.elapsed() < Duration::from_secs(2))
                {
                    return;
                }
                let origin = window.bounds().origin;
                let x = f32::from(origin.x).round() as i32;
                let y = f32::from(origin.y).round() as i32;
                if (x, y) == (this.view.window_x, this.view.window_y) {
                    return;
                }
                this.view.window_x = x;
                this.view.window_y = y;
                this.window_save_pending = Some((x, y));
                this.window_save_generation = this.window_save_generation.wrapping_add(1);
                let generation = this.window_save_generation;
                cx.spawn(async move |this, cx| {
                    Timer::after(Duration::from_millis(700)).await;
                    let _ = this.update(cx, |state, cx| {
                        if state.window_save_generation != generation {
                            return;
                        }
                        if let Some((x, y)) = state.window_save_pending.take() {
                            state.persist_window_position(x, y, cx);
                        }
                    });
                })
                .detach();
                cx.notify();
            }));
    }

    pub(crate) fn persist_window_position(&mut self, x: i32, y: i32, cx: &mut Context<Self>) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_window_position_field(save, x, y);
        }
        let change = PendingChange::WindowPosition { x, y };
        match candidate {
            Some(candidate) => {
                let _ = self.save_change(candidate, change);
            }
            None => self.apply_change(change),
        }
        cx.notify();
    }

    pub(crate) fn apply_window_position(
        &mut self,
        x: i32,
        y: i32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_window_position_field(save, x, y);
        }
        let change = PendingChange::WindowPosition { x, y };
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) => format!("窗口位置已保存：({x}, {y})，下次启动恢复"),
            Err(error) => format!("保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn skin_unlocked(&self, key: &str) -> bool {
        if key == "default" {
            return true;
        }
        if let Some(skin) = SKINS.iter().find(|skin| skin.key == key) {
            return skin.source != "职业解锁"
                || self.dex_acquired(DexSection::Skins, key).is_some();
        }
        self.view.custom_skins.iter().any(|skin| skin.key == key)
    }

    pub(crate) fn apply_skin_change(
        &mut self,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.skin_unlocked(key) {
            self.notice = Some("这款皮肤还没解锁。".to_string());
            cx.notify();
            return;
        }
        if self.view.current_skin == key {
            self.notice = Some("已经在用这款皮肤。".to_string());
            cx.notify();
            return;
        }
        let label = if key == "default" {
            "默认小猪".to_string()
        } else if let Some(skin) = SKINS.iter().find(|skin| skin.key == key) {
            skin.label.to_string()
        } else {
            self.view
                .custom_skins
                .iter()
                .find(|skin| skin.key == key)
                .map(|skin| skin.label.clone())
                .unwrap_or_else(|| key.to_string())
        };
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            set_skin_in_save(save, key);
            piggy_core::life::record_dex(save, "skins", key, now_ms());
        }
        let change = PendingChange::Skin(key.to_string());
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) if has_save => format!("已换上 {label}（已保存）"),
            Ok(_) => format!("已换上 {label}（未找到可写入的存档）"),
            Err(error) => format!("换肤保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }
}

pub(crate) fn scene_event_kind(change: &PendingChange, view: &PanelView) -> Option<&'static str> {
    match change {
        PendingChange::Pet(_) => Some("petted"),
        PendingChange::Bag {
            satiety,
            happiness,
            cleanliness,
            ..
        } => {
            if *satiety > view.satiety {
                Some("fed")
            } else if *cleanliness > view.cleanliness {
                Some("bathed")
            } else if *happiness > view.happiness {
                Some("played")
            } else {
                None
            }
        }
        PendingChange::FishCatch { .. } | PendingChange::AutoFishCatch { .. } => Some("fished"),
        PendingChange::Travel { .. } => Some("traveled"),
        PendingChange::SellSouvenir { .. } => Some("sold"),
        PendingChange::Pomodoro { .. } => Some("focused"),
        PendingChange::Skin(_) => Some("dressed"),
        _ => None,
    }
}
