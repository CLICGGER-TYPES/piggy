//! M1 panel: the cream card, the home tile grid, the shared app header, and
//! the status page. Remaining app bodies are placeholders until their M1 commit.

use std::borrow::Cow;
use std::path::PathBuf;

use gpui::{
    App, Application, Bounds, Context, FontWeight, Render, Window, WindowBackgroundAppearance,
    WindowBounds, WindowDecorations, WindowOptions, div, point, prelude::*, px, rgb, size,
};
use piggy_core::growth::level_progress;
use piggy_core::save::{NativeSave, SaveStore};
use piggy_ui::components::{
    MeterColor, NoticeKind, action_area, app_header, button, empty_state, key_value_row,
    labelled_bar, notice, panel_content, panel_shell, section_title, tile, tile_grid,
};
use piggy_ui::theme::{self, TileColor};
use serde_json::Value;

const HOME_PAGE_SIZE: usize = 9;
/// Home content is three 72px rows plus title, dots, and version.
const HOME_HEIGHT: f32 = 334.0;
/// Old panel minimum height.
const APP_HEIGHT: f32 = 120.0;
/// Status page content height (five meters, traits, weight, sign-in, actions).
const STATUS_HEIGHT: f32 = 405.0;
const NOTICE_HEIGHT: f32 = 39.0;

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
    coins: i64,
    xp: i64,
    satiety: u8,
    happiness: u8,
    cleanliness: u8,
    health: u8,
    max_health: u8,
    intel: i32,
    charm: i32,
    strong: i32,
    weight_g: i32,
    sign_in_day: u8,
    sign_in_cycle: u8,
}

impl PanelView {
    /// Read the native save once at startup; fall back to demo data when the
    /// file is absent or unreadable. M1 never writes to the save.
    fn load() -> Self {
        let Some(root) = save_root() else {
            return Self::demo();
        };
        match SaveStore::new(root).read_native() {
            Ok(Some(save)) => Self::from_native(&save),
            Ok(None) => Self::demo(),
            Err(error) => {
                eprintln!("piggy save could not be read, using demo data: {error}");
                Self::demo()
            }
        }
    }

    fn from_native(save: &NativeSave) -> Self {
        let pig = &save.pig;
        let owner = &save.owner;
        let number = |value: &Value, key: &str| value.get(key).and_then(Value::as_i64).unwrap_or(0);
        let trait_value = |key: &str| {
            pig.get("traits")
                .and_then(|traits| traits.get(key))
                .and_then(Value::as_i64)
                .unwrap_or(0) as i32
        };
        let clamp_u8 = |value: i64| value.clamp(0, 255) as u8;
        // Old `daily.signIn.index` is zero-based; the panel shows 1..=7.
        let sign_in_index = owner
            .get("daily")
            .and_then(|daily| daily.get("signIn"))
            .and_then(|sign_in| sign_in.get("index"))
            .and_then(Value::as_i64)
            .unwrap_or(0)
            .max(0);

        Self {
            name: pig
                .get("name")
                .and_then(Value::as_str)
                .filter(|name| !name.trim().is_empty())
                .unwrap_or("猪猪")
                .to_string(),
            coins: number(owner, "coins"),
            xp: number(pig, "xp"),
            satiety: clamp_u8(number(pig, "satiety")),
            happiness: clamp_u8(number(pig, "happiness")),
            cleanliness: clamp_u8(number(pig, "cleanliness")),
            health: clamp_u8(number(pig, "health")),
            max_health: 5,
            intel: trait_value("intel"),
            charm: trait_value("charm"),
            strong: trait_value("strong"),
            weight_g: number(pig, "weightG").clamp(0, i64::from(i32::MAX)) as i32,
            sign_in_day: (sign_in_index % 7 + 1) as u8,
            sign_in_cycle: 7,
        }
    }

    /// Temporary demo values when no native save exists yet.
    fn demo() -> Self {
        Self {
            name: "猪猪".to_string(),
            coins: 500,
            xp: 180,
            satiety: 70,
            happiness: 70,
            cleanliness: 90,
            health: 5,
            max_health: 5,
            intel: 0,
            charm: 0,
            strong: 0,
            weight_g: 1200,
            sign_in_day: 1,
            sign_in_cycle: 7,
        }
    }
}

struct PiggyPanel {
    route: Route,
    home_page: usize,
    view: PanelView,
    notice: Option<&'static str>,
}

impl PiggyPanel {
    fn new() -> Self {
        Self {
            route: Route::Home,
            home_page: 0,
            view: PanelView::load(),
            notice: None,
        }
    }

    fn height_for(&self) -> f32 {
        match self.route {
            Route::Home => HOME_HEIGHT,
            Route::App(AppKey::Status) => {
                STATUS_HEIGHT
                    + if self.notice.is_some() {
                        NOTICE_HEIGHT
                    } else {
                        0.
                    }
            }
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
                        this.notice = None;
                        window.resize(size(px(theme::PANEL_WIDTH), px(this.height_for())));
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
                format!(
                    "{} Lv.{}",
                    self.view.name,
                    level_progress(self.view.xp).level
                ),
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

    fn render_status(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let progress = level_progress(self.view.xp);
        let (title, emoji) = piggy_core::growth::title_for(progress.level);
        let level_label = format!("⭐ Lv.{} {} {}", progress.level, emoji, title);
        let level_value = if progress.maxed {
            "满级".to_string()
        } else {
            format!("还差 {} 成长", progress.to_next)
        };

        let on_back = cx.listener(|this, _, window, cx| {
            this.route = Route::Home;
            this.notice = None;
            window.resize(size(px(theme::PANEL_WIDTH), px(this.height_for())));
            cx.notify();
        });

        let mut content = panel_content();
        if let Some(message) = self.notice {
            content = content.child(notice(NoticeKind::Info, None::<String>, message));
        }

        let mut actions = action_area();
        for (action, icon, label) in [
            ("feed", "🍎", "喂食"),
            ("bathe", "🛁", "洗澡"),
            ("play", "🎾", "玩耍"),
            ("pet", "❤️", "摸摸"),
        ] {
            actions = actions.child(
                button(
                    gpui::SharedString::from(format!("care-{action}")),
                    icon,
                    label,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.notice = Some(match action {
                        "feed" => "M1.2 先做布局：喂食会跳到背包食物货架。",
                        "bathe" => "M1.2 先做布局：洗澡会跳到背包洗浴货架。",
                        "play" => "M1.2 先做布局：玩耍会跳到背包玩具货架。",
                        _ => "M1.2 先做布局：摸摸会在互动接好后生效。",
                    });
                    window.resize(size(px(theme::PANEL_WIDTH), px(this.height_for())));
                    cx.notify();
                })),
            );
        }

        content
            .child(app_header(
                "📋",
                "状态",
                Some(format!("🪙 {}", self.view.coins).into()),
                on_back,
            ))
            .child(labelled_bar(
                level_label,
                level_value,
                f32::from(progress.percent),
                MeterColor::Warning,
            ))
            .child(labelled_bar(
                "🍚 饱食",
                format!("{}%", self.view.satiety),
                f32::from(self.view.satiety),
                MeterColor::Warning,
            ))
            .child(labelled_bar(
                "❤️ 心情",
                format!("{}%", self.view.happiness),
                f32::from(self.view.happiness),
                MeterColor::Mood,
            ))
            .child(labelled_bar(
                "🫧 清洁",
                format!("{}%", self.view.cleanliness),
                f32::from(self.view.cleanliness),
                MeterColor::Clean,
            ))
            .child(labelled_bar(
                "💚 健康",
                format!("{}/{}", self.view.health, self.view.max_health),
                f32::from(self.view.health) * 100. / f32::from(self.view.max_health),
                MeterColor::Health,
            ))
            .child(
                div()
                    .flex()
                    .gap(px(10.))
                    .mt(px(8.))
                    .mb(px(3.))
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child(format!("🧠 智力 {}", self.view.intel))
                    .child(format!("✨ 魅力 {}", self.view.charm))
                    .child(format!("💪 武力 {}", self.view.strong)),
            )
            .child(key_value_row(
                "⚖️ 体重",
                format!("{:.1} kg", f64::from(self.view.weight_g) / 1000.),
            ))
            .child(key_value_row(
                "📅 签到",
                format!(
                    "第 {}/{} 天 · 今天还没签",
                    self.view.sign_in_day, self.view.sign_in_cycle
                ),
            ))
            .child(actions)
    }

    fn render_app(&mut self, app: AppKey, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.route = Route::Home;
            this.notice = None;
            window.resize(size(px(theme::PANEL_WIDTH), px(this.height_for())));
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
            Route::App(AppKey::Status) => self.render_status(cx).into_any_element(),
            Route::App(app) => self.render_app(app, cx).into_any_element(),
        };
        panel_shell().child(content)
    }
}

/// Per-profile data directory. `PIGGY_SAVE_DIR` overrides it for probes.
fn save_root() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("PIGGY_SAVE_DIR") {
        return Some(PathBuf::from(dir));
    }
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME") {
        return Some(PathBuf::from(dir).join("piggy"));
    }
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share/piggy"))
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
            size(px(theme::PANEL_WIDTH), px(HOME_HEIGHT)),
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

    #[test]
    fn native_save_maps_to_panel_view() {
        let save = piggy_core::save::import_legacy(
            r#"{"version":15,"name":"团子","coins":1234,"xp":5000,"satiety":50,"happiness":60,"cleanliness":70,"health":4,"traits":{"intel":3,"charm":2,"strong":1},"weightG":2400,"daily":{"signIn":{"index":3}}}"#
                .as_bytes(),
        )
        .unwrap();
        let view = PanelView::from_native(&save);
        assert_eq!(view.name, "团子");
        assert_eq!(view.coins, 1234);
        assert_eq!(view.xp, 5000);
        assert_eq!(view.satiety, 50);
        assert_eq!(view.happiness, 60);
        assert_eq!(view.cleanliness, 70);
        assert_eq!(view.health, 4);
        assert_eq!(view.intel, 3);
        assert_eq!(view.charm, 2);
        assert_eq!(view.strong, 1);
        assert_eq!(view.weight_g, 2400);
        assert_eq!(view.sign_in_day, 4);
        assert_eq!(view.sign_in_cycle, 7);
    }

    #[test]
    fn status_height_grows_only_when_a_notice_is_shown() {
        let mut panel = PiggyPanel::new();
        panel.route = Route::App(AppKey::Status);
        assert_eq!(panel.height_for(), STATUS_HEIGHT);
        panel.notice = Some("x");
        assert_eq!(panel.height_for(), STATUS_HEIGHT + NOTICE_HEIGHT);
    }
}
