use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_travel(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(Self::back_click);
        let astronaut_unlocked = self.dex_acquired(DexSection::Skins, "astronaut").is_some();
        let mut destinations = Tiles::default();
        for trip in TRIPS {
            let color = match trip.key {
                "park" => TileColor::Green,
                "funfair" => TileColor::Pink,
                "zoo" => TileColor::Orange,
                "suburb" => TileColor::Lime,
                "aquarium" | "snowpeak" => TileColor::Blue,
                "bambooforest" | "sea" => TileColor::Teal,
                "mountain" | "oldtown" => TileColor::Brown,
                "hotspring" => TileColor::Red,
                "desert" => TileColor::Yellow,
                _ => TileColor::Blue,
            };
            let locked = !trip.requires.is_empty() && !astronaut_unlocked;
            let preview = super::hover::Preview::new(
                format!("{} {} · 旅行", trip.emoji, trip.label),
                vec![
                    format!(
                        "{} 分钟 · {} 金币 · 心情 {:+}",
                        trip.minutes, trip.cost, trip.happiness
                    ),
                    format!(
                        "纪念品 {} 件 · 最高 {}",
                        trip.souvenirs.len(),
                        rarity_label(piggy_core::travel::best_rarity(trip))
                    ),
                    if locked {
                        format!("解锁条件 · {}", trip.requires)
                    } else if self.view.coins < trip.cost {
                        "金币不足".into()
                    } else {
                        "回来会带回纪念品".into()
                    },
                ],
            );
            destinations = destinations.child(
                app_tile(
                    trip.key,
                    trip.emoji,
                    trip.label,
                    color,
                    TileStyle {
                        small: true,
                        locked,
                        dim: locked || self.view.coins < trip.cost,
                        ..Default::default()
                    },
                )
                .id(gpui::SharedString::from(format!("travel-{}", trip.key)))
                .tooltip(preview.tooltip())
                .when(!locked && self.view.coins >= trip.cost, |tile| {
                    tile.on_click(
                        cx.listener(move |this, _, window, cx| this.apply_travel(trip, window, cx)),
                    )
                }),
            );
        }

        let active_banner: AnyElement = if let Some(activity) = self.view.activity.clone() {
            let left = activity.seconds_left(now_ms());
            let refund = activity.recall_refund(now_ms());
            let mut card = div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .mb(px(6.))
                .px(px(9.))
                .py(px(6.))
                .rounded(px(12.))
                .border_2()
                .border_color(rgb(theme::PRIMARY))
                .bg(rgb(theme::PRIMARY_SOFT))
                .text_size(px(10.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT));
            let title = if self.recall_confirm {
                format!("召回「{}」？", activity.label)
            } else {
                let status = if left == 0 {
                    "已到时间".to_string()
                } else {
                    format!("{} 后回来", format_clock(left))
                };
                format!(
                    "{} 旅途中 · {} · {}",
                    activity.emoji, activity.label, status
                )
            };
            let mut top = div()
                .flex()
                .items_center()
                .justify_between()
                .child(inline_label(title, 10.));
            if self.recall_confirm {
                top =
                    top.child(
                        div()
                            .flex()
                            .gap(px(4.))
                            .child(mini_button("recall-cancel", "取消", false).on_click(
                                cx.listener(|this, _, window, cx| {
                                    this.recall_confirm = false;
                                    this.resize_panel(window, cx);
                                    cx.notify();
                                }),
                            ))
                            .child(mini_button("recall-confirm", "确认召回", true).on_click(
                                cx.listener(|this, _, window, cx| this.recall_travel(window, cx)),
                            )),
                    );
            } else {
                let mut actions = div().flex().gap(px(4.)).child(
                    mini_button("recall-travel", "召回", false).on_click(cx.listener(
                        |this, _, window, cx| {
                            this.recall_confirm = true;
                            this.resize_panel(window, cx);
                            cx.notify();
                        },
                    )),
                );
                if left == 0 {
                    actions = actions.child(
                        mini_button("settle-travel", "结算", true)
                            .on_click(cx.listener(|this, _, _, cx| this.settle_travel(cx))),
                    );
                }
                top = top.child(actions);
            }
            card = card.child(top);
            if self.recall_confirm {
                card = card.child(
                    div()
                        .text_size(px(9.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_2))
                        .child(inline_label(
                            format!(
                                "按剩余时间退：+{}🪙 · -{}💗 · +{}🍚",
                                refund.coins, refund.happiness, refund.satiety
                            ),
                            9.5,
                        )),
                );
            }
            card.into_any_element()
        } else {
            div().into_any_element()
        };
        self.panel_frame(cx)
            .header(app_header("🧳", "旅行", None, on_back))
            .child(self.switch_banner(cx))
            .child(active_banner)
            .child(self.paged_tiles(Grid::Travel, destinations, cx))
    }
}

impl PiggyPanel {
    pub(crate) fn apply_travel(
        &mut self,
        trip: &'static piggy_core::travel::Trip,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.recall_confirm = false;
        if self.has_activity() {
            self.request_switch(SwitchTarget::Travel(trip), window, cx);
            return;
        }
        let astronaut_unlocked = self.dex_acquired(DexSection::Skins, "astronaut").is_some();
        if let Some(reason) = travel_block_reason(
            trip,
            self.view.coins,
            self.view.satiety,
            self.view.health,
            astronaut_unlocked,
            self.view.activity.is_some() || self.view.study_activity.is_some(),
        ) {
            self.notice = Some(reason);
            cx.notify();
            return;
        }
        let now = now_ms();
        let activity = TripActivity::start(trip, now, travel_duration_seconds(trip.minutes));
        let activity_value = activity.to_value();
        let coins = self.view.coins - trip.cost;
        let happiness = (i64::from(self.view.happiness) + trip.happiness).clamp(0, 100) as u8;
        let satiety = (i64::from(self.view.satiety) + trip.satiety).clamp(0, 100) as u8;
        let change = PendingChange::Travel {
            coins,
            happiness,
            satiety,
            souvenirs: self.view.souvenir_list.clone(),
            dex: self.view.dex.clone(),
            activity: Some(activity_value.clone()),
        };
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            if let Some(owner) = save.owner.as_object_mut() {
                owner.insert("coins".to_string(), Value::from(coins));
            }
            if let Some(pig) = save.pig.as_object_mut() {
                pig.insert("happiness".to_string(), Value::from(happiness));
                pig.insert("satiety".to_string(), Value::from(satiety));
                pig.insert("activity".to_string(), activity_value);
            }
        }
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        let left = format_clock(activity.seconds_left(now));
        let succeeded = result.is_ok();
        self.notice = Some(match result {
            Ok(_) if has_save => format!(
                "出发去{}：-{}🪙 · 心情+{} · 饱食{} · {} 后回来（已保存）",
                trip.label, trip.cost, trip.happiness, trip.satiety, left
            ),
            Ok(_) => format!(
                "出发去{}：-{}🪙 · 心情+{} · 饱食{} · {} 后回来（未找到可写入的存档）",
                trip.label, trip.cost, trip.happiness, trip.satiety, left
            ),
            Err(error) => format!("出发保存失败，可点重试：{error}"),
        });
        if succeeded {
            self.start_travel_timer(cx);
        }
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn start_travel_timer(&mut self, cx: &mut Context<Self>) {
        if self.view.activity.is_none() || self.retry_save.is_some() {
            return;
        }
        self.travel_generation = self.travel_generation.wrapping_add(1);
        let generation = self.travel_generation;
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_secs(1)).await;
                let keep_going = this
                    .update(cx, |state, cx| {
                        if state.travel_generation != generation {
                            return false;
                        }
                        let Some(activity) = state.view.activity.clone() else {
                            return false;
                        };
                        if activity.is_due(now_ms()) {
                            state.settle_travel(cx);
                            cx.notify();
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

    pub(crate) fn ensure_travel_timer(&mut self, cx: &mut Context<Self>) {
        if self.view.activity.is_some() && self.travel_generation == 0 && self.retry_save.is_none()
        {
            self.start_travel_timer(cx);
        }
    }

    pub(crate) fn settle_travel(&mut self, cx: &mut Context<Self>) {
        self.recall_confirm = false;
        self.travel_generation = self.travel_generation.wrapping_add(1);
        let Some(activity) = self.view.activity.clone() else {
            self.notice = Some("没有进行中的旅行。".to_string());
            cx.notify();
            return;
        };
        let Some(trip) = trip_by_key(&activity.key) else {
            self.notice = Some("旅行目的地不在目录中。".to_string());
            cx.notify();
            return;
        };
        let now = now_ms();
        let pick = pick_souvenir(trip, now as u64);
        let mut souvenirs = self
            .view
            .souvenir_list
            .as_array()
            .cloned()
            .unwrap_or_default();
        souvenirs.push(serde_json::json!({
            "key": pick.key,
            "emoji": pick.emoji,
            "label": pick.label,
            "rarity": pick.rarity,
            "story": pick.story,
            "from": trip.key,
            "fromLabel": trip.label,
            "gotAt": now,
            "price": pick.price,
        }));
        let souvenir_list = Value::Array(souvenirs);
        let mut dex = self.view.dex.clone();
        if !dex.is_object() {
            dex = Value::Object(Default::default());
        }
        if let Some(root) = dex.as_object_mut() {
            let mut sections = root
                .get("souvenirs")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let mut record = sections
                .get(pick.key)
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let count = record.get("count").and_then(Value::as_i64).unwrap_or(0) + 1;
            record.insert("count".to_string(), Value::from(count));
            record
                .entry("firstAt".to_string())
                .or_insert(Value::from(now));
            sections.insert(pick.key.to_string(), Value::Object(record));
            root.insert("souvenirs".to_string(), Value::Object(sections));
        }

        let change = PendingChange::Travel {
            coins: self.view.coins,
            happiness: self.view.happiness,
            satiety: self.view.satiety,
            souvenirs: souvenir_list.clone(),
            dex: dex.clone(),
            activity: None,
        };
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            if let Some(owner) = save.owner.as_object_mut() {
                owner.insert("souvenirs".to_string(), souvenir_list);
                owner.insert("dex".to_string(), dex);
            }
            if let Some(pig) = save.pig.as_object_mut() {
                pig.insert("activity".to_string(), Value::Null);
            }
        }
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) if has_save => format!(
                "从{}回来：带回「{}」{}（已保存）",
                trip.label,
                pick.label,
                rarity_label(pick.rarity)
            ),
            Ok(_) => format!(
                "从{}回来：带回「{}」{}（未找到可写入的存档）",
                trip.label,
                pick.label,
                rarity_label(pick.rarity)
            ),
            Err(error) => format!("旅行结算保存失败，可点重试：{error}"),
        });
        cx.notify();
    }

    pub(crate) fn recall_travel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.recall_confirm = false;
        self.travel_generation = self.travel_generation.wrapping_add(1);
        let Some(activity) = self.view.activity.clone() else {
            self.notice = Some("没有进行中的旅行。".to_string());
            cx.notify();
            return;
        };
        let refund = activity.recall_refund(now_ms());
        let coins = self.view.coins + refund.coins;
        let happiness = (i64::from(self.view.happiness) - refund.happiness).clamp(0, 100) as u8;
        let satiety = (i64::from(self.view.satiety) + refund.satiety).clamp(0, 100) as u8;
        let change = PendingChange::Travel {
            coins,
            happiness,
            satiety,
            souvenirs: self.view.souvenir_list.clone(),
            dex: self.view.dex.clone(),
            activity: None,
        };
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            if let Some(owner) = save.owner.as_object_mut() {
                owner.insert("coins".to_string(), Value::from(coins));
            }
            if let Some(pig) = save.pig.as_object_mut() {
                pig.insert("happiness".to_string(), Value::from(happiness));
                pig.insert("satiety".to_string(), Value::from(satiety));
                pig.insert("activity".to_string(), Value::Null);
            }
        }
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) if has_save => format!(
                "提前召回：+{}🪙 · -{}💗 · +{}🍚（已保存）",
                refund.coins, refund.happiness, refund.satiety
            ),
            Ok(_) => format!(
                "提前召回：+{}🪙 · -{}💗 · +{}🍚（未找到可写入的存档）",
                refund.coins, refund.happiness, refund.satiety
            ),
            Err(error) => format!("召回保存失败，可点重试：{error}"),
        });
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn sell_souvenir(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (coins, souvenirs, label, emoji, price) =
            match sell_souvenir_change(self.view.coins, &self.view.souvenir_list, index) {
                Ok(result) => result,
                Err(reason) => {
                    self.notice = Some(reason);
                    cx.notify();
                    return;
                }
            };
        let change = PendingChange::SellSouvenir {
            coins,
            souvenirs: souvenirs.clone(),
        };
        let mut candidate = self.save.clone();
        if let Some(owner) = candidate
            .as_mut()
            .and_then(|save| save.owner.as_object_mut())
        {
            owner.insert("coins".to_string(), Value::from(coins));
            owner.insert("souvenirs".to_string(), souvenirs);
            let mut stats = owner
                .get("stats")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let sales = stats.get("sales").and_then(Value::as_i64).unwrap_or(0) + 1;
            stats.insert("sales".to_string(), Value::from(sales));
            owner.insert("stats".to_string(), Value::Object(stats));
        }
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                crate::PiggyPanel::apply_change(self, change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) if has_save => {
                format!("卖掉「{emoji} {label}」：+{price}🪙（已保存）")
            }
            Ok(_) => format!("卖掉「{emoji} {label}」：+{price}🪙（未找到可写入的存档）"),
            Err(error) => format!("出售保存失败，可点重试：{error}"),
        });
        self.resize_panel(window, cx);
        cx.notify();
    }
}
