use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_home(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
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
                tile(app.key(), app.emoji(), app.label(), app.color())
                    .id(gpui::SharedString::from(format!("home-tile-{}", app.key())))
                    .on_click(cx.listener(move |this, _, window, cx| {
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
                            .child(self.avatar_inner(20.)),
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
            .child(grid)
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
    }
}
