use crate::*;
use gpui::prelude::*;
use gpui::{MouseButton, Render};
use piggy_ui::components::{EntryMotion, TOAST_DURATION, enter};

impl Render for PiggyPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.startup_logged
            && let Ok(path) = std::env::var("PIGGY_STARTUP_LOG")
        {
            self.startup_logged = true;
            let start = PROCESS_START.get().copied().unwrap_or_else(Instant::now);
            cx.on_next_frame(window, move |_, _, cx| {
                let millis = start.elapsed().as_secs_f64() * 1000.0;
                let _ = std::fs::write(&path, format!("{millis:.3}\n"));
                println!("PANEL_STARTUP_MS {millis:.3}");
                cx.quit();
            });
        }
        self.benchmark_frame(window, cx);
        if !self.focus_lost_hooked {
            self.focus_lost_hooked = true;
            self.focus_lost_subscription =
                Some(cx.observe_window_activation(window, |this, window, cx| {
                    if this.view.click_outside
                        && !this.view.needs_name()
                        && !window.is_window_active()
                    {
                        if desktop::panel_is_attached(cx) {
                            let panel = window.window_handle();
                            cx.spawn(async move |_, cx| {
                                Timer::after(Duration::from_millis(80)).await;
                                let _ = cx
                                    .update(|cx| desktop::close_panel_if_group_inactive(panel, cx));
                            })
                            .detach();
                        } else if this.route != Route::Home {
                            this.route = Route::Home;
                            this.notice = None;
                            this.resize_panel(window, cx);
                            cx.notify();
                        }
                    }
                }));
        }
        if self.switch_ask.is_some() && !self.has_activity() {
            self.switch_ask = None;
        }
        self.maintain_toast(window, cx);
        self.update_panel_transition();
        desktop::shape_panel_input(window, cx);
        self.maintain_care(cx);
        desktop::sync_panel_size(window, self, cx);
        piggy_ui::components::use_system_emoji(self.view.emoji_style == "text");
        let content = match self.route {
            Route::Home => self.render_home(cx).into_any_element(),
            Route::Onboarding => self.render_onboarding(window, cx).into_any_element(),
            Route::App(AppKey::Status) => self.render_status(cx).into_any_element(),
            Route::App(AppKey::Card) => self.render_card(cx).into_any_element(),
            Route::App(AppKey::Bag) => self.render_bag(cx).into_any_element(),
            Route::App(AppKey::Shop) => self.render_shop(cx).into_any_element(),
            Route::App(AppKey::Dex) => self.render_dex(cx).into_any_element(),
            Route::App(AppKey::Study) => self.render_study(cx).into_any_element(),
            Route::Interests => self.render_interests(cx).into_any_element(),
            Route::App(AppKey::Work) => self.render_work(cx).into_any_element(),
            Route::App(AppKey::Pomodoro) => self.render_pomodoro(cx).into_any_element(),
            Route::App(AppKey::Travel) => self.render_travel(cx).into_any_element(),
            Route::App(AppKey::Skins) => self.render_skins(cx).into_any_element(),
            Route::App(AppKey::Fishing) => self.render_fishing(cx).into_any_element(),
            Route::App(AppKey::Extensions) => self.render_extensions(cx).into_any_element(),
            Route::App(AppKey::Stats) => self.render_stats(cx).into_any_element(),
            Route::App(AppKey::Online) => self.render_online(window, cx).into_any_element(),
            Route::App(AppKey::Settings) => self.render_settings(cx).into_any_element(),
            Route::App(AppKey::Dev) => self.render_dev(cx).into_any_element(),
        };
        panel_shell_width(self.panel_width())
            .relative()
            .on_mouse_up(
                MouseButton::Right,
                cx.listener(|this, _, window, cx| {
                    if this.back_one_level() {
                        this.stop_bag_hold(cx);
                        this.resize_panel(window, cx);
                        cx.notify();
                    }
                }),
            )
            .when_some(desktop::panel_font(cx), |shell, font| {
                shell.font_family(font)
            })
            .when_some(self.notice.clone(), |shell, message| {
                shell.child(self.notice_block(message, cx))
            })
            .child(enter(
                ("panel-route", self.panel_transition.0),
                self.panel_transition.1,
                f32::from(self.view.anim_intensity) / 100.,
                div()
                    .id(("page-scroll-scope", self.panel_transition.0))
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .child(content)
                    .into_any_element(),
            ))
    }
}

impl PiggyPanel {
    fn update_panel_transition(&mut self) {
        let route = self.route;
        let page = if route == Route::Home {
            self.home_page
        } else {
            0
        };
        let depth = match route {
            Route::App(AppKey::Bag) => u8::from(self.bag_shelf != BagShelf::Overview),
            Route::App(AppKey::Shop) => {
                u8::from(self.shop_shelf.is_some() || self.shop_ext.is_some())
            }
            Route::App(AppKey::Study) => u8::from(self.study_stage.is_some()),
            Route::App(AppKey::Fishing) => u8::from(self.fishing_basket_back.is_some()),
            Route::App(AppKey::Work) => {
                u8::from(self.work_trait.is_some()) + u8::from(self.work_pick.is_some())
            }
            Route::App(AppKey::Dex) => {
                u8::from(self.dex_section.is_some()) + u8::from(self.dex_detail.is_some())
            }
            _ => 0,
        };
        let location = (route, page, depth);
        if self.panel_location == Some(location) {
            return;
        }
        let kind = match self.panel_location.replace(location) {
            None => EntryMotion::Open,
            Some((Route::Home, previous, _)) if route == Route::Home && page != previous => {
                EntryMotion::Slide {
                    direction: if page > previous { 1. } else { -1. },
                }
            }
            _ => EntryMotion::Page,
        };
        self.panel_transition = (self.panel_transition.0.wrapping_add(1), kind);
    }

    fn maintain_toast(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let transient = self.notice.as_ref().filter(|message| {
            self.retry_save.is_none() && !message.contains("失败") && !message.contains("未保存")
        });
        if let Some(message) = transient {
            if self.toast.as_ref().is_some_and(|(text, _)| text == message) {
                return;
            }
            let started = Instant::now();
            self.toast = Some((message.clone(), started));
            self.toast_generation = self.toast_generation.wrapping_add(1);
            cx.spawn_in(window, async move |view, cx| {
                Timer::after(TOAST_DURATION).await;
                let _ = view.update_in(cx, |state, window, cx| {
                    if state.toast.as_ref().is_some_and(|(text, at)| {
                        *at == started && state.notice.as_ref() == Some(text)
                    }) {
                        state.notice = None;
                        state.toast = None;
                        state.resize_panel(window, cx);
                        cx.notify();
                    }
                });
            })
            .detach();
        } else {
            self.toast = None;
        }
    }

    pub(crate) fn back_click(
        &mut self,
        _: &gpui::ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.back_one_level() {
            self.stop_bag_hold(cx);
            self.resize_panel(window, cx);
            cx.notify();
        }
    }

    pub(crate) fn back_one_level(&mut self) -> bool {
        match self.route {
            Route::Home | Route::Onboarding => return false,
            Route::Interests if self.switch_ask.take().is_some() => {}
            Route::Interests => self.route = Route::App(AppKey::Study),
            Route::App(AppKey::Bag) if self.bag_confirm.take().is_some() => {
                self.bag_confirm_qty = 1;
            }
            Route::App(AppKey::Bag) if self.bag_diary_index.take().is_some() => {}
            Route::App(AppKey::Bag) if self.bag_souvenir.take().is_some() => {}
            Route::App(AppKey::Bag) if self.bag_back != Route::Home => {
                self.route = std::mem::replace(&mut self.bag_back, Route::Home);
                self.bag_shelf = BagShelf::Overview;
            }
            Route::App(AppKey::Bag) if self.bag_shelf != BagShelf::Overview => {
                self.bag_shelf = BagShelf::Overview;
            }
            Route::App(AppKey::Shop) if self.shop_pick.take().is_some() => {}
            Route::App(AppKey::Shop) if self.shop_ext.take().is_some() => {}
            Route::App(AppKey::Shop) if self.shop_shelf.take().is_some() => {}
            Route::App(AppKey::Study | AppKey::Work | AppKey::Fishing | AppKey::Travel)
                if self.switch_ask.take().is_some() => {}
            Route::App(AppKey::Study) if self.study_stage.take().is_some() => {}
            Route::App(AppKey::Work) if self.work_pick.take().is_some() => {}
            Route::App(AppKey::Work) if self.work_trait.take().is_some() => {}
            Route::App(AppKey::Dex) if self.dex_detail.take().is_some() => {}
            Route::App(AppKey::Dex) if self.dex_section.take().is_some() => {}
            Route::App(AppKey::Card) if std::mem::take(&mut self.avatar_edit) => {}
            Route::App(AppKey::Card) if std::mem::take(&mut self.personality_picker) => {}
            Route::App(AppKey::Card) if self.card_edit.take().is_some() => {}
            Route::App(AppKey::Card) if self.owner_edit.take().is_some() => {}
            Route::App(AppKey::Card) if self.birthday_edit.take().is_some() => {}
            Route::App(AppKey::Travel) if std::mem::take(&mut self.recall_confirm) => {}
            Route::App(AppKey::Fishing) if self.fish_sell_confirm.take().is_some() => {}
            Route::App(AppKey::Fishing) if self.selected_fish.take().is_some() => {}
            Route::App(AppKey::Fishing) if self.fishing_basket_back.is_some() => {
                self.route = self.fishing_basket_back.take().unwrap_or(Route::Home);
                self.fish_selected.clear();
            }
            Route::App(AppKey::Fishing) if self.fishing_gear.take().is_some() => {}
            Route::App(AppKey::Fishing) => {
                self.leave_fishing();
                self.route = Route::Home;
            }
            Route::App(AppKey::Pomodoro) if self.pomodoro_custom.take().is_some() => {}
            Route::App(AppKey::Extensions) if self.ext_remove.take().is_some() => {}
            Route::App(AppKey::Extensions)
                if std::mem::take(&mut self.extensions_from_settings) =>
            {
                self.route = Route::App(AppKey::Settings);
            }
            Route::App(_) => self.route = Route::Home,
        }
        self.notice = None;
        true
    }

    pub(crate) fn start_services(&mut self, cx: &mut Context<Self>) {
        self.settle_offline_once(cx);
        self.maintain_care(cx);
        self.start_online_clock(cx);
        self.start_update_heartbeat(cx);
        self.start_rollback_retry(cx);
        if LEGACY_PANEL {
            self.start_scene_ping_watcher(cx);
        } else {
            cx.spawn(async move |this, cx| {
                loop {
                    Timer::after(Duration::from_secs(2)).await;
                    if this
                        .update(cx, |state, cx| {
                            state.panel_lock.refresh(std::process::id(), now_ms());
                            state.maintain_care(cx);
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .detach();
        }
        if let Some(request) = self.online.auto_join.take() {
            if self.view.hatched && self.view.onboarding_done {
                self.route = Route::App(AppKey::Online);
            }
            let _ = self.online.start(request);
        }
        self.ensure_online_ticker(cx);
    }

    fn maintain_care(&mut self, cx: &mut Context<Self>) {
        self.check_status_notifications(cx);
        self.ensure_travel_timer(cx);
        self.ensure_study_timer(cx);
        self.ensure_work_timer(cx);
        self.ensure_interest_timer(cx);
        self.ensure_auto_fish_timer(cx);
        self.ensure_pomodoro_state(cx);
        let tip = if self.pomodoro.active {
            let seconds = self
                .pomodoro
                .ends_at
                .map(|end| end.saturating_duration_since(Instant::now()).as_secs())
                .unwrap_or(0);
            format!("番茄 {:02}:{:02}", seconds / 60, seconds % 60)
        } else if let Some(end) = self.pomodoro.break_ends_at {
            let seconds = end.saturating_duration_since(Instant::now()).as_secs();
            format!("休息 {:02}:{:02}", seconds / 60, seconds % 60)
        } else {
            format!("今天完成 {} 个", self.pomodoro.done_today)
        };
        tray::set_tooltip(&format!("{} · {tip}", self.avatar_label()));
    }

    fn benchmark_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut finished = false;
        if let Some(bench) = self.frame_bench.as_mut() {
            if bench.target_hz > 0.0 {
                let period = Duration::from_secs_f64(1.0 / bench.target_hz);
                let since_last = Instant::now().duration_since(bench.last);
                if since_last < period {
                    std::thread::sleep(period - since_last);
                }
            }
            let now = Instant::now();
            let elapsed = now.duration_since(bench.started).as_secs_f64();
            let delta = now.duration_since(bench.last).as_secs_f64() * 1000.0;
            bench.last = now;
            if elapsed >= bench.warmup_secs {
                bench.values.push(delta);
            }
            finished = elapsed >= bench.warmup_secs + bench.run_secs;
        }
        if finished {
            if let Some(bench) = self.frame_bench.take() {
                let _ = write_frame_csv(&bench.path, &bench.values);
                print_frame_summary("PANEL", &bench.values);
            }
            cx.quit();
            return;
        }
        if self.frame_bench.is_some() {
            window.request_animation_frame();
        }
    }
}
