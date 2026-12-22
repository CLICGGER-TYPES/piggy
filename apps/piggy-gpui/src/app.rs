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
        self.view.sync_sound_levels();
        let zoom = if self.route == Route::App(AppKey::Mine) {
            mine_zoom(window, self.panel_zoom())
        } else {
            self.panel_zoom()
        };
        window.set_content_scale(zoom);
        self.benchmark_frame(window, cx);
        piggy_ui::juice::configure(window, cx, self.view.anim_intensity);
        if !self.focus_lost_hooked {
            self.focus_lost_hooked = true;
            self.focus_lost_subscription =
                Some(cx.observe_window_activation(window, |this, window, cx| {
                    if this.dismiss_on_outside() && !window.is_window_active() {
                        if desktop::panel_is_attached(cx) {
                            desktop::check_panel_focus_later(cx);
                        } else if this.route != Route::Home && !desktop::extension_game_open(cx) {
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
        self.maintain_toast(window, false, cx);
        self.refresh_games(cx);
        self.update_panel_transition();
        desktop::sync_panel_level(self.view.always_on_top, window, cx);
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
            Route::App(AppKey::Farm) => return self.render_farm_window(cx, false),
            Route::App(AppKey::Mine) => return self.render_mine_window(cx),
            Route::App(AppKey::Extensions) => self.render_extensions(cx).into_any_element(),
            Route::App(AppKey::Stats) => self.render_stats(cx).into_any_element(),
            Route::App(AppKey::Online) => self.render_online(cx).into_any_element(),
            Route::App(AppKey::Settings) => self.render_settings(cx).into_any_element(),
            Route::App(AppKey::Dev) => self.render_dev(cx).into_any_element(),
        };
        let top = self.top_button(cx);
        let shell = panel_shell_width(theme::PANEL_WIDTH)
            .w_full()
            .on_mouse_down_out(
                cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                    let dismiss = this.dismiss_on_outside();
                    let attached = desktop::panel_is_attached(cx);
                    if dismiss && attached && event.button != MouseButton::Right {
                        if crate::platform::PlatformKind::detect()
                            == crate::platform::PlatformKind::X11
                        {
                            cx.defer(desktop::hide_panel);
                        } else {
                            window.remove_window();
                        }
                    }
                }),
            )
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
            .when_some(
                self.notice
                    .clone()
                    .filter(|_| matches!(self.route, Route::Home | Route::Onboarding)),
                |shell, message| {
                    shell.child(div().flex_none().child(self.notice_block(message, cx)))
                },
            )
            .when(self.route == Route::Home && self.view.hatched, |shell| {
                // The home grid has no PanelFrame header. Give a wrapping
                // offline report its actual height above the three rows.
                let measure = self.panel_measure(cx);
                let has_notice = self.notice.is_some();
                shell.on_children_prepainted(move |children, _, cx| {
                    let banner = children
                        .first()
                        .filter(|_| has_notice)
                        .map_or(0., |bounds| f32::from(bounds.size.height));
                    measure(HOME_HEIGHT + banner, cx);
                })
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
            .when(self.floating_notice(), |shell| {
                shell.child(
                    div()
                        .absolute()
                        .bottom(px(8.))
                        .w_full()
                        .child(self.notice_block(self.notice.clone().unwrap_or_default(), cx)),
                )
            })
            .children(top);
        if desktop::skip_x11_panel_open_motion(cx) {
            shell.into_any_element()
        } else {
            piggy_ui::juice::pop("panel-open", shell).into_any_element()
        }
    }
}

// A compositor can constrain a popup even when its requested size is fixed.
fn mine_zoom(window: &Window, zoom: f32) -> f32 {
    use crate::pages::game_ui::{MINE_HEIGHT, MINE_WIDTH};
    let size = window.platform_size();
    zoom.min(f32::from(size.width) / MINE_WIDTH)
        .min(f32::from(size.height) / MINE_HEIGHT)
        .max(0.01)
}

pub(crate) struct ExtensionGameWindow {
    pub(crate) panel: Entity<PiggyPanel>,
    pub(crate) game: AppKey,
    pub(crate) _panel_subscription: Option<gpui::Subscription>,
}

impl Render for ExtensionGameWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.game == AppKey::Mine {
            window.set_content_scale(mine_zoom(window, 1.));
        }
        let content = self.panel.update(cx, |panel, cx| {
            panel.refresh_games(cx);
            panel.maintain_toast(window, true, cx);
            match self.game {
                AppKey::Farm => panel.render_farm_window(cx, true),
                AppKey::Mine => panel.render_mine_standalone(cx),
                _ => div().into_any_element(),
            }
        });
        div().size_full().overflow_hidden().child(content)
    }
}

type Position = gpui::Point<gpui::Pixels>;

#[derive(Default)]
pub(crate) struct BackToTop {
    offset: Option<Position>,
    drag: Option<ButtonDrag>,
}

struct ButtonDrag {
    start: Position,
    offset: Position,
    moved: bool,
}

impl BackToTop {
    fn clamp(offset: Position, bounds: Bounds<gpui::Pixels>) -> Position {
        let inset = px(8.);
        let max_x = (bounds.size.width - px(38.)).max(inset);
        let max_y = (bounds.size.height - px(38.)).max(inset);
        point(offset.x.clamp(inset, max_x), offset.y.clamp(inset, max_y))
    }

    fn move_to(&mut self, pos: Position, bounds: Bounds<gpui::Pixels>) {
        let Some(drag) = &mut self.drag else { return };
        let delta = pos - drag.start;
        drag.moved |= f32::from(delta.x).hypot(f32::from(delta.y)) >= 4.;
        if drag.moved {
            self.offset = Some(Self::clamp(drag.offset + delta, bounds));
        }
    }
}

impl PiggyPanel {
    fn top_button(&self, cx: &mut Context<Self>) -> Option<gpui::Stateful<Div>> {
        if self.panel_scroll.offset().y >= px(-36.) && self.back_to_top.drag.is_none() {
            return None;
        }
        let bounds = self.panel_scroll.bounds();
        let offset = BackToTop::clamp(
            self.back_to_top
                .offset
                .unwrap_or(point(bounds.size.width, bounds.size.height)),
            bounds,
        );
        let pos = bounds.origin + offset - point(px(2.), px(2.));
        // Capture across the entire window, including the button's own occluding
        // hitbox and the area beyond the viewport during a pointer grab.
        let motion = cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
            if this.back_to_top.drag.is_some() {
                if event.pressed_button == Some(MouseButton::Left) {
                    this.back_to_top
                        .move_to(event.position, this.panel_scroll.bounds());
                } else {
                    this.back_to_top.drag = None;
                }
                cx.stop_propagation();
                cx.notify();
            }
        });
        let release = cx.listener(|this, event: &gpui::MouseUpEvent, _, cx| {
            if event.button == MouseButton::Left && this.back_to_top.drag.is_some() {
                this.back_to_top
                    .move_to(event.position, this.panel_scroll.bounds());
                if let Some(drag) = this.back_to_top.drag.take()
                    && !drag.moved
                {
                    this.reset_scroll();
                }
                cx.stop_propagation();
                cx.notify();
            }
        });
        Some(
            div()
                .id("back-to-top")
                .absolute()
                .left(pos.x)
                .top(pos.y)
                .size(px(30.))
                .rounded_full()
                .border_1()
                .border_color(rgb(theme::BORDER))
                .bg(rgb(theme::BG_INPUT))
                .shadow(vec![theme::soft_shadow()])
                .cursor_pointer()
                .hover(|s| s.bg(rgb(theme::PRIMARY_SOFT)))
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, e: &gpui::MouseDownEvent, _, cx| {
                        this.back_to_top.drag = Some(ButtonDrag {
                            start: e.position,
                            offset,
                            moved: false,
                        });
                        cx.stop_propagation();
                    }),
                )
                .child(
                    gpui::canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| {
                            window.on_mouse_event(move |event, phase, window, cx| {
                                if phase == gpui::DispatchPhase::Capture {
                                    motion(event, window, cx);
                                }
                            });
                            window.on_mouse_event(move |event, phase, window, cx| {
                                if phase == gpui::DispatchPhase::Capture {
                                    release(event, window, cx);
                                }
                            });
                            let center = bounds.center();
                            let mut arrow = gpui::PathBuilder::stroke(px(2.));
                            let head = center - point(px(0.), px(6.));
                            arrow.move_to(center + point(px(0.), px(6.)));
                            arrow.line_to(head);
                            arrow.move_to(center - point(px(6.), px(0.)));
                            arrow.line_to(head);
                            arrow.line_to(center + point(px(6.), px(0.)));
                            if let Ok(path) = arrow.build() {
                                window.paint_path(path, rgb(theme::TEXT));
                            }
                        },
                    )
                    .size_full(),
                ),
        )
    }

    fn panel_measure(&self, cx: &Context<Self>) -> impl Fn(f32, &mut App) + 'static {
        let panel = cx.weak_entity();
        let generation = self.panel_transition.0;
        let measured = self.measured_height;
        let fixed = self.fixed_viewport().is_some();
        move |height, cx| {
            let height = height.ceil().min(theme::PANEL_HEIGHT);
            // Fractional zoom rounds the top and bottom separately during
            // entry motion. Keep the larger measurement across a 1px wobble
            // instead of repositioning the popup on every animation frame.
            if !fixed && measured.is_none_or(|old| height > old || height < old - 1.) {
                let panel = panel.clone();
                cx.defer(move |cx| {
                    let _ = panel.update(cx, |this, cx| {
                        if this.panel_transition.0 == generation
                            && this.measured_height != Some(height)
                        {
                            this.measured_height = Some(height);
                            cx.notify();
                        }
                    });
                });
            }
        }
    }

    // Temporary action feedback must not push a pager away from the pointer.
    // Persistent errors and the retry button still participate in layout.
    fn floating_notice(&self) -> bool {
        self.toast.is_some()
            && matches!(
                self.route,
                Route::App(AppKey::Bag | AppKey::Shop | AppKey::Skins | AppKey::Extensions)
            )
    }

    pub(crate) fn panel_frame(&self, cx: &mut Context<Self>) -> PanelFrame {
        PanelFrame::new(&self.panel_scroll, self.panel_measure(cx)).when_some(
            self.notice.clone().filter(|_| !self.floating_notice()),
            |frame, message| frame.notice(self.notice_block(message, cx)),
        )
    }

    pub(crate) fn reset_scroll(&mut self) {
        self.panel_scroll.set_offset(point(px(0.), px(0.)));
        self.back_to_top.drag = None;
    }

    pub(crate) fn location(&self) -> (Route, usize, u8) {
        let route = self.route;
        let page = match route {
            Route::App(AppKey::Settings) => self.settings_section.map_or(0, |s| s as usize + 1),
            Route::App(AppKey::Farm) => self.farm_ui.tab_index(),
            Route::App(AppKey::Mine) => self.mine_ui.tab_index(),
            Route::App(AppKey::Dev) => self.dev.page_index(),
            Route::App(AppKey::Online) => self.online.state() as usize,
            Route::App(AppKey::Bag) => self.bag_shelf as usize,
            Route::App(AppKey::Dex) => self.dex_section.map_or(0, |s| s as usize + 1),
            Route::App(AppKey::Skins) => self.wardrobe_tab as usize,
            Route::App(AppKey::Shop) if self.wardrobe_shop_open => {
                ShopShelf::ALL.len() + 1 + self.wardrobe_shop_page as usize
            }
            Route::App(AppKey::Shop) => self.shop_shelf.map_or(0, |s| s as usize + 1),
            Route::App(AppKey::Pomodoro) => {
                usize::from(self.pomodoro.active) + 2 * usize::from(self.pomodoro_custom.is_some())
            }
            _ => 0,
        };
        let depth = match route {
            Route::App(AppKey::Bag) => u8::from(self.bag_shelf != BagShelf::Overview),
            Route::App(AppKey::Card) => u8::from(self.avatar_edit || self.personality_picker),
            Route::App(AppKey::Shop) => {
                u8::from(self.shop_shelf.is_some() || self.shop_ext.is_some())
            }
            Route::App(AppKey::Study) => u8::from(self.study_stage.is_some()),
            Route::App(AppKey::Fishing) => u8::from(self.fishing_basket_back.is_some()),
            Route::App(AppKey::Work) => u8::from(self.work_trait.is_some()),
            Route::App(AppKey::Dex) => {
                u8::from(self.dex_section.is_some()) + u8::from(self.dex_detail.is_some())
            }
            _ => 0,
        };
        (route, page, depth)
    }

    fn update_panel_transition(&mut self) {
        let location = self.location();
        let (route, _, depth) = location;
        if self.panel_location == Some(location) {
            return;
        }
        self.reset_scroll();
        // Sibling tabs share a viewport and element scope. Changing that
        // scope would replay both the shell motion and every row entrance.
        let previous = self.panel_location.replace(location);
        if previous.is_some_and(|(old, _, level)| {
            old == route && (level == depth || route == Route::App(AppKey::Shop))
        }) && matches!(
            route,
            Route::App(AppKey::Skins | AppKey::Shop | AppKey::Farm | AppKey::Mine | AppKey::Dev)
        ) {
            return;
        }
        self.measured_height = None;
        let kind = if previous.is_none() {
            EntryMotion::Open
        } else {
            EntryMotion::Page
        };
        self.panel_transition = (self.panel_transition.0.wrapping_add(1), kind);
    }

    fn maintain_toast(&mut self, window: &mut Window, standalone: bool, cx: &mut Context<Self>) {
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
                        if !standalone {
                            state.resize_panel(window, cx);
                        }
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
            Route::App(AppKey::Shop)
                if self.wardrobe_shop_return
                    && self.shop_shelf.is_none()
                    && self.shop_ext.is_none() =>
            {
                self.wardrobe_shop_open = false;
                self.wardrobe_shop_return = false;
                self.route = Route::App(AppKey::Skins);
            }
            Route::App(AppKey::Shop) if std::mem::take(&mut self.wardrobe_shop_open) => {
                self.route = Route::Home;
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
            Route::App(AppKey::Farm | AppKey::Mine) => self.route = Route::App(AppKey::Extensions),
            Route::App(AppKey::Extensions) if self.ext_remove.take().is_some() => {}
            Route::App(AppKey::Extensions)
                if std::mem::take(&mut self.extensions_from_settings) =>
            {
                self.route = Route::App(AppKey::Settings);
            }
            Route::App(AppKey::Online)
                if self.online.state()
                    == piggy_room_client::client::ConnectionState::Disconnected
                    && (std::mem::take(&mut self.online.show_security_opts)
                        || std::mem::take(&mut self.online.show_join)) => {}
            Route::App(AppKey::Settings) if self.settings_section.take().is_some() => {}
            Route::App(_) => self.route = Route::Home,
        }
        self.notice = None;
        true
    }

    pub(crate) fn start_services(&mut self, cx: &mut Context<Self>) {
        self.settle_offline_once(cx);
        self.sync_work_events();
        self.maintain_care(cx);
        self.start_online_clock(cx);
        self.start_release_discovery(cx);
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
        if desktop::has_desktop_pet(cx)
            && self.try_idle_talk(Instant::now(), desktop::pet_panel_open(cx))
        {
            cx.notify();
        }
        self.check_status_notifications(cx);
        self.ensure_travel_timer(cx);
        self.ensure_study_timer(cx);
        self.ensure_work_timer(cx);
        self.ensure_interest_timer(cx);
        self.ensure_auto_fish_timer(cx);
        self.ensure_pomodoro_state(cx);
        let tip = if self.pomodoro.active {
            let seconds = self.pomodoro.seconds_left();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floating_button_has_a_dead_zone_and_stays_inside_the_body() {
        let bounds = Bounds::new(point(px(2.), px(45.)), size(px(288.), px(475.)));
        let start = point(px(200.), px(245.));
        let mut top = BackToTop {
            offset: None,
            drag: Some(ButtonDrag {
                start,
                offset: point(px(180.), px(180.)),
                moved: false,
            }),
        };
        top.move_to(start + point(px(2.), px(2.)), bounds);
        assert_eq!(top.offset, None);
        top.move_to(start + point(px(4.), px(0.)), bounds);
        assert_eq!(top.offset, Some(point(px(184.), px(180.))));
        top.move_to(point(px(-100.), px(900.)), bounds);
        assert_eq!(top.offset, Some(point(px(8.), px(437.))));
        top.move_to(start, bounds);
        assert!(top.drag.unwrap().moved);
    }

    #[test]
    fn shop_back_respects_the_wardrobe_entry_point() {
        let mut panel = PiggyPanel::new();
        panel.wardrobe_tab = 1;
        for from_wardrobe in [true, false] {
            panel.route = Route::App(AppKey::Shop);
            panel.wardrobe_shop_return = from_wardrobe;
            panel.wardrobe_shop_open = true;
            panel.wardrobe_shop_page = 2;
            assert!(panel.back_one_level());
            assert_eq!(
                panel.route,
                if from_wardrobe {
                    Route::App(AppKey::Skins)
                } else {
                    Route::Home
                }
            );
            assert!(!panel.wardrobe_shop_open && !panel.wardrobe_shop_return);
            assert_eq!(panel.wardrobe_tab, 1);
        }
    }

    #[test]
    fn paging_or_switching_sibling_tabs_keeps_the_window_and_entry_scope() {
        let mut panel = PiggyPanel::new();
        panel.view.hatched = true;
        for scale in [100, 115, 125, 150] {
            panel.view.panel_scale = scale;
            for route in [
                Route::Home,
                Route::App(AppKey::Skins),
                Route::App(AppKey::Shop),
            ] {
                panel.route = route;
                panel.update_panel_transition();
                let size = panel.panel_size();
                let generation = panel.panel_transition.0;
                for tab in [0, 2, 1, 0] {
                    panel.wardrobe_tab = tab;
                    panel.wardrobe_shop_open = tab != 0;
                    panel.wardrobe_shop_page = tab;
                    panel.home_page = usize::from(tab != 0);
                    for page in [0, 1, 0] {
                        panel.wardrobe_page = page;
                        panel.wardrobe_shop_pager = page;
                        // Handlers may request size before the next render.
                        assert_eq!(panel.panel_size(), size);
                        panel.update_panel_transition();
                        assert_eq!(panel.panel_transition.0, generation);
                        assert_eq!(panel.panel_size(), size);
                    }
                }
            }
        }
    }

    #[test]
    fn switching_settings_categories_resets_scroll_and_old_measurements() {
        let mut panel = PiggyPanel::new();
        panel.route = Route::App(AppKey::Settings);
        panel.settings_section = Some(SettingsSection::Appearance);
        panel.update_panel_transition();
        panel.panel_scroll.set_offset(point(px(0.), px(-100.)));
        panel.measured_height = Some(520.);
        panel.update_panel_transition();
        assert_eq!(panel.panel_scroll.offset().y, px(-100.));
        panel.settings_section = Some(SettingsSection::Notifications);
        panel.update_panel_transition();
        assert_eq!(panel.panel_scroll.offset().y, px(0.));
        assert_eq!(panel.measured_height, None);
    }
}
