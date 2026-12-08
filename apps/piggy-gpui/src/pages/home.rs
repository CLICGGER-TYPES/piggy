use crate::*;
use gpui::MouseButton;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_home(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if !self.view.hatched {
            return self.render_box_home(cx);
        }
        if !self.fish_sale_undo.is_empty() {
            self.ensure_undo_timer(cx);
        }
        if !self.scene_ping_watcher_started {
            self.start_scene_ping_watcher(cx);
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
                tile(
                    app.key(),
                    app.emoji(),
                    self.home_tile_label(app),
                    app.color(),
                )
                .id(gpui::SharedString::from(format!("home-tile-{}", app.key())))
                .on_click(cx.listener(move |this, _, window, cx| {
                    if this.home_drag_moved {
                        this.home_drag_moved = false;
                        return;
                    }
                    this.route = Route::App(app);
                    this.notice = None;
                    if app == AppKey::Bag {
                        this.bag_back = Route::Home;
                        this.bag_shelf = BagShelf::Food;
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
                                    .child(self.avatar_inner(20.)),
                            ),
                    )
                    .child(section_title(
                        format!(
                            "{} Lv.{}",
                            self.view.name,
                            level_progress(self.view.xp).level
                        ),
                        Some(format!("🪙 {}", self.view.coins).into()),
                    )),
            )
            .child(self.dialogue_bubble(cx))
            .child(self.dialogue_input_row(cx))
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
                        let threshold = 40.0 * (f32::from(this.view.anim_intensity) / 100.0);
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
    pub(crate) fn home_tile_label(&self, app: AppKey) -> String {
        let mut label = app.label().to_string();
        if app == AppKey::Status {
            if self.view.dead {
                label = format!("🪦 {label}");
            } else if self.view.illness.is_some() {
                label = format!("🤒 {label}");
            } else if self.view.activity.is_some()
                || self.view.study_activity.is_some()
                || self.view.work_activity.is_some()
                || self.view.interest_activity.is_some()
            {
                label = format!("🚪 {label}");
            }
        } else if app == AppKey::Settings && self.update_manifest.is_some() {
            label = format!("🔴 {label}");
        }
        label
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
        let mut content = panel_content();
        content =
            content
                .child(app_header(
                    "📦",
                    "纸盒",
                    None,
                    cx.listener(|this, _, _, cx| {
                        this.notice = None;
                        cx.notify();
                    }),
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(8.))
                        .py(px(28.))
                        .child(div().text_size(px(54.)).child("📦"))
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight(700.))
                                .text_color(rgb(theme::TEXT))
                                .child("纸盒里传来窸窸窣窣的声音…"),
                        )
                        .child(button("box-hatch", "🐷", "拆开纸盒").on_click(
                            cx.listener(|this, _, window, cx| this.apply_hatch(window, cx)),
                        )),
                );
        content.into_any_element()
    }
}
