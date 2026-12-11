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
        for app in AppKey::ALL
            .iter()
            .skip(page * HOME_PAGE_SIZE)
            .take(HOME_PAGE_SIZE)
        {
            let app = *app;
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
                        AppKey::Skins => this.skin_guide = false,
                        _ => {}
                    }
                    window.resize(size(px(this.panel_width()), px(this.height_for())));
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

        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(24.))
                            .rounded(px(7.))
                            .bg(rgb(theme::BG_INPUT))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(self.pig_portrait(24.)),
                            ),
                    )
                    .child(div().flex_1().min_w_0().child(section_title(
                        format!(
                            "{} Lv.{}",
                            self.view.name,
                            level_progress(self.view.xp).level
                        ),
                        Some(format!("🪙 {}", self.view.coins).into()),
                    ))),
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
            .child(
                div()
                    .mt(px(8.))
                    .text_center()
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child(format!("v{}", piggy_core::VERSION)),
            )
            .into_any_element()
    }
}

impl PiggyPanel {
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
        } else if app == AppKey::Settings && self.update_manifest.is_some() {
            Some("!")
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
            .when_some(self.notice.clone(), |content, message| {
                content.child(notice(NoticeKind::Info, None::<String>, message))
            })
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
            .into_any_element()
    }
}
