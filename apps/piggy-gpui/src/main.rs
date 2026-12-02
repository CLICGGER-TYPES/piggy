//! M1 panel skeleton: the 292×520 cream card, the home tile grid, and the
//! per-app header. App bodies are placeholders until their M1 commit.

use std::borrow::Cow;

use gpui::{
    App, Application, Bounds, Context, FontWeight, Render, Window, WindowBackgroundAppearance,
    WindowBounds, WindowDecorations, WindowOptions, div, point, prelude::*, px, rgb, size,
};
use piggy_ui::components::{
    app_header, empty_state, panel_content, panel_shell, section_title, tile, tile_grid,
};
use piggy_ui::theme::{self, TileColor};

const HOME_PAGE_SIZE: usize = 9;
/// Home content is three 72px rows plus title, dots, and version.
const HOME_HEIGHT: f32 = 337.0;
/// Old panel minimum height.
const APP_HEIGHT: f32 = 120.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Route {
    Home,
    App(AppKey),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppKey {
    Status,
    Card,
    Dex,
    Skins,
    Study,
    Work,
    Shop,
    Travel,
    Bag,
    Pomodoro,
    Fishing,
    Extensions,
    Settings,
}

impl AppKey {
    /// Old home order; settings stays last.
    const ALL: [Self; 13] = [
        Self::Status,
        Self::Card,
        Self::Dex,
        Self::Skins,
        Self::Study,
        Self::Work,
        Self::Shop,
        Self::Travel,
        Self::Bag,
        Self::Pomodoro,
        Self::Fishing,
        Self::Extensions,
        Self::Settings,
    ];

    fn key(self) -> &'static str {
        match self {
            Self::Status => "status",
            Self::Card => "card",
            Self::Dex => "dex",
            Self::Skins => "skins",
            Self::Study => "study",
            Self::Work => "work",
            Self::Shop => "shop",
            Self::Travel => "travel",
            Self::Bag => "bag",
            Self::Pomodoro => "pomodoro",
            Self::Fishing => "fishing",
            Self::Extensions => "extensions",
            Self::Settings => "settings",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Status => "状态",
            Self::Card => "居民卡",
            Self::Dex => "图鉴",
            Self::Skins => "换肤",
            Self::Study => "学习",
            Self::Work => "打工",
            Self::Shop => "商店",
            Self::Travel => "旅行",
            Self::Bag => "背包",
            Self::Pomodoro => "番茄钟",
            Self::Fishing => "钓鱼",
            Self::Extensions => "扩展",
            Self::Settings => "设置",
        }
    }

    fn emoji(self) -> &'static str {
        match self {
            Self::Status => "📋",
            Self::Card => "🪪",
            Self::Dex => "📖",
            Self::Skins => "🎨",
            Self::Study => "📚",
            Self::Work => "💼",
            Self::Shop => "🛒",
            Self::Travel => "🧳",
            Self::Bag => "🎒",
            Self::Pomodoro => "🍅",
            Self::Fishing => "🎣",
            Self::Extensions => "🧩",
            Self::Settings => "⚙️",
        }
    }

    fn color(self) -> TileColor {
        match self {
            Self::Status => TileColor::Green,
            Self::Card => TileColor::Pink,
            Self::Dex | Self::Skins => TileColor::Purple,
            Self::Study => TileColor::Yellow,
            Self::Work => TileColor::Orange,
            Self::Shop => TileColor::Red,
            Self::Travel | Self::Fishing | Self::Extensions => TileColor::Blue,
            Self::Bag => TileColor::Teal,
            Self::Pomodoro => TileColor::Red,
            Self::Settings => TileColor::Peach,
        }
    }
}

#[derive(Debug, Clone)]
struct PanelView {
    name: String,
    level: u32,
    coins: i64,
}

impl PanelView {
    /// Temporary demo values until M1 wires `SaveStore` into the panel.
    fn demo() -> Self {
        Self {
            name: "猪猪".to_string(),
            level: 1,
            coins: 500,
        }
    }
}

struct PiggyPanel {
    route: Route,
    home_page: usize,
    view: PanelView,
}

impl PiggyPanel {
    fn new() -> Self {
        Self {
            route: Route::Home,
            home_page: 0,
            view: PanelView::demo(),
        }
    }

    fn height_for(route: Route) -> f32 {
        match route {
            Route::Home => HOME_HEIGHT,
            Route::App(_) => APP_HEIGHT,
        }
    }

    fn home_pages(&self) -> usize {
        AppKey::ALL.len().div_ceil(HOME_PAGE_SIZE)
    }

    fn render_home(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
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
                        window.resize(size(
                            px(theme::PANEL_WIDTH),
                            px(PiggyPanel::height_for(this.route)),
                        ));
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

        panel_content()
            .child(section_title(
                format!("{} Lv.{}", self.view.name, self.view.level),
                Some(format!("🪙 {}", self.view.coins).into()),
            ))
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

    fn render_app(&mut self, app: AppKey, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.route = Route::Home;
            window.resize(size(
                px(theme::PANEL_WIDTH),
                px(PiggyPanel::height_for(this.route)),
            ));
            cx.notify();
        });

        panel_content()
            .child(app_header(
                app.emoji(),
                app.label(),
                Some("M1 骨架".into()),
                on_back,
            ))
            .child(section_title(app.label(), Some("迁移中".into())))
            .child(empty_state(format!(
                "「{}」面板将在 M1 后续提交里补齐。",
                app.label()
            )))
    }
}

impl Render for PiggyPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = match self.route {
            Route::Home => self.render_home(cx).into_any_element(),
            Route::App(app) => self.render_app(app, cx).into_any_element(),
        };
        panel_shell().child(content)
    }
}

fn main() {
    let x = std::env::var("PIGGY_X")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(100.0);
    let y = std::env::var("PIGGY_Y")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(100.0);

    Application::new().run(move |cx: &mut App| {
        // Emoji are the icon set; bundle the font so a clean Linux box and
        // the AppImage do not depend on Noto Color Emoji being installed.
        if let Err(error) = cx
            .text_system()
            .add_fonts(vec![Cow::Borrowed(
                include_bytes!("../assets/NotoColorEmoji.ttf") as &[u8],
            )])
        {
            eprintln!("failed to load bundled emoji font: {error}");
        }
        let bounds = Bounds::new(
            point(px(x), px(y)),
            size(
                px(theme::PANEL_WIDTH),
                px(PiggyPanel::height_for(Route::Home)),
            ),
        );
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                focus: true,
                show: true,
                is_movable: true,
                is_resizable: false,
                window_background: WindowBackgroundAppearance::Transparent,
                window_decorations: Some(WindowDecorations::Client),
                app_id: Some("piggy-panel".into()),
                ..Default::default()
            },
            |window, cx| {
                window.request_decorations(WindowDecorations::Client);
                cx.new(|_| PiggyPanel::new())
            },
        )
        .expect("open piggy panel window");
        cx.activate(true);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_has_two_pages_of_nine() {
        let panel = PiggyPanel::new();
        assert_eq!(panel.home_pages(), 2);
        assert_eq!(AppKey::ALL.len(), 13);
    }

    #[test]
    fn every_app_has_non_empty_identity() {
        for app in AppKey::ALL {
            assert!(!app.key().is_empty());
            assert!(!app.label().is_empty());
            assert!(!app.emoji().is_empty());
        }
    }
}
