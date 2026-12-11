use crate::*;
use gpui::prelude::*;
use gpui::{Animation, AnimationExt, MouseButton};

impl PiggyPanel {
    pub(crate) fn render_home(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if !self.view.hatched {
            return self.render_box_home(cx);
        }
        if !self.fish_sale_undo.is_empty() {
            self.ensure_undo_timer(cx);
        }
        let mut grid = tile_grid();
        let page = self.home_page.min(self.home_pages().saturating_sub(1));
        for app in self
            .home_apps()
            .skip(page * HOME_PAGE_SIZE)
            .take(HOME_PAGE_SIZE)
        {
            grid = grid.child(
                piggy_ui::components::tile_with_pulsing_badge(
                    app.key(),
                    app.emoji(),
                    app.label(),
                    app.color(),
                    self.home_tile_badge(app),
                    f32::from(self.view.anim_intensity) / 100.,
                    self.home_hovered == Some(app),
                )
                .id(gpui::SharedString::from(format!("home-tile-{}", app.key())))
                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                    let previous = this.home_hovered;
                    if *hovered {
                        this.home_hovered = Some(app);
                    } else if previous == Some(app) {
                        this.home_hovered = None;
                    }
                    if previous != this.home_hovered {
                        cx.notify();
                    }
                }))
                .on_click(cx.listener(move |this, _, window, cx| {
                    if this.home_drag_moved {
                        this.home_drag_moved = false;
                        return;
                    }
                    this.play_sound(sound::Effect::Click);
                    this.home_hovered = None;
                    this.route = Route::App(app);
                    this.notice = None;
                    match app {
                        AppKey::Bag => {
                            this.bag_back = Route::Home;
                            this.bag_shelf = BagShelf::Overview;
                            this.bag_confirm = None;
                            this.bag_souvenir = None;
                        }
                        AppKey::Shop => {
                            this.shop_shelf = None;
                            this.shop_ext = None;
                            this.shop_pick = None;
                        }
                        AppKey::Study => this.study_stage = None,
                        AppKey::Work => {
                            this.work_trait = None;
                            this.work_pick = None;
                        }
                        AppKey::Dex => {
                            this.dex_section = None;
                            this.dex_detail = None;
                        }
                        _ => {}
                    }
                    this.resize_panel(window, cx);
                    cx.notify();
                })),
            );
        }

        let mut dots = div()
            .flex()
            .justify_center()
            .gap(px(8.))
            .mt(px(9.))
            .mb(px(2.));
        for dot_page in 0..self.home_pages() {
            let active = dot_page == page;
            dots = dots.child(
                div()
                    .id(("home-dot", dot_page))
                    .size(px(9.))
                    .rounded(px(5.))
                    .border(px(1.5))
                    .border_color(rgb(theme::PRIMARY))
                    .bg(if active {
                        gpui::Hsla::from(rgb(theme::PRIMARY))
                    } else {
                        gpui::transparent_black()
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.play_sound(sound::Effect::Click);
                        this.home_page = dot_page;
                        cx.notify();
                    })),
            );
        }

        let sex = if self
            .save
            .as_ref()
            .is_some_and(|save| piggy_core::life::resident_sex(save) == "male")
        {
            "♂"
        } else {
            "♀"
        };
        panel_content()
            .child(
                section_title(
                    format!(
                        "{} {sex} Lv.{}",
                        self.view.name,
                        level_progress(self.view.xp).level
                    ),
                    Some(format!("🪙 {}", self.view.coins).into()),
                )
                .flex_none(),
            )
            .child(
                div()
                    .on_scroll_wheel(cx.listener(|this, event: &gpui::ScrollWheelEvent, _, cx| {
                        let delta = f32::from(event.delta.pixel_delta(gpui::px(20.)).y);
                        if delta.abs() < 4.0 {
                            return;
                        }
                        this.step_home_page(if delta < 0.0 { 1 } else { -1 }, cx);
                        cx.stop_propagation();
                    }))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, event: &gpui::MouseDownEvent, _, _| {
                            this.home_drag_start = Some(f32::from(event.position.x));
                            this.home_drag_moved = false;
                        }),
                    )
                    .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                        let Some(start) = this.home_drag_start else {
                            return;
                        };
                        let dx = f32::from(event.position.x) - start;
                        let threshold = 40.;
                        if dx.abs() > threshold {
                            this.home_drag_start = None;
                            this.home_drag_moved = true;
                            this.step_home_page(if dx < 0.0 { 1 } else { -1 }, cx);
                        }
                    }))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, _, _, _| {
                            this.home_drag_start = None;
                        }),
                    )
                    .child(grid),
            )
            .child(dots)
            .child(self.version_row(cx))
            .into_any_element()
    }
}

impl PiggyPanel {
    pub(crate) fn home_apps(&self) -> impl Iterator<Item = AppKey> + '_ {
        AppKey::ALL
            .into_iter()
            .filter(|app| {
                let key = match app {
                    AppKey::Pomodoro => "pomodoro",
                    AppKey::Fishing => "fishing",
                    _ => return true,
                };
                self.view
                    .ext_catalog
                    .iter()
                    .find(|ext| ext.key == key)
                    .is_none_or(|ext| ext.installed && ext.enabled)
            })
            .chain(self.dev.enabled.then_some(AppKey::Dev))
    }

    pub(crate) fn home_tile_badge(&self, app: AppKey) -> Option<&'static str> {
        if app == AppKey::Status {
            if self.view.dead {
                Some("🪦")
            } else if self.view.illness.is_some() {
                Some("🤒")
            } else if self.view.activity.is_some()
                || self.view.study_activity.is_some()
                || self.view.work_activity.is_some()
                || self.view.interest_activity.is_some()
            {
                Some("🚪")
            } else {
                None
            }
        } else if app == AppKey::Settings && self.update_badge() {
            Some(if self.dev.fake_update { "🔴" } else { "!" })
        } else if app == AppKey::Online {
            use piggy_room_client::client::ConnectionState;
            match self.online.state() {
                ConnectionState::Reconnecting => Some("重连"),
                ConnectionState::Joined => {
                    let room = self.online.client.as_ref()?.room()?;
                    match room
                        .players
                        .iter()
                        .filter(|player| player.connected)
                        .count()
                    {
                        0 => None,
                        1 => Some("1人"),
                        2 => Some("2人"),
                        3 => Some("3人"),
                        _ => Some("4人"),
                    }
                }
                _ => None,
            }
        } else {
            None
        }
    }

    pub(crate) fn home_page_step(&mut self, delta: isize) -> bool {
        let pages = self.home_pages();
        if pages <= 1 {
            return false;
        }
        let next = (self.home_page as isize + delta).clamp(0, pages as isize - 1);
        let changed = next as usize != self.home_page;
        self.home_page = next as usize;
        changed
    }

    fn step_home_page(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.home_page_step(delta) {
            cx.notify();
        }
    }

    fn version_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let version = format!("v{}", piggy_core::VERSION);
        div()
            .id("home-version")
            .w_full()
            .flex_none()
            .mt(px(4.))
            .text_center()
            .text_size(px(10.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(theme::TEXT_2))
            .child(
                self.dev_version_hint()
                    .map_or_else(|| version.clone(), |hint| format!("{version} · {hint}")),
            )
            .on_click(cx.listener(|this, _, window, cx| this.tap_dev_version(window, cx)))
    }

    fn render_box_home(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let reply = self.box_reply().map(str::to_owned);
        let intensity = f32::from(self.view.anim_intensity) / 100.;
        let poke = self.box_pokes;
        let art = crate::desktop_pet::paper_box(88.).with_animation(
            "box-breathe",
            Animation::new(Duration::from_secs_f32(3.)).repeat(),
            move |element, phase| {
                element
                    .relative()
                    .top(px((phase * std::f32::consts::TAU).sin() * 1.5 * intensity))
            },
        );
        panel_content()
            .items_center()
            .gap(px(4.))
            .child(div().h(px(21.)).when_some(reply, |line, reply| {
                line.px(px(8.))
                    .rounded_full()
                    .bg(rgb(theme::BG_INPUT))
                    .border_1()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .flex()
                    .items_center()
                    .text_size(px(11.))
                    .child(reply)
            }))
            .child(
                div()
                    .id("box-art")
                    .cursor_pointer()
                    .child(div().child(art).with_animation(
                        ("box-shake", usize::from(poke)),
                        Animation::new(Duration::from_millis(480)),
                        move |element, phase| {
                            let dx = (phase * 29.).sin()
                                * (1. - phase)
                                * f32::from(poke)
                                * 4.
                                * intensity;
                            element.relative().left(px(dx))
                        },
                    ))
                    .on_click(cx.listener(|this, _, window, cx| this.poke_from_panel(window, cx))),
            )
            .child(
                mini_button("box-poke", self.box_prompt(), false)
                    .on_click(cx.listener(|this, _, window, cx| this.poke_from_panel(window, cx))),
            )
            .when(self.dev.enabled, |home| {
                home.child(
                    mini_button("box-dev", "🔧 调试", false).on_click(
                        cx.listener(|this, _, window, cx| this.tap_dev_version(window, cx)),
                    ),
                )
            })
            .child(self.version_row(cx))
            .into_any_element()
    }
}
