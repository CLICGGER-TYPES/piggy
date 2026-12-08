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
            self.focus_lost_subscription = Some(cx.on_focus_lost(window, |this, window, cx| {
                if this.view.click_outside && this.route != Route::Home {
                    this.route = Route::Home;
                    this.notice = None;
                    window.resize(size(px(this.panel_width()), px(this.height_for())));
                    cx.notify();
                }
            }));
        }
        if !self.online_clock_started {
            self.online_clock_started = true;
            self.start_online_clock(cx);
        }
        let tray_tooltip = if self.pomodoro.active {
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
        crate::tray::set_tooltip(&format!("{} · {tray_tooltip}", self.avatar_label()));
        self.settle_offline_once(window, cx);
        self.check_status_notifications(cx);
        self.ensure_travel_timer(cx);
        self.ensure_study_timer(cx);
        self.ensure_work_timer(cx);
        self.ensure_interest_timer(cx);
        self.ensure_auto_fish_timer(cx);
        self.ensure_pomodoro_state(cx);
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
            .child(content)
            .child(
                div()
                    .absolute()
                    .bottom(px(0.))
                    .left(px(0.))
                    .right(px(0.))
                    .h(px(8.))
                    .bg(rgb(theme::BG)),
            )
    }
}

impl PiggyPanel {
    pub(crate) fn start_tray_control(&mut self, window: &Window, cx: &mut Context<Self>) {
        let window_ops = self.platform.window.clone();
        cx.spawn_in(window, async move |_, cx| {
            loop {
                Timer::after(Duration::from_millis(200)).await;
                let actions = crate::tray::take_actions();
                if actions.is_empty() {
                    continue;
                }
                let _ = cx.update(|window, _| {
                    for action in actions {
                        match action {
                            crate::tray::TrayAction::Hide => window_ops.hide(window),
                            crate::tray::TrayAction::Show => window_ops.show(window),
                        }
                    }
                });
            }
        })
        .detach();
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
