use crate::*;
use gpui::Render;
use gpui::prelude::*;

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
                            window.resize(size(px(this.panel_width()), px(this.height_for())));
                            cx.notify();
                        }
                    }
                }));
        }
        desktop::shape_panel_input(window, cx);
        self.maintain_care(cx);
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
        };
        panel_shell_width(self.panel_width())
            .relative()
            .when(
                matches!(self.route, Route::Home | Route::Onboarding),
                |shell| shell.bg(rgb(0xfaf7f0)),
            )
            .child(content)
            .when(
                matches!(self.route, Route::App(_) | Route::Interests),
                |shell| {
                    shell.child(
                        div()
                            .absolute()
                            .bottom(px(0.))
                            .left(px(0.))
                            .right(px(0.))
                            .h(px(8.))
                            .bg(rgb(theme::BG)),
                    )
                },
            )
    }
}

impl PiggyPanel {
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
        if self.view.hatched
            && self.view.onboarding_done
            && std::env::var("PIGGY_ROOM_AUTO").is_ok_and(|value| !value.trim().is_empty())
        {
            self.route = Route::App(AppKey::Online);
            self.ensure_online_ticker(cx);
        }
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
