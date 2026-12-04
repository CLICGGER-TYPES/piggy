//! M1 panel: the cream card, the home tile grid, the shared app header, and
//! the status page. Remaining app bodies are placeholders until their M1 commit.

use std::borrow::Cow;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, TryRecvError};
use std::time::{Duration, Instant};

mod app;
mod notify;
mod pages;
mod sound;

use chrono::{Datelike, Local, TimeZone};
use gpui::{
    AnyElement, App, Application, Bounds, Context, Div, Entity, Focusable, FontWeight, KeyBinding,
    Timer, Window, WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowOptions, div,
    point, prelude::*, px, rgb, size,
};
use piggy_core::dex_catalog::{DexEntry, FISH, FORMS, SKINS};
use piggy_core::dialogue::{line_for, mood_for, reply_to};
use piggy_core::extensions::EXTENSIONS;
use piggy_core::fishing::{
    FISH_BAG_CAP, RODS, SPOTS, award_manual_fish, bait_boost, buy_bait, buy_rod, buy_spot,
    catch_auto_fish, feed_fish, fish_entry_measure, fish_escape_chance, fish_feed_gain,
    fish_fight_params, fishing_roll, owned_rods, owned_spots, pick_fish_with_boost, select_bait,
    sell_fish, sell_fish_selected, switch_rod, switch_spot,
};
use piggy_core::growth::level_progress;
use piggy_core::interests::{CERTIFICATE_AFTER, INTERESTS, Interest, InterestActivity};
use piggy_core::items::{ITEMS, ItemKind, item_by_key};
use piggy_core::jobs::{JOBS, Job, WorkActivity, trait_label as job_trait_label};
use piggy_core::offline::{OfflineReport, settle_due_activity, settle_offline};
use piggy_core::profile::{
    Personality, Zodiac, personality_by_key, stage_label, valid_birthday, zodiac_for,
};
use piggy_core::save::{NativeSave, SaveStore};
use piggy_core::school::{SUBJECTS, StudyActivity, Subject, stage_for_next_lesson, trait_label};
use piggy_core::travel::{
    TRIPS, TripActivity, best_rarity, pick_souvenir, souvenir_by_key, trip_by_key,
};
use piggy_ui::components::text_field::{
    Backspace, Copy, Cut, Delete, End, Home, Left, Paste, Right, SelectAll, SelectLeft, SelectRight,
};
use piggy_ui::components::{
    MeterColor, NoticeKind, TextField, action_area, app_header, button, empty_state, filter_chip,
    key_value_row, labelled_bar, mini_button, notice, panel_content, panel_shell_width,
    section_title, segment_button, segmented_control, switch, tile, tile_grid,
};
use piggy_ui::theme::{self, TileColor};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const HOME_PAGE_SIZE: usize = 9;
/// Home content is three 72px rows plus title, dots, and version.
const HOME_HEIGHT: f32 = 334.0;
/// Old panel minimum height.
const APP_HEIGHT: f32 = 120.0;
/// Status page content height (five meters, traits, weight, sign-in, actions).
const STATUS_HEIGHT: f32 = 405.0;
const NOTICE_HEIGHT: f32 = 39.0;
/// Resident card height (header, 5 fields, footer).
const CARD_HEIGHT: f32 = 372.0;
/// Bag base height for one row of items (header, chips, grid row).
const BAG_BASE_HEIGHT: f32 = 168.0;
const STATS_HEIGHT: f32 = 700.0;
/// Study page height for nine subject rows.
const STUDY_HEIGHT: f32 = 470.0;
const INTERESTS_HEIGHT: f32 = 560.0;
/// Work page height with a scrolling job list.
const WORK_HEIGHT: f32 = 500.0;
/// Pomodoro page height (hero, options, stats).
const POMODORO_HEIGHT: f32 = 420.0;
/// Rest after a finished pomodoro.
const POMODORO_BREAK_MINUTES: u32 = 5;
/// Travel page height with a scrolling destination list.
const TRAVEL_HEIGHT: f32 = 500.0;
/// Skins page height with a scrolling skin list.
const SKINS_HEIGHT: f32 = 500.0;
/// Fishing page height (spots + rods).
const FISHING_HEIGHT: f32 = 830.0;
const FISH_CONFIRM_HEIGHT: f32 = 78.0;
const FISH_ROWS_SHOWN: usize = 10;
const FISH_UNDO_MS: i64 = 30_000;
/// Extensions page height (installed + not installed).
const EXTENSIONS_HEIGHT: f32 = 360.0;
const BAG_ROW_HEIGHT: f32 = 81.0;
const BAG_CONFIRM_HEIGHT: f32 = 124.0;
const STATUS_HISTORY_HEIGHT: f32 = 112.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BagShelf {
    Food,
    Bath,
    Toy,
    Bait,
}

impl BagShelf {
    const ALL: [Self; 4] = [Self::Food, Self::Bath, Self::Toy, Self::Bait];

    fn kind(self) -> ItemKind {
        match self {
            Self::Food => ItemKind::Food,
            Self::Bath => ItemKind::Bath,
            Self::Toy => ItemKind::Toy,
            Self::Bait => ItemKind::Bait,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Food => "食物",
            Self::Bath => "洗浴",
            Self::Toy => "玩具",
            Self::Bait => "鱼饵",
        }
    }

    fn emoji(self) -> &'static str {
        match self {
            Self::Food => "🍎",
            Self::Bath => "🧼",
            Self::Toy => "🪀",
            Self::Bait => "🪱",
        }
    }

    fn color(self) -> TileColor {
        match self {
            Self::Food => TileColor::Pink,
            Self::Bath => TileColor::Teal,
            Self::Toy => TileColor::Yellow,
            Self::Bait => TileColor::Blue,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CardField {
    Name,
    Catchphrase,
    Motto,
}

impl CardField {
    fn label(self) -> &'static str {
        match self {
            Self::Name => "名字",
            Self::Catchphrase => "口头禅",
            Self::Motto => "签名",
        }
    }

    fn max_chars(self) -> usize {
        match self {
            Self::Name => 5,
            Self::Catchphrase => 6,
            Self::Motto => 24,
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Catchphrase => "catchphrase",
            Self::Motto => "motto",
        }
    }
}

struct CardEdit {
    field: CardField,
    input: Entity<TextField>,
}

#[allow(clippy::large_enum_variant)]
enum PendingChange {
    Card {
        field: CardField,
        text: String,
    },
    TimeScale(u8),
    OfflineFeed(bool),
    Sound(bool),
    PanelScale(u8),
    BubbleScale(u8),
    SceneScale(u8),
    FishBagCap(usize),
    WindowPosition {
        x: i32,
        y: i32,
    },
    Quiet(bool),
    NotifyEnabled(bool),
    NotifyQuiet(String),
    NotifyInterval(u64),
    Bag {
        satiety: u8,
        happiness: u8,
        cleanliness: u8,
        inventory: Vec<(String, i64)>,
    },
    Pet(u8),
    Purchase {
        coins: i64,
        inventory: Vec<(String, i64)>,
    },
    Extensions {
        values: Value,
        removed: Vec<String>,
    },
    Pomodoro {
        coins: i64,
        happiness: u8,
    },
    Skin(String),
    Onboarding {
        name: String,
        skin: String,
    },
    StudyStart {
        coins: i64,
        activity: Value,
    },
    WorkStart {
        activity: Value,
    },
    InterestStart {
        coins: i64,
        activity: Value,
    },
    AutoFish {
        on: bool,
        at: i64,
        every: i64,
    },
    AutoFishCatch {
        dex: Value,
        at: i64,
        fish_list: Value,
    },
    FishCatch {
        dex: Value,
        fish_list: Value,
    },
    FishAction {
        coins: i64,
        satiety: u8,
        happiness: u8,
        fish_list: Value,
    },
    BaitUsed {
        inventory: Vec<(String, i64)>,
    },
    Rod {
        level: u8,
        coins: i64,
        owned: Vec<u8>,
    },
    BaitSelect(String),
    Spot {
        key: String,
        coins: i64,
        owned: Vec<String>,
    },
    BaitBuy {
        coins: i64,
        inventory: Vec<(String, i64)>,
    },
    Travel {
        coins: i64,
        happiness: u8,
        satiety: u8,
        souvenirs: Value,
        dex: Value,
        activity: Option<Value>,
    },
    SellSouvenir {
        coins: i64,
        souvenirs: Value,
    },
    Offline {
        coins: i64,
        happiness: u8,
        satiety: u8,
        cleanliness: u8,
        lessons: Value,
        pig_interests: Value,
        auto_fish: bool,
        auto_fish_at: i64,
        auto_fish_every: i64,
        fish_list: Value,
        intel: i32,
        charm: i32,
        strong: i32,
        souvenirs: Value,
        dex: Value,
        activity: Option<Value>,
    },
}

struct PendingSave {
    candidate: NativeSave,
    change: PendingChange,
}

struct PomodoroState {
    active: bool,
    minutes: u32,
    ends_at: Option<Instant>,
    done_today: u32,
    generation: u64,
    settled: bool,
    break_ends_at: Option<Instant>,
    break_ends_at_ms: Option<i64>,
    day: String,
}

impl Default for PomodoroState {
    fn default() -> Self {
        Self {
            active: false,
            minutes: 25,
            ends_at: None,
            done_today: 0,
            generation: 0,
            settled: false,
            break_ends_at: None,
            break_ends_at_ms: None,
            day: current_day_key(now_ms()),
        }
    }
}

impl PomodoroState {
    /// Count a finished pomodoro exactly once. Returns false on repeat calls.
    fn mark_settled(&mut self) -> bool {
        if self.settled {
            return false;
        }
        self.settled = true;
        self.done_today += 1;
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShopShelf {
    Food,
    Bath,
    Toy,
    Bait,
    Medicine,
    Promotion,
}

impl ShopShelf {
    const ALL: [Self; 6] = [
        Self::Food,
        Self::Bath,
        Self::Toy,
        Self::Bait,
        Self::Medicine,
        Self::Promotion,
    ];

    fn kind(self) -> ItemKind {
        match self {
            Self::Food => ItemKind::Food,
            Self::Bath => ItemKind::Bath,
            Self::Toy => ItemKind::Toy,
            Self::Bait => ItemKind::Bait,
            Self::Medicine => ItemKind::Medicine,
            Self::Promotion => ItemKind::Promotion,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Food => "食物",
            Self::Bath => "洗浴",
            Self::Toy => "玩具",
            Self::Bait => "鱼饵",
            Self::Medicine => "药品",
            Self::Promotion => "晋升",
        }
    }

    fn emoji(self) -> &'static str {
        match self {
            Self::Food => "🍎",
            Self::Bath => "🧼",
            Self::Toy => "🪀",
            Self::Bait => "🪱",
            Self::Medicine => "💊",
            Self::Promotion => "👑",
        }
    }

    fn color(self) -> TileColor {
        match self {
            Self::Food => TileColor::Pink,
            Self::Bath => TileColor::Teal,
            Self::Toy => TileColor::Yellow,
            Self::Bait => TileColor::Blue,
            Self::Medicine => TileColor::Green,
            Self::Promotion => TileColor::Purple,
        }
    }
}

#[derive(Clone)]
struct ShopPick {
    key: String,
    quantity: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DexSection {
    Forms,
    Skins,
    Fish,
    Items,
    Souvenirs,
}

impl DexSection {
    const ALL: [Self; 5] = [
        Self::Forms,
        Self::Skins,
        Self::Fish,
        Self::Items,
        Self::Souvenirs,
    ];

    fn key(self) -> &'static str {
        match self {
            Self::Forms => "forms",
            Self::Skins => "skins",
            Self::Fish => "fish",
            Self::Items => "items",
            Self::Souvenirs => "souvenirs",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Forms => "形态",
            Self::Skins => "皮肤",
            Self::Fish => "鱼类",
            Self::Items => "道具",
            Self::Souvenirs => "纪念品",
        }
    }

    fn emoji(self) -> &'static str {
        match self {
            Self::Forms => "🐷",
            Self::Skins => "🎨",
            Self::Fish => "🐟",
            Self::Items => "🎒",
            Self::Souvenirs => "🧳",
        }
    }

    fn color(self) -> TileColor {
        match self {
            Self::Forms => TileColor::Pink,
            Self::Skins => TileColor::Purple,
            Self::Fish => TileColor::Blue,
            Self::Items => TileColor::Orange,
            Self::Souvenirs => TileColor::Teal,
        }
    }

    fn total(self, dex: &Value) -> usize {
        match self {
            Self::Forms => FORMS.len(),
            Self::Skins => SKINS.len(),
            Self::Fish => FISH.len(),
            Self::Items => ITEMS.len(),
            Self::Souvenirs => dex
                .get("souvenirs")
                .and_then(Value::as_object)
                .map(|map| map.len())
                .unwrap_or(0),
        }
    }
}

#[derive(Clone)]
struct DexDetail {
    section: DexSection,
    key: String,
}

#[derive(Debug, Clone)]
struct CustomSkin {
    key: String,
    label: String,
    emoji: String,
    description: String,
    author: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Route {
    Home,
    Onboarding,
    App(AppKey),
    Interests,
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
    Stats,
    Settings,
}

impl AppKey {
    /// Old home order; settings stays last.
    const ALL: [Self; 14] = [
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
        Self::Stats,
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
            Self::Stats => "stats",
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
            Self::Stats => "统计",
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
            Self::Stats => "📊",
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
            Self::Stats => TileColor::Blue,
            Self::Settings => TileColor::Peach,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StatsRange {
    Day,
    Week,
    Month,
}

impl StatsRange {
    fn label(self) -> &'static str {
        match self {
            Self::Day => "日",
            Self::Week => "周",
            Self::Month => "月",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Day => "近 7 天金币",
            Self::Week => "近 8 周金币",
            Self::Month => "近 6 月金币",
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
    personality: Option<&'static Personality>,
    birthday: Option<(u8, u8)>,
    zodiac: Option<&'static Zodiac>,
    catchphrase: String,
    motto: String,
    stage_label: &'static str,
    stage_emoji: &'static str,
    age_days: i64,
    certificates: i64,
    souvenirs: i64,
    graduations: i64,
    inventory: Vec<(String, i64)>,
    time_scale: u8,
    offline_feed: bool,
    sound_on: bool,
    panel_scale: u8,
    onboarding_done: bool,
    bubble_scale: u8,
    scene_scale: u8,
    window_x: i32,
    window_y: i32,
    quiet: bool,
    notify_enabled: bool,
    notify_quiet: String,
    notify_interval_secs: u64,
    dex: Value,
    lessons: Value,
    current_skin: String,
    custom_skins: Vec<CustomSkin>,
    fishing_spot: String,
    owned_spots: Vec<String>,
    fishing_rod: u8,
    fishing_bait: String,
    owned_rods: Vec<u8>,
    extensions: Value,
    extensions_removed: Vec<String>,
    interests: Value,
    souvenir_list: Value,
    activity: Option<TripActivity>,
    study_activity: Option<StudyActivity>,
    work_activity: Option<WorkActivity>,
    interest_activity: Option<InterestActivity>,
    pig_interests: Value,
    auto_fish: bool,
    auto_fish_at: i64,
    auto_fish_every: i64,
    fish_list: Value,
    fish_bag: i64,
    fish_bag_cap: usize,
}

impl PanelView {
    /// Read the native save once at startup; fall back to demo data when the
    /// file is absent or unreadable. M1 never writes to the save.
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
        let personality = pig
            .get("personality")
            .and_then(Value::as_str)
            .and_then(personality_by_key);
        let birthday = pig
            .get("birthday")
            .and_then(|birthday| {
                let month = u8::try_from(birthday.get("month")?.as_u64()?).ok()?;
                let day = u8::try_from(birthday.get("day")?.as_u64()?).ok()?;
                valid_birthday(month, day).then_some((month, day))
            })
            .or_else(|| birthday_from_born_at(number(pig, "bornAt")));
        let zodiac = birthday.map(|(month, day)| zodiac_for(month, day));
        let catchphrase = pig
            .get("catchphrase")
            .and_then(Value::as_str)
            .filter(|text| !text.trim().is_empty())
            .map(str::to_string)
            .or_else(|| personality.map(|personality| personality.catchphrase.to_string()))
            .unwrap_or_default();
        let motto = pig
            .get("motto")
            .and_then(Value::as_str)
            .filter(|text| !text.trim().is_empty())
            .map(str::to_string)
            .or_else(|| personality.map(|personality| personality.motto.to_string()))
            .unwrap_or_default();
        let (stage_label, stage_emoji) =
            stage_label(pig.get("stage").and_then(Value::as_str).unwrap_or("piglet"));
        let age_ms = pig.get("ageMs").and_then(Value::as_i64);
        let age_days = match age_ms {
            Some(age_ms) => (age_ms / 86_400_000).max(0),
            None => born_at_age_days(number(pig, "bornAt")),
        };
        let certificates = owner
            .get("interests")
            .and_then(Value::as_object)
            .map(|interests| {
                interests
                    .values()
                    .filter(|value| value.as_i64().unwrap_or(0) >= 5)
                    .count() as i64
            })
            .unwrap_or(0);
        let souvenirs = owner
            .get("souvenirs")
            .and_then(Value::as_array)
            .map(|souvenirs| souvenirs.len() as i64)
            .unwrap_or(0);
        let inventory = owner
            .get("inventory")
            .and_then(Value::as_object)
            .map(|inventory| {
                inventory
                    .iter()
                    .filter_map(|(key, value)| {
                        let count = value.as_i64().unwrap_or(0);
                        (count > 0).then(|| (key.clone(), count))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let time_scale = pig
            .get("timeScale")
            .and_then(Value::as_f64)
            .unwrap_or(1.)
            .clamp(1., 60.) as u8;
        let sound_on = pig.get("soundOn").and_then(Value::as_bool).unwrap_or(false);
        let onboarding_done = pig
            .get("onboardingDone")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let panel_scale = pig
            .get("panelScale")
            .and_then(Value::as_u64)
            .and_then(|scale| u8::try_from(scale).ok())
            .unwrap_or(100);
        let bubble_scale = pig
            .get("bubbleScale")
            .and_then(Value::as_u64)
            .and_then(|scale| u8::try_from(scale).ok())
            .unwrap_or(100);
        let scene_scale = pig
            .get("sceneScale")
            .and_then(Value::as_u64)
            .and_then(|scale| u8::try_from(scale).ok())
            .unwrap_or(100);
        let window_x = pig.get("windowX").and_then(Value::as_i64).unwrap_or(0) as i32;
        let window_y = pig.get("windowY").and_then(Value::as_i64).unwrap_or(0) as i32;
        let quiet = pig.get("quiet").and_then(Value::as_bool).unwrap_or(false);
        let notify_enabled = pig
            .get("notifyEnabled")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let notify_quiet = pig
            .get("notifyQuiet")
            .and_then(Value::as_str)
            .unwrap_or("22-8")
            .to_string();
        let notify_interval_secs = pig
            .get("notifyIntervalSecs")
            .and_then(Value::as_u64)
            .unwrap_or(300)
            .clamp(0, 86_400);
        let offline_feed = pig
            .get("isOfflineFeedEnabled")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let dex = owner
            .get("dex")
            .cloned()
            .unwrap_or_else(|| Value::Object(Default::default()));
        let lessons = pig
            .get("lessons")
            .cloned()
            .unwrap_or_else(|| Value::Object(Default::default()));
        let souvenir_list = owner
            .get("souvenirs")
            .cloned()
            .unwrap_or_else(|| Value::Array(Vec::new()));
        let activity = pig.get("activity").and_then(TripActivity::from_value);
        let study_activity = pig.get("activity").and_then(StudyActivity::from_value);
        let work_activity = pig.get("activity").and_then(WorkActivity::from_value);
        let interest_activity = pig.get("activity").and_then(InterestActivity::from_value);
        let pig_interests = pig
            .get("interests")
            .cloned()
            .unwrap_or_else(|| Value::Object(Default::default()));
        let auto_fish = pig
            .get("autoFish")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let auto_fish_at = pig.get("autoFishAt").and_then(Value::as_i64).unwrap_or(0);
        let auto_fish_every = pig
            .get("autoFishEvery")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let fish_list = pig
            .get("fishing")
            .and_then(|fishing| fishing.get("bag"))
            .cloned()
            .unwrap_or_else(|| Value::Array(Vec::new()));
        let fish_bag = fish_list
            .as_array()
            .map(|bag| bag.len() as i64)
            .unwrap_or(0);
        let fish_bag_cap = pig
            .get("fishBagCap")
            .and_then(Value::as_u64)
            .map(|cap| (cap as usize).clamp(20, 500))
            .unwrap_or(FISH_BAG_CAP);
        let interests = owner
            .get("interests")
            .cloned()
            .unwrap_or_else(|| Value::Object(Default::default()));
        let extensions = owner
            .get("extensions")
            .cloned()
            .unwrap_or_else(|| Value::Object(Default::default()));
        let extensions_removed = owner
            .get("extensionsRemoved")
            .and_then(Value::as_array)
            .map(|entries| {
                entries
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let fishing = pig.get("fishing");
        let fishing_spot = fishing
            .and_then(|fishing| fishing.get("spot"))
            .and_then(Value::as_str)
            .unwrap_or("river")
            .to_string();
        let fishing_rod = fishing
            .and_then(|fishing| fishing.get("rod"))
            .and_then(Value::as_u64)
            .unwrap_or(1)
            .clamp(1, 4) as u8;
        let fishing_bait = fishing
            .and_then(|fishing| fishing.get("bait"))
            .and_then(Value::as_str)
            .unwrap_or("bait_worm")
            .to_string();
        let owned_rods = owned_rods(save);
        let owned_spots = owned_spots(save);
        let current_skin = pig
            .get("skin")
            .and_then(Value::as_str)
            .unwrap_or("default")
            .to_string();
        let custom_skins = pig
            .get("customSkins")
            .and_then(Value::as_array)
            .map(|entries| {
                entries
                    .iter()
                    .filter_map(|entry| {
                        let key = entry.get("key").and_then(Value::as_str)?;
                        Some(CustomSkin {
                            key: key.to_string(),
                            label: entry
                                .get("label")
                                .and_then(Value::as_str)
                                .unwrap_or(key)
                                .to_string(),
                            emoji: entry
                                .get("emoji")
                                .and_then(Value::as_str)
                                .unwrap_or("🎨")
                                .to_string(),
                            description: entry
                                .get("description")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_string(),
                            author: entry
                                .get("author")
                                .and_then(Value::as_str)
                                .unwrap_or("玩家")
                                .to_string(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let graduations = pig
            .get("lessons")
            .and_then(Value::as_object)
            .map(|lessons| {
                lessons
                    .values()
                    .map(|value| {
                        let count = value.as_i64().unwrap_or(0);
                        [9, 20, 40, 95]
                            .iter()
                            .filter(|threshold| count >= **threshold)
                            .count() as i64
                    })
                    .sum()
            })
            .unwrap_or(0);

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
            personality,
            birthday,
            zodiac,
            catchphrase,
            motto,
            stage_label,
            stage_emoji,
            age_days,
            certificates,
            souvenirs,
            graduations,
            inventory,
            time_scale,
            offline_feed,
            sound_on,
            panel_scale,
            onboarding_done,
            bubble_scale,
            scene_scale,
            window_x,
            window_y,
            quiet,
            notify_enabled,
            notify_quiet,
            notify_interval_secs,
            dex,
            lessons,
            current_skin,
            custom_skins,
            fishing_spot,
            owned_spots,
            fishing_rod,
            fishing_bait,
            owned_rods,
            extensions,
            extensions_removed,
            interests,
            souvenir_list,
            activity,
            study_activity,
            work_activity,
            interest_activity,
            pig_interests,
            auto_fish,
            auto_fish_at,
            auto_fish_every,
            fish_list,
            fish_bag,
            fish_bag_cap,
        }
    }

    fn skin_emoji(&self) -> String {
        if self.current_skin == "default" {
            return self.stage_emoji.to_string();
        }
        if let Some(skin) = SKINS.iter().find(|skin| skin.key == self.current_skin) {
            return skin.emoji.to_string();
        }
        if let Some(skin) = self
            .custom_skins
            .iter()
            .find(|skin| skin.key == self.current_skin)
        {
            return skin.emoji.clone();
        }
        self.stage_emoji.to_string()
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
            personality: personality_by_key("peppy"),
            birthday: Some((9, 30)),
            zodiac: Some(zodiac_for(9, 30)),
            catchphrase: "嘿嘿".to_string(),
            motto: "今天也要元气满满！".to_string(),
            stage_label: "幼年猪",
            stage_emoji: "🐖",
            age_days: 0,
            certificates: 0,
            souvenirs: 0,
            graduations: 0,
            inventory: vec![
                ("apple".to_string(), 3),
                ("bread".to_string(), 1),
                ("soap".to_string(), 2),
                ("ball".to_string(), 1),
                ("bait_worm".to_string(), 5),
            ],
            time_scale: 1,
            offline_feed: true,
            sound_on: false,
            panel_scale: 100,
            onboarding_done: true,
            bubble_scale: 100,
            scene_scale: 100,
            window_x: 0,
            window_y: 0,
            quiet: false,
            notify_enabled: true,
            notify_quiet: "22-8".to_string(),
            notify_interval_secs: 300,
            dex: Value::Object(Default::default()),
            lessons: Value::Object(Default::default()),
            current_skin: "default".to_string(),
            custom_skins: Vec::new(),
            fishing_spot: "river".to_string(),
            owned_spots: vec!["river".to_string()],
            fishing_rod: 1,
            fishing_bait: "bait_worm".to_string(),
            owned_rods: vec![1],
            extensions: Value::Object(Default::default()),
            extensions_removed: Vec::new(),
            interests: Value::Object(Default::default()),
            souvenir_list: Value::Array(Vec::new()),
            activity: None,
            study_activity: None,
            work_activity: None,
            interest_activity: None,
            pig_interests: Value::Object(Default::default()),
            auto_fish: false,
            auto_fish_at: 0,
            auto_fish_every: 0,
            fish_list: Value::Array(Vec::new()),
            fish_bag: 0,
            fish_bag_cap: FISH_BAG_CAP,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct FishSaleUndo {
    snapshot: NativeSave,
    at: i64,
    count: usize,
    coins: i64,
}

#[derive(Clone)]
struct FishingPreview {
    key: String,
    label: String,
    emoji: &'static str,
    rarity: &'static str,
}

#[derive(Clone)]
enum FishingPhase {
    Idle,
    Bite(FishingPreview),
    Fight {
        fish: FishingPreview,
        progress: u8,
        gain: u8,
        decay: u8,
        pulls: u32,
        ends_at: Instant,
    },
    Caught(FishingPreview),
}

struct PiggyPanel {
    route: Route,
    home_page: usize,
    view: PanelView,
    notice: Option<String>,
    bag_shelf: BagShelf,
    bag_back: Route,
    card_edit: Option<CardEdit>,
    save: Option<NativeSave>,
    store: Option<SaveStore>,
    retry_save: Option<PendingSave>,
    shop_shelf: Option<ShopShelf>,
    shop_pick: Option<ShopPick>,
    dex_section: Option<DexSection>,
    dex_detail: Option<DexDetail>,
    work_trait: Option<&'static str>,
    pomodoro: PomodoroState,
    pomodoro_ticker_generation: Option<u64>,
    notifier: notify::Notifier,
    status_notify_prev: Option<(u8, u8)>,
    travel_generation: u64,
    study_generation: u64,
    work_generation: u64,
    interest_generation: u64,
    auto_fish_generation: u64,
    fishing_phase: FishingPhase,
    fishing_fight_generation: u64,
    fishing_seed: u64,
    selected_fish: Option<usize>,
    dialogue_index: usize,
    dialogue_input: Option<Entity<TextField>>,
    dialogue_reply: Option<String>,
    update_status: Option<String>,
    update_manifest: Option<piggy_core::update::UpdateManifest>,
    update_installed: Option<piggy_core::update::InstalledUpdate>,
    update_error: Option<String>,
    update_failures: u32,
    update_progress: Option<(u64, u64)>,
    update_fallback: Option<String>,
    update_cancel: Option<Arc<AtomicBool>>,
    update_rollback: Option<piggy_core::update::UpdateRollback>,
    retry_state: Option<UpdateRetryState>,
    retry_running: bool,
    retry_watch_started: bool,
    scene_ping_seq: i64,
    scene_ping_watcher_started: bool,
    panel_lock: piggy_core::panel_lock::PanelLock,
    event_signer: Option<piggy_core::event_auth::ProcessSigner>,
    _window_bounds_subscription: Option<gpui::Subscription>,
    window_watch_since: Option<Instant>,
    window_save_pending: Option<(i32, i32)>,
    window_save_generation: u64,
    stats_range: StatsRange,
    offline_report: Option<OfflineReport>,
    bag_confirm: Option<String>,
    bag_confirm_qty: i64,
    bag_hold_direction: i64,
    bag_hold_generation: u64,
    fish_sell_confirm: Option<Vec<usize>>,
    fish_selected: Vec<usize>,
    fish_sale_undo: Vec<FishSaleUndo>,
    undo_tick_running: bool,
    onboarding_step: u8,
    onboarding_name: String,
    onboarding_skin: String,
    onboarding_input: Option<Entity<TextField>>,
    recall_confirm: bool,
    startup_settled: bool,
}

impl PiggyPanel {
    fn new() -> Self {
        let lock_root = save_root();
        let panel_lock = if cfg!(test) {
            piggy_core::panel_lock::PanelLock::unavailable()
        } else {
            lock_root
                .as_deref()
                .map(|root| {
                    piggy_core::panel_lock::PanelLock::acquire(root, std::process::id(), now_ms())
                })
                .unwrap_or_else(piggy_core::panel_lock::PanelLock::unavailable)
        };
        let panel_lock_owned = cfg!(test) || panel_lock.owned();
        if let Some(root) = lock_root.as_deref() {
            mark_update_healthy(root);
        }
        if panel_lock_owned && let Some(root) = lock_root.clone() {
            install_sigterm_cleanup(root);
        }
        let event_signer = if cfg!(test) || !panel_lock_owned {
            None
        } else {
            lock_root.as_deref().and_then(|root| {
                piggy_core::event_auth::ProcessSigner::start(
                    root,
                    piggy_core::event_auth::Role::Panel,
                )
                .ok()
            })
        };
        let read_store = lock_root.clone().map(SaveStore::new);
        let store = if panel_lock_owned {
            read_store.clone()
        } else {
            None
        };
        let (save, import_notice) = load_startup_save(
            read_store.as_ref(),
            panel_lock_owned && !cfg!(test),
            now_ms(),
        );
        let view = save
            .as_ref()
            .map(PanelView::from_native)
            .unwrap_or_else(PanelView::demo);
        let (onboarding_step, onboarding_name, onboarding_skin) =
            onboarding_progress(save.as_ref(), &view);
        let update_failures = lock_root
            .as_deref()
            .and_then(read_update_failures)
            .unwrap_or(0);
        let update_rollback = lock_root
            .as_deref()
            .and_then(piggy_core::update::take_rollback);
        let retry_state = lock_root.as_deref().and_then(read_update_retry_state);
        let notice = update_rollback
            .as_ref()
            .map(|rollback| {
                format!(
                    "更新 v{} 启动失败，已回滚到 v{}（{}）",
                    rollback.version,
                    piggy_core::VERSION,
                    rollback.reason
                )
            })
            .or(import_notice)
            .or_else(|| {
                panel_lock
                    .owner_pid()
                    .filter(|_| !panel_lock_owned)
                    .map(|pid| format!("已有面板实例运行（PID {pid}），本窗口只读。"))
            });
        let fish_sale_undo = match save_root() {
            Some(root) => {
                let path = root.join("piggy.fish-undo.json");
                let stack = read_fish_undo_stack(&path, now_ms());
                if stack.is_empty() {
                    let _ = std::fs::remove_file(&path);
                } else {
                    let _ = write_fish_undo_stack(&path, &stack);
                }
                stack
            }
            None => Vec::new(),
        };
        let route = if view.onboarding_done {
            Route::Home
        } else {
            Route::Onboarding
        };
        let pomodoro = pomodoro_from_save(save.as_ref(), now_ms());
        Self {
            route,
            home_page: 0,
            view,
            notice,
            bag_shelf: BagShelf::Food,
            bag_back: Route::Home,
            card_edit: None,
            save,
            store,
            retry_save: None,
            shop_shelf: None,
            shop_pick: None,
            dex_section: None,
            dex_detail: None,
            work_trait: None,
            pomodoro,
            pomodoro_ticker_generation: None,
            notifier: notify::Notifier::load(
                lock_root.as_deref().unwrap_or_else(|| Path::new(".")),
            ),
            status_notify_prev: None,
            travel_generation: 0,
            study_generation: 0,
            work_generation: 0,
            interest_generation: 0,
            auto_fish_generation: 0,
            fishing_phase: FishingPhase::Idle,
            fishing_fight_generation: 0,
            selected_fish: None,
            dialogue_index: 0,
            dialogue_input: None,
            dialogue_reply: None,
            update_status: None,
            update_manifest: None,
            update_installed: None,
            update_error: None,
            update_failures,
            update_progress: None,
            update_fallback: None,
            update_cancel: None,
            update_rollback,
            retry_state,
            retry_running: false,
            retry_watch_started: false,
            scene_ping_seq: 0,
            scene_ping_watcher_started: false,
            panel_lock,
            event_signer,
            _window_bounds_subscription: None,
            window_watch_since: None,
            window_save_pending: None,
            window_save_generation: 0,
            stats_range: StatsRange::Day,
            offline_report: None,
            bag_confirm: None,
            bag_confirm_qty: 1,
            bag_hold_direction: 0,
            bag_hold_generation: 0,
            fish_sell_confirm: None,
            fish_selected: Vec::new(),
            fish_sale_undo,
            undo_tick_running: false,
            onboarding_step,
            onboarding_name,
            onboarding_skin,
            onboarding_input: None,
            fishing_seed: std::env::var("PIGGY_FISH_SEED")
                .ok()
                .and_then(|value| value.parse::<u64>().ok())
                .unwrap_or_else(|| now_ms() as u64),
            recall_confirm: false,
            startup_settled: false,
        }
    }

    fn shop_height(&self) -> f32 {
        match (self.shop_shelf.is_some(), self.shop_pick.is_some()) {
            (false, _) => 300.,
            (true, true) => 440.,
            (true, false) => 400.,
        }
    }

    fn notice_height(&self) -> f32 {
        if self.retry_save.is_some() {
            70.
        } else {
            NOTICE_HEIGHT
        }
    }

    fn panel_width(&self) -> f32 {
        theme::PANEL_WIDTH * (f32::from(self.view.panel_scale) / 100.)
    }

    fn height_for(&self) -> f32 {
        match self.route {
            Route::Onboarding => 500.,
            Route::Home => {
                HOME_HEIGHT
                    + if self.view.quiet { 0. } else { 82. }
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Status) => {
                STATUS_HEIGHT
                    + if self.view.quiet { 0. } else { 70. }
                    + self.status_hints().len() as f32 * 18.
                    + if self.offline_status_text().is_some() {
                        20.
                    } else {
                        0.
                    }
                    + if status_history_hourly(&self.save, now_ms()).is_some() {
                        STATUS_HISTORY_HEIGHT
                    } else {
                        0.
                    }
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Card) => {
                CARD_HEIGHT
                    + if self.card_edit.is_some() { 12. } else { 0. }
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Extensions) => {
                EXTENSIONS_HEIGHT
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Fishing) => {
                FISHING_HEIGHT
                    + if self.view.fish_bag > 0 { 30. } else { 0. }
                    + if fish_over_cap(self.view.fish_bag, self.view.fish_bag_cap) {
                        20.
                    } else {
                        0.
                    }
                    + if !self.fish_selected.is_empty() {
                        26.
                    } else {
                        0.
                    }
                    + if self
                        .fish_sale_undo
                        .iter()
                        .any(|undo| fish_undo_available(undo.at, now_ms()))
                    {
                        28.
                    } else {
                        0.
                    }
                    + if self.selected_fish.is_some() {
                        64.
                    } else {
                        0.
                    }
                    + if self.fish_sell_confirm.is_some() {
                        FISH_CONFIRM_HEIGHT
                    } else {
                        0.
                    }
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Skins) => {
                SKINS_HEIGHT
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Travel) => {
                TRAVEL_HEIGHT
                    + if self.view.activity.is_some() {
                        30.
                    } else {
                        0.
                    }
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Pomodoro) => POMODORO_HEIGHT,
            Route::App(AppKey::Work) => {
                WORK_HEIGHT
                    + if self.view.work_activity.is_some() {
                        30.
                    } else {
                        0.
                    }
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::Interests => {
                INTERESTS_HEIGHT
                    + if self.view.interest_activity.is_some() {
                        30.
                    } else {
                        0.
                    }
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Study) => {
                STUDY_HEIGHT
                    + if self.view.study_activity.is_some() {
                        30.
                    } else {
                        0.
                    }
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Dex) => {
                let base = if self.dex_detail.is_some() {
                    360.
                } else if let Some(section) = self.dex_section {
                    let count = self.dex_entries_len(section);
                    let rows = count.div_ceil(3);
                    if rows == 0 {
                        APP_HEIGHT
                    } else {
                        (BAG_BASE_HEIGHT + (rows.saturating_sub(1) as f32) * BAG_ROW_HEIGHT)
                            .min(520.)
                    }
                } else {
                    250.
                };
                base + if self.notice.is_some() {
                    self.notice_height()
                } else {
                    0.
                }
            }
            Route::App(AppKey::Shop) => {
                self.shop_height()
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Stats) => STATS_HEIGHT,
            Route::App(AppKey::Settings) => {
                pages::settings::HEIGHT
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
            Route::App(AppKey::Bag) => {
                self.bag_height()
                    + if self.bag_confirm.is_some() {
                        BAG_CONFIRM_HEIGHT
                    } else {
                        0.
                    }
                    + if self.notice.is_some() {
                        self.notice_height()
                    } else {
                        0.
                    }
            }
        }
    }

    fn adjust_bag_confirm_qty(&mut self, delta: i64) {
        let Some(key) = self.bag_confirm.clone() else {
            return;
        };
        let Some(item) = item_by_key(&key) else {
            return;
        };
        let available = self
            .view
            .inventory
            .iter()
            .find(|(inventory_key, _)| inventory_key == &key)
            .map(|(_, count)| *count)
            .unwrap_or(0);
        let max_qty = if item.default { 1 } else { available.max(1) };
        self.bag_confirm_qty = (self.bag_confirm_qty + delta).clamp(1, max_qty);
    }

    fn start_bag_hold(&mut self, direction: i64, cx: &mut Context<Self>) {
        self.bag_hold_direction = direction;
        self.bag_hold_generation = self.bag_hold_generation.wrapping_add(1);
        let generation = self.bag_hold_generation;
        self.adjust_bag_confirm_qty(direction);
        cx.notify();
        cx.spawn(async move |this, cx| {
            Timer::after(Duration::from_millis(400)).await;
            loop {
                let keep_going = this
                    .update(cx, |state, cx| {
                        if state.bag_hold_direction != direction
                            || state.bag_hold_generation != generation
                        {
                            return false;
                        }
                        state.adjust_bag_confirm_qty(direction);
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
                Timer::after(Duration::from_millis(120)).await;
            }
        })
        .detach();
    }

    fn stop_bag_hold(&mut self, cx: &mut Context<Self>) {
        if self.bag_hold_direction != 0 {
            self.bag_hold_direction = 0;
            self.bag_hold_generation = self.bag_hold_generation.wrapping_add(1);
            cx.notify();
        }
    }

    fn use_bag_item(&mut self, key: &str) -> String {
        self.use_bag_items(key, 1)
    }

    fn use_bag_items(&mut self, key: &str, quantity: i64) -> String {
        let Some(item) = item_by_key(key) else {
            return "这个物品不在目录里。".to_string();
        };
        if item.kind == ItemKind::Bait {
            return format!("{} {}要在钓鱼页用。", item.emoji, item.label);
        }
        let available = self
            .view
            .inventory
            .iter()
            .find(|(inventory_key, _)| inventory_key == key)
            .map(|(_, count)| *count)
            .unwrap_or(0);
        let count = if item.default {
            1
        } else {
            let max = available.max(0);
            if max == 0 {
                return format!("{} {}数量不足。", item.emoji, item.label);
            }
            quantity.clamp(1, max)
        };
        let satiety =
            (i64::from(self.view.satiety) + i64::from(item.satiety) * count).clamp(0, 100);
        let happiness =
            (i64::from(self.view.happiness) + i64::from(item.happiness) * count).clamp(0, 100);
        let cleanliness =
            (i64::from(self.view.cleanliness) + i64::from(item.cleanliness) * count).clamp(0, 100);

        let mut inventory = self.view.inventory.clone();
        if !item.default {
            if let Some((_, current)) = inventory
                .iter_mut()
                .find(|(inventory_key, _)| inventory_key == key)
            {
                *current -= count;
            }
            inventory.retain(|(_, current)| *current > 0);
        }

        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            if let Some(pig) = save.pig.as_object_mut() {
                pig.insert("satiety".to_string(), Value::from(satiety as u8));
                pig.insert("happiness".to_string(), Value::from(happiness as u8));
                pig.insert("cleanliness".to_string(), Value::from(cleanliness as u8));
            }
            if let Some(owner) = save.owner.as_object_mut() {
                let inventory_json: serde_json::Map<String, Value> = inventory
                    .iter()
                    .map(|(key, count)| (key.clone(), Value::from(*count)))
                    .collect();
                owner.insert("inventory".to_string(), Value::Object(inventory_json));
            }
        }
        let has_save = candidate.is_some();
        let change = PendingChange::Bag {
            satiety: satiety as u8,
            happiness: happiness as u8,
            cleanliness: cleanliness as u8,
            inventory: inventory.clone(),
        };
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };

        let mut parts = Vec::new();
        if item.satiety != 0 {
            parts.push(format!("饱食 {:+}", i64::from(item.satiety) * count));
        }
        if item.happiness != 0 {
            parts.push(format!("心情 {:+}", i64::from(item.happiness) * count));
        }
        if item.cleanliness != 0 {
            parts.push(format!("清洁 {:+}", i64::from(item.cleanliness) * count));
        }
        let effect = if parts.is_empty() {
            format!("{} {} ×{}：用掉了。", item.emoji, item.label, count)
        } else {
            format!(
                "{} {} ×{}：{}",
                item.emoji,
                item.label,
                count,
                parts.join(" · ")
            )
        };

        match result {
            Ok(_) => {
                if self.view.sound_on {
                    sound::play_click();
                }
                if has_save {
                    format!("{effect}（已保存）")
                } else {
                    format!("{effect}（未找到可写入的存档）")
                }
            }
            Err(error) => format!("保存失败：{error}"),
        }
    }

    fn write_candidate(&self, candidate: &NativeSave) -> Result<bool, String> {
        match &self.store {
            Some(store) => store
                .write_native_with_backup(candidate, now_ms())
                .map(|backup| backup.is_some())
                .map_err(|error| error.to_string()),
            None => Err("没有可写入的存档".to_string()),
        }
    }

    fn apply_change(&mut self, change: PendingChange) {
        match change {
            PendingChange::Card { field, text } => match field {
                CardField::Name => self.view.name = text,
                CardField::Catchphrase => self.view.catchphrase = text,
                CardField::Motto => self.view.motto = text,
            },
            PendingChange::TimeScale(scale) => self.view.time_scale = scale,
            PendingChange::OfflineFeed(on) => self.view.offline_feed = on,
            PendingChange::Sound(on) => self.view.sound_on = on,
            PendingChange::PanelScale(scale) => self.view.panel_scale = scale,
            PendingChange::BubbleScale(scale) => self.view.bubble_scale = scale,
            PendingChange::SceneScale(scale) => self.view.scene_scale = scale,
            PendingChange::FishBagCap(cap) => self.view.fish_bag_cap = cap,
            PendingChange::WindowPosition { x, y } => {
                self.view.window_x = x;
                self.view.window_y = y;
            }
            PendingChange::Quiet(on) => self.view.quiet = on,
            PendingChange::NotifyEnabled(on) => self.view.notify_enabled = on,
            PendingChange::NotifyQuiet(value) => self.view.notify_quiet = value,
            PendingChange::NotifyInterval(seconds) => self.view.notify_interval_secs = seconds,
            PendingChange::Bag {
                satiety,
                happiness,
                cleanliness,
                inventory,
            } => {
                self.view.satiety = satiety;
                self.view.happiness = happiness;
                self.view.cleanliness = cleanliness;
                self.view.inventory = inventory;
            }
            PendingChange::Pet(happiness) => self.view.happiness = happiness,
            PendingChange::Purchase { coins, inventory } => {
                self.view.coins = coins;
                self.view.inventory = inventory;
            }
            PendingChange::Extensions { values, removed } => {
                self.view.extensions = values;
                self.view.extensions_removed = removed;
            }
            PendingChange::Pomodoro { coins, happiness } => {
                self.view.coins = coins;
                self.view.happiness = happiness;
            }
            PendingChange::Skin(key) => self.view.current_skin = key,
            PendingChange::Onboarding { name, skin } => {
                self.view.name = name;
                self.view.current_skin = skin;
                self.view.onboarding_done = true;
            }
            PendingChange::StudyStart { coins, activity } => {
                self.view.coins = coins;
                self.view.study_activity = StudyActivity::from_value(&activity);
            }
            PendingChange::WorkStart { activity } => {
                self.view.work_activity = WorkActivity::from_value(&activity);
            }
            PendingChange::InterestStart { coins, activity } => {
                self.view.coins = coins;
                self.view.interest_activity = InterestActivity::from_value(&activity);
            }
            PendingChange::AutoFish { on, at, every } => {
                self.view.auto_fish = on;
                self.view.auto_fish_at = at;
                self.view.auto_fish_every = every;
            }
            PendingChange::AutoFishCatch { dex, at, fish_list } => {
                self.view.dex = dex;
                self.view.auto_fish_at = at;
                self.view.fish_list = fish_list;
                self.view.fish_bag = self
                    .view
                    .fish_list
                    .as_array()
                    .map(|bag| bag.len() as i64)
                    .unwrap_or(0);
            }
            PendingChange::FishCatch { dex, fish_list } => {
                self.view.dex = dex;
                self.view.fish_list = fish_list;
                self.view.fish_bag = self
                    .view
                    .fish_list
                    .as_array()
                    .map(|bag| bag.len() as i64)
                    .unwrap_or(0);
            }
            PendingChange::BaitUsed { inventory } => {
                self.view.inventory = inventory;
            }
            PendingChange::Rod {
                level,
                coins,
                owned,
            } => {
                self.view.fishing_rod = level;
                self.view.owned_rods = owned;
                self.view.coins = coins;
            }
            PendingChange::BaitSelect(key) => {
                self.view.fishing_bait = key;
            }
            PendingChange::Spot { key, coins, owned } => {
                self.view.fishing_spot = key;
                self.view.owned_spots = owned;
                self.view.coins = coins;
            }
            PendingChange::BaitBuy { coins, inventory } => {
                self.view.coins = coins;
                self.view.inventory = inventory;
            }
            PendingChange::FishAction {
                coins,
                satiety,
                happiness,
                fish_list,
            } => {
                self.view.coins = coins;
                self.view.satiety = satiety;
                self.view.happiness = happiness;
                self.view.fish_list = fish_list;
                self.view.fish_bag = self
                    .view
                    .fish_list
                    .as_array()
                    .map(|bag| bag.len() as i64)
                    .unwrap_or(0);
            }
            PendingChange::Travel {
                coins,
                happiness,
                satiety,
                souvenirs,
                dex,
                activity,
            } => {
                self.view.coins = coins;
                self.view.happiness = happiness;
                self.view.satiety = satiety;
                self.view.souvenir_list = souvenirs;
                self.view.souvenirs = self
                    .view
                    .souvenir_list
                    .as_array()
                    .map(|entries| entries.len() as i64)
                    .unwrap_or(0);
                self.view.dex = dex;
                self.view.activity = activity.as_ref().and_then(TripActivity::from_value);
                self.view.study_activity = activity.as_ref().and_then(StudyActivity::from_value);
                self.view.work_activity = activity.as_ref().and_then(WorkActivity::from_value);
                self.view.interest_activity =
                    activity.as_ref().and_then(InterestActivity::from_value);
            }
            PendingChange::SellSouvenir { coins, souvenirs } => {
                self.view.coins = coins;
                self.view.souvenir_list = souvenirs;
                self.view.souvenirs = self
                    .view
                    .souvenir_list
                    .as_array()
                    .map(|entries| entries.len() as i64)
                    .unwrap_or(0);
            }
            PendingChange::Offline {
                coins,
                happiness,
                satiety,
                cleanliness,
                lessons,
                pig_interests,
                auto_fish,
                auto_fish_at,
                auto_fish_every,
                fish_list,
                intel,
                charm,
                strong,
                souvenirs,
                dex,
                activity,
            } => {
                self.view.coins = coins;
                self.view.happiness = happiness;
                self.view.satiety = satiety;
                self.view.cleanliness = cleanliness;
                self.view.lessons = lessons;
                self.view.pig_interests = pig_interests;
                self.view.auto_fish = auto_fish;
                self.view.auto_fish_at = auto_fish_at;
                self.view.auto_fish_every = auto_fish_every;
                self.view.fish_list = fish_list;
                self.view.fish_bag = self
                    .view
                    .fish_list
                    .as_array()
                    .map(|bag| bag.len() as i64)
                    .unwrap_or(0);
                self.view.intel = intel;
                self.view.charm = charm;
                self.view.strong = strong;
                self.view.souvenir_list = souvenirs;
                self.view.souvenirs = self
                    .view
                    .souvenir_list
                    .as_array()
                    .map(|entries| entries.len() as i64)
                    .unwrap_or(0);
                self.view.dex = dex;
                self.view.activity = activity.as_ref().and_then(TripActivity::from_value);
                self.view.study_activity = activity.as_ref().and_then(StudyActivity::from_value);
                self.view.work_activity = activity.as_ref().and_then(WorkActivity::from_value);
                self.view.interest_activity =
                    activity.as_ref().and_then(InterestActivity::from_value);
            }
        }
    }

    fn save_change(
        &mut self,
        mut candidate: NativeSave,
        change: PendingChange,
    ) -> Result<bool, String> {
        self.fish_sale_undo.clear();
        self.persist_fish_undo();
        stamp_last_seen(&mut candidate);
        record_coin_stats(&mut candidate, &self.save, self.view.coins, now_ms());
        record_status_sample(&mut candidate, now_ms());
        let event = scene_event_kind(&change, &self.view);
        match self.write_candidate(&candidate) {
            Ok(backed_up) => {
                self.save = Some(candidate);
                self.apply_change(change);
                if let (Some(kind), Some(store), Some(signer)) =
                    (event, &self.store, &self.event_signer)
                {
                    let seq = now_ms();
                    let nonce = piggy_core::event_auth::new_nonce();
                    let signature = signer.sign(seq, kind, seq, &nonce);
                    let _ = store.publish_scene_event(kind, seq, seq, &nonce, &signature);
                }
                self.dialogue_index = self.dialogue_index.wrapping_add(1);
                self.retry_save = None;
                Ok(backed_up)
            }
            Err(error) => {
                self.retry_save = Some(PendingSave { candidate, change });
                Err(error)
            }
        }
    }

    fn retry_pending_save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pending) = self.retry_save.take() else {
            return;
        };
        match self.write_candidate(&pending.candidate) {
            Ok(_) => {
                self.save = Some(pending.candidate);
                self.apply_change(pending.change);
                self.notice = Some("重试成功，已保存".to_string());
                if self.view.activity.is_some() {
                    self.start_travel_timer(cx);
                }
                if self.view.study_activity.is_some() {
                    self.start_study_timer(cx);
                }
                if self.view.work_activity.is_some() {
                    self.start_work_timer(cx);
                }
                if self.view.interest_activity.is_some() {
                    self.start_interest_timer(cx);
                }
                if self.view.auto_fish {
                    self.start_auto_fish_timer(cx);
                }
            }
            Err(error) => {
                self.retry_save = Some(pending);
                self.notice = Some(format!("重试仍失败：{error}"));
            }
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn notice_block(&mut self, message: String, cx: &mut Context<Self>) -> Div {
        let mut banner = notice(NoticeKind::Info, None::<String>, message);
        if self.retry_save.is_some() {
            banner = banner.child(div().flex().justify_end().mt(px(4.)).child(
                mini_button("retry-save", "重试保存", true).on_click(
                    cx.listener(|this, _, window, cx| this.retry_pending_save(window, cx)),
                ),
            ));
        }
        banner
    }

    fn buy_item(&mut self, key: &str, quantity: u32) -> String {
        let Some(item) = item_by_key(key) else {
            return "这个商品不在目录里。".to_string();
        };
        if item.price <= 0 {
            return format!("{} {}是自带物品，不卖。", item.emoji, item.label);
        }
        let quantity = i64::from(quantity.max(1));
        let total = item.price * quantity;
        if self.view.coins < total {
            return format!("金币不够：{} ×{quantity} 需要 {total} 金币。", item.label);
        }

        let coins = self.view.coins - total;
        let mut inventory = self.view.inventory.clone();
        if let Some((_, count)) = inventory
            .iter_mut()
            .find(|(inventory_key, _)| inventory_key == key)
        {
            *count += quantity;
        } else {
            inventory.push((key.to_string(), quantity));
        }

        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut()
            && let Some(owner) = save.owner.as_object_mut()
        {
            owner.insert("coins".to_string(), Value::from(coins));
            let inventory_json: serde_json::Map<String, Value> = inventory
                .iter()
                .map(|(key, count)| (key.clone(), Value::from(*count)))
                .collect();
            owner.insert("inventory".to_string(), Value::Object(inventory_json));
        }
        let has_save = candidate.is_some();
        let change = PendingChange::Purchase { coins, inventory };
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        match result {
            Ok(_) => {
                if has_save {
                    format!(
                        "买了 {} {} ×{quantity}（-{total} 金币，已保存）",
                        item.emoji, item.label
                    )
                } else {
                    format!(
                        "买了 {} {} ×{quantity}（-{total} 金币，未找到可写入的存档）",
                        item.emoji, item.label
                    )
                }
            }
            Err(error) => format!("购买未保存，可点重试：{error}"),
        }
    }

    fn pet_from_scene(&mut self) -> String {
        let happiness = (self.view.happiness + 10).min(100);
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut()
            && let Some(pig) = save.pig.as_object_mut()
        {
            pig.insert("happiness".to_string(), Value::from(happiness));
        }
        let change = PendingChange::Pet(happiness);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        match result {
            Ok(_) => "摸摸头，心情 +10".to_string(),
            Err(error) => format!("摸摸保存失败，可点重试：{error}"),
        }
    }

    fn apply_pet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let happiness = (self.view.happiness + 10).min(100);
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut()
            && let Some(pig) = save.pig.as_object_mut()
        {
            pig.insert("happiness".to_string(), Value::from(happiness));
        }
        let change = PendingChange::Pet(happiness);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        if result.is_ok() && self.view.sound_on {
            sound::play_click();
        }
        let message = match result {
            Ok(true) => "❤️ 摸摸：心情 +10（已保存）".to_string(),
            Ok(false) => "❤️ 摸摸：心情 +10（未找到可写入的存档）".to_string(),
            Err(error) => format!("保存失败，可点重试：{error}"),
        };
        self.notice = Some(message);
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn apply_time_scale(&mut self, scale: u8, window: &mut Window, cx: &mut Context<Self>) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_time_scale_field(save, scale);
        }
        let change = PendingChange::TimeScale(scale);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        match result {
            Ok(backed_up) => {
                self.notice = Some(if backed_up {
                    "时间倍率已保存（旧档已备份）".to_string()
                } else {
                    "时间倍率已改（没有找到可写入的存档）".to_string()
                });
            }
            Err(error) => self.notice = Some(format!("保存失败：{error}")),
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn apply_offline_feed(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_offline_feed_field(save, on);
        }
        let change = PendingChange::OfflineFeed(on);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        match result {
            Ok(backed_up) => {
                self.notice = Some(if backed_up {
                    "离线喂食设置已保存（旧档已备份）".to_string()
                } else {
                    "离线喂食已改（没有找到可写入的存档）".to_string()
                });
            }
            Err(error) => self.notice = Some(format!("保存失败：{error}")),
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn bag_height(&self) -> f32 {
        let shelf = self.bag_shelf;
        let rows = self
            .view
            .inventory
            .iter()
            .filter(|(key, _)| item_by_key(key).map(|item| item.kind) == Some(shelf.kind()))
            .count()
            .div_ceil(3);
        let wrap_extra = if self.panel_width() < theme::PANEL_WIDTH {
            28.
        } else {
            0.
        };
        if rows == 0 {
            APP_HEIGHT
        } else {
            BAG_BASE_HEIGHT + wrap_extra + (rows.saturating_sub(1) as f32) * BAG_ROW_HEIGHT
        }
    }

    fn home_pages(&self) -> usize {
        AppKey::ALL.len().div_ceil(HOME_PAGE_SIZE)
    }

    fn offline_change_from_candidate(&self, candidate: &NativeSave) -> PendingChange {
        let coins = candidate
            .owner
            .get("coins")
            .and_then(Value::as_i64)
            .unwrap_or(self.view.coins);
        let happiness = candidate
            .pig
            .get("happiness")
            .and_then(Value::as_u64)
            .map(|value| value.min(100) as u8)
            .unwrap_or(self.view.happiness);
        let satiety = candidate
            .pig
            .get("satiety")
            .and_then(Value::as_u64)
            .map(|value| value.min(100) as u8)
            .unwrap_or(self.view.satiety);
        let cleanliness = candidate
            .pig
            .get("cleanliness")
            .and_then(Value::as_u64)
            .map(|value| value.min(100) as u8)
            .unwrap_or(self.view.cleanliness);
        let lessons = candidate
            .pig
            .get("lessons")
            .cloned()
            .unwrap_or_else(|| self.view.lessons.clone());
        let pig_interests = candidate
            .pig
            .get("interests")
            .cloned()
            .unwrap_or_else(|| self.view.pig_interests.clone());
        let auto_fish = candidate
            .pig
            .get("autoFish")
            .and_then(Value::as_bool)
            .unwrap_or(self.view.auto_fish);
        let auto_fish_at = candidate
            .pig
            .get("autoFishAt")
            .and_then(Value::as_i64)
            .unwrap_or(self.view.auto_fish_at);
        let auto_fish_every = candidate
            .pig
            .get("autoFishEvery")
            .and_then(Value::as_i64)
            .unwrap_or(self.view.auto_fish_every);
        let fish_list = candidate
            .pig
            .get("fishing")
            .and_then(|fishing| fishing.get("bag"))
            .cloned()
            .unwrap_or_else(|| self.view.fish_list.clone());
        let trait_value = |key: &str, fallback: i32| {
            candidate
                .pig
                .get("traits")
                .and_then(|traits| traits.get(key))
                .and_then(Value::as_i64)
                .map(|value| value.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32)
                .unwrap_or(fallback)
        };
        let intel = trait_value("intel", self.view.intel);
        let charm = trait_value("charm", self.view.charm);
        let strong = trait_value("strong", self.view.strong);
        let souvenirs = candidate
            .owner
            .get("souvenirs")
            .cloned()
            .unwrap_or_else(|| self.view.souvenir_list.clone());
        let dex = candidate
            .owner
            .get("dex")
            .cloned()
            .unwrap_or_else(|| self.view.dex.clone());
        let activity = candidate
            .pig
            .get("activity")
            .filter(|activity| activity.is_object())
            .cloned();
        PendingChange::Offline {
            coins,
            happiness,
            satiety,
            cleanliness,
            lessons,
            pig_interests,
            auto_fish,
            auto_fish_at,
            auto_fish_every,
            fish_list,
            intel,
            charm,
            strong,
            souvenirs,
            dex,
            activity,
        }
    }

    fn status_hints(&self) -> Vec<&'static str> {
        let mut hints = Vec::new();
        if self.view.satiety < 30 {
            hints.push("🍚 饱食偏低，去背包喂点东西");
        }
        if self.view.happiness < 30 {
            hints.push("❤️ 心情低落，摸摸或玩耍");
        }
        if self.view.cleanliness < 30 {
            hints.push("🫧 清洁偏低，该洗澡了");
        }
        if self.view.health * 3 < self.view.max_health {
            hints.push("💚 健康偏低，注意休息");
        }
        hints
    }

    fn offline_status_text(&self) -> Option<String> {
        let report = self.offline_report.as_ref()?;
        offline_decay_text(report)
    }

    fn settle_offline_once(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.startup_settled {
            return;
        }
        self.startup_settled = true;
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        let Some(mut candidate) = self.save.clone() else {
            return;
        };
        let report = settle_offline(&mut candidate, now_ms());
        self.offline_report = Some(report.clone());
        if !report.changed {
            cx.notify();
            return;
        }
        let change = self.offline_change_from_candidate(&candidate);
        let message = offline_notice(&report);
        self.notice = Some(match self.save_change(candidate, change) {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("{message}；保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn dialogue_bubble(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.view.quiet {
            return div().into_any_element();
        }
        let mood = mood_for(self.view.satiety, self.view.happiness, self.view.health);
        let line = self
            .dialogue_reply
            .clone()
            .unwrap_or_else(|| line_for(mood, self.dialogue_index).to_string());
        let text_size = 10. * f32::from(self.view.bubble_scale) / 100.;
        div()
            .mb(px(6.))
            .px(px(9.))
            .py(px(7.))
            .rounded(px(12.))
            .border_2()
            .border_color(rgb(theme::BORDER_LIGHT))
            .bg(rgb(theme::BG_INPUT))
            .text_size(px(text_size))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(theme::TEXT_BODY))
            .child(format!("🐷 {line}"))
            .child(div().flex().justify_end().mt(px(4.)).child(
                mini_button("dialogue-next", "换一句", false).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.dialogue_index = this.dialogue_index.wrapping_add(1);
                        cx.notify();
                    },
                )),
            ))
            .into_any_element()
    }

    fn dialogue_input_row(&mut self, cx: &mut Context<Self>) -> Div {
        if self.view.quiet {
            return div();
        }
        if self.dialogue_input.is_none() {
            self.dialogue_input =
                Some(cx.new(|cx| TextField::new(String::new(), "和猪猪说句话", Some(60), cx)));
        }
        let input = self.dialogue_input.clone().expect("input created");
        div()
            .flex()
            .items_center()
            .gap(px(4.))
            .mb(px(6.))
            .child(div().flex_1().min_w_0().child(input))
            .child(
                mini_button("dialogue-send", "说", true).on_click(cx.listener(|this, _, _, cx| {
                    let Some(input) = this.dialogue_input.as_ref() else {
                        return;
                    };
                    let text = input.read(cx).content().trim().to_string();
                    if text.is_empty() {
                        return;
                    }
                    let mood = mood_for(this.view.satiety, this.view.happiness, this.view.health);
                    this.dialogue_reply = Some(reply_to(&text, mood));
                    this.dialogue_input = None;
                    cx.notify();
                })),
            )
    }

    fn persist_onboarding_progress(
        &mut self,
        step: u8,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut candidate) = self.save.clone() else {
            return;
        };
        update_onboarding_progress_field(
            &mut candidate,
            step,
            &self.onboarding_name,
            &self.onboarding_skin,
        );
        stamp_last_seen(&mut candidate);
        match self.write_candidate(&candidate) {
            Ok(_) => {
                self.save = Some(candidate);
            }
            Err(error) => {
                self.notice = Some(format!("引导进度保存失败：{error}"));
            }
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn finish_onboarding(&mut self, skip: bool, window: &mut Window, cx: &mut Context<Self>) {
        let name = if skip {
            self.view.name.clone()
        } else {
            let typed = self.onboarding_name.trim().to_string();
            if typed.is_empty() {
                "猪猪".to_string()
            } else {
                typed
            }
        };
        let skin = if skip {
            self.view.current_skin.clone()
        } else {
            self.onboarding_skin.clone()
        };
        let change = PendingChange::Onboarding {
            name: name.clone(),
            skin: skin.clone(),
        };
        let result = match self.save.clone() {
            Some(mut candidate) => {
                update_onboarding_field(&mut candidate, &name, &skin);
                self.save_change(candidate, change)
            }
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        match result {
            Ok(_) => {
                self.route = Route::Home;
                self.onboarding_step = 0;
                self.onboarding_input = None;
                self.notice = Some(format!("欢迎，{name}！点图标开始和小猪生活。"));
                window.resize(size(px(self.panel_width()), px(self.height_for())));
                cx.notify();
            }
            Err(error) => {
                self.notice = Some(format!("新手引导保存失败，可重试：{error}"));
                cx.notify();
            }
        }
    }

    fn dex_acquired(&self, section: DexSection, key: &str) -> Option<i64> {
        let entries = self.view.dex.get(section.key())?.as_object()?;
        let entry = entries.get(key)?;
        let count = entry
            .get("count")
            .and_then(Value::as_i64)
            .unwrap_or(1)
            .max(1);
        Some(count)
    }

    fn dex_got(&self, section: DexSection) -> usize {
        match section {
            DexSection::Forms => FORMS
                .iter()
                .filter(|entry| self.dex_acquired(section, entry.key).is_some())
                .count(),
            DexSection::Skins => SKINS
                .iter()
                .filter(|entry| self.dex_acquired(section, entry.key).is_some())
                .count(),
            DexSection::Fish => FISH
                .iter()
                .filter(|entry| self.dex_acquired(section, entry.key).is_some())
                .count(),
            DexSection::Items => ITEMS
                .iter()
                .filter(|entry| self.dex_acquired(section, entry.key).is_some())
                .count(),
            DexSection::Souvenirs => self.dex_entries_len(section),
        }
    }

    fn dex_entries_len(&self, section: DexSection) -> usize {
        match section {
            DexSection::Forms => FORMS.len(),
            DexSection::Skins => SKINS.len(),
            DexSection::Fish => FISH.len(),
            DexSection::Items => ITEMS.len(),
            DexSection::Souvenirs => self
                .view
                .dex
                .get("souvenirs")
                .and_then(Value::as_object)
                .map(|map| map.len())
                .unwrap_or(0),
        }
    }

    fn apply_sound(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_sound_field(save, on);
        }
        let change = PendingChange::Sound(on);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        if on {
            sound::play_click();
        }
        match result {
            Ok(backed_up) => {
                self.notice = Some(if !self.view.sound_on {
                    "音效已关".to_string()
                } else if backed_up {
                    "音效已开（旧档已备份）".to_string()
                } else {
                    "音效已开（没有找到可写入的存档）".to_string()
                });
            }
            Err(error) => self.notice = Some(format!("保存失败：{error}")),
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn apply_panel_scale(&mut self, scale: u8, window: &mut Window, cx: &mut Context<Self>) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_panel_scale_field(save, scale);
        }
        let change = PendingChange::PanelScale(scale);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) => format!("面板尺寸已设为 {scale}%（已保存）"),
            Err(error) => format!("保存失败：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn apply_bubble_scale(&mut self, scale: u8, window: &mut Window, cx: &mut Context<Self>) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_bubble_scale_field(save, scale);
        }
        let change = PendingChange::BubbleScale(scale);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) => format!("气泡大小已设为 {scale}%（已保存）"),
            Err(error) => format!("保存失败：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }
}

fn bag_item_tile(emoji: &'static str, label: &'static str, count: i64, color: TileColor) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.))
        .min_w_0()
        .child(
            div()
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .size(px(56.))
                .rounded(px(15.))
                .bg(rgb(color.hex()))
                .shadow(vec![theme::tile_shadow(3.)])
                .child(div().text_size(px(26.)).line_height(px(28.)).child(emoji))
                .child(
                    div()
                        .absolute()
                        .top(px(-5.))
                        .right(px(-6.))
                        .px(px(5.))
                        .py(px(2.))
                        .rounded(px(8.))
                        .bg(rgb(theme::PRIMARY))
                        .text_size(px(9.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(gpui::white())
                        .child(format!("×{count}")),
                ),
        )
        .child(
            div()
                .w_full()
                .truncate()
                .text_center()
                .text_size(px(10.5))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(label),
        )
}

fn activity_duration_seconds(minutes: u32) -> u64 {
    std::env::var("PIGGY_ACTIVITY_TEST_SECONDS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|seconds| *seconds > 0)
        .unwrap_or(u64::from(minutes) * 60)
}

fn travel_duration_seconds(minutes: u32) -> u64 {
    std::env::var("PIGGY_TRAVEL_TEST_SECONDS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|seconds| *seconds > 0)
        .unwrap_or(u64::from(minutes) * 60)
}

fn format_clock(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

fn format_caught_at(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|utc| utc.with_timezone(&Local).format("%m-%d %H:%M").to_string())
        .unwrap_or_else(|| "—".to_string())
}

fn stamp_last_seen(save: &mut NativeSave) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("lastSeenAt".to_string(), Value::from(now_ms()));
    }
}

fn fish_over_cap(bag: i64, cap: usize) -> bool {
    bag > cap as i64
}

fn fish_undo_available(at: i64, now: i64) -> bool {
    now.saturating_sub(at) <= FISH_UNDO_MS
}

fn read_fish_undo_stack(path: &Path, now: i64) -> Vec<FishSaleUndo> {
    let Ok(bytes) = std::fs::read(path) else {
        return Vec::new();
    };
    let Ok(mut stack) = serde_json::from_slice::<Vec<FishSaleUndo>>(&bytes) else {
        return Vec::new();
    };
    stack.retain(|undo| fish_undo_available(undo.at, now));
    if stack.len() > 5 {
        let excess = stack.len() - 5;
        stack.drain(0..excess);
    }
    stack
}

fn write_fish_undo_stack(path: &Path, stack: &[FishSaleUndo]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let bytes = serde_json::to_vec_pretty(stack).map_err(|error| error.to_string())?;
    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, bytes).map_err(|error| error.to_string())?;
    std::fs::rename(&temp, path).map_err(|error| error.to_string())
}

fn status_sparkline(history: &[[u8; 3]], index: usize, color: TileColor) -> Div {
    let mut bars = div().flex().items_end().gap(px(1.)).h(px(26.));
    for values in history {
        let height = (f32::from(values[index]) * 24. / 100.).max(1.);
        bars = bars.child(
            div()
                .w(px(4.))
                .h(px(height))
                .rounded(px(1.))
                .bg(rgb(color.hex())),
        );
    }
    bars
}

fn offline_decay_text(report: &OfflineReport) -> Option<String> {
    let minutes = report.elapsed_minutes();
    if minutes <= 0 {
        return None;
    }
    let span = if minutes >= 60 {
        format!("{}h{}m", minutes / 60, minutes % 60)
    } else {
        format!("{minutes}m")
    };
    let mut text = format!("⏱ 离线 {span}");
    if report.satiety_lost > 0 || report.happiness_lost > 0 {
        text.push_str(&format!(
            " · 饱食 -{} · 心情 -{}",
            report.satiety_lost, report.happiness_lost
        ));
    } else {
        text.push_str(" · 未触发衰减");
    }
    Some(text)
}

fn offline_notice(report: &OfflineReport) -> String {
    let mut parts = Vec::new();
    if let Some(trip) = &report.trip {
        parts.push(format!(
            "{} {}回来，带回「{}」{}",
            trip.souvenir_emoji,
            trip.trip_label,
            trip.souvenir_label,
            rarity_label(trip.rarity)
        ));
    }
    if let Some(study) = &report.study {
        parts.push(format!(
            "{}上完第{}节（{}）",
            study.subject_label, study.lesson, study.gains
        ));
    }
    if let Some(interest) = &report.interest {
        let mut text = format!(
            "{} 学完{}：{} +{}",
            interest.emoji, interest.label, interest.trait_label, interest.gain
        );
        if interest.certified {
            text.push_str(&format!("，拿到{}", interest.certificate));
        }
        parts.push(text);
    }
    if let Some(work) = &report.work {
        parts.push(format!(
            "{}回来：+{}🪙 · 饱食{} · 清洁{}",
            work.job_label, work.coins, work.satiety, work.cleanliness
        ));
    }
    if let Some(fish) = &report.fish {
        parts.push(format!("自动钓鱼收 {} 条（{}）", fish.count, fish.label));
    }
    if report.satiety_lost > 0 {
        parts.push(format!("饱食 -{}", report.satiety_lost));
    }
    if report.happiness_lost > 0 {
        parts.push(format!("心情 -{}", report.happiness_lost));
    }
    let lead = if report.elapsed_ms >= 60_000 {
        format!("离开 {} 分钟", report.elapsed_ms / 60_000)
    } else if report.elapsed_ms >= 1_000 {
        format!("离开 {} 秒", report.elapsed_ms / 1_000)
    } else {
        "回来".to_string()
    };
    format!("{lead}：{}", parts.join(" · "))
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

fn set_skin_in_save(save: &mut NativeSave, key: &str) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("skin".to_string(), Value::String(key.to_string()));
    }
}

fn set_extension_enabled_in_save(save: &mut NativeSave, key: &str, on: bool) {
    if let Some(owner) = save.owner.as_object_mut() {
        let mut values = owner
            .get("extensions")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        values.insert(key.to_string(), Value::Bool(on));
        owner.insert("extensions".to_string(), Value::Object(values));
    }
}

fn set_extension_installed_in_save(save: &mut NativeSave, key: &str, installed: bool) {
    if let Some(owner) = save.owner.as_object_mut() {
        let mut removed: Vec<String> = owner
            .get("extensionsRemoved")
            .and_then(Value::as_array)
            .map(|entries| {
                entries
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let mut values = owner
            .get("extensions")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        if installed {
            removed.retain(|entry| entry != key);
            values.insert(key.to_string(), Value::Bool(true));
        } else {
            if !removed.iter().any(|entry| entry == key) {
                removed.push(key.to_string());
            }
            values.remove(key);
        }
        owner.insert(
            "extensionsRemoved".to_string(),
            Value::Array(removed.into_iter().map(Value::String).collect()),
        );
        owner.insert("extensions".to_string(), Value::Object(values));
    }
}

fn update_time_scale_field(save: &mut NativeSave, scale: u8) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("timeScale".to_string(), Value::from(f64::from(scale)));
    }
}

fn update_panel_scale_field(save: &mut NativeSave, scale: u8) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("panelScale".to_string(), Value::from(scale));
    }
}

fn update_bubble_scale_field(save: &mut NativeSave, scale: u8) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("bubbleScale".to_string(), Value::from(scale));
    }
}

fn update_fish_bag_cap_field(save: &mut NativeSave, cap: usize) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("fishBagCap".to_string(), Value::from(cap));
    }
}

fn update_scene_scale_field(save: &mut NativeSave, scale: u8) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("sceneScale".to_string(), Value::from(scale));
    }
}

fn update_window_position_field(save: &mut NativeSave, x: i32, y: i32) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("windowX".to_string(), Value::from(x));
        pig.insert("windowY".to_string(), Value::from(y));
    }
}

fn read_window_position(path: &Path) -> Option<(f32, f32)> {
    let value: serde_json::Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    let pig = value.get("pig")?;
    let x = pig.get("windowX")?.as_i64()? as f32;
    let y = pig.get("windowY")?.as_i64()? as f32;
    Some((x, y))
}

fn update_quiet_field(save: &mut NativeSave, on: bool) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("quiet".to_string(), Value::Bool(on));
    }
}

fn update_notify_enabled_field(save: &mut NativeSave, on: bool) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("notifyEnabled".to_string(), Value::Bool(on));
    }
}

fn update_notify_quiet_field(save: &mut NativeSave, value: &str) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("notifyQuiet".to_string(), Value::String(value.to_string()));
    }
}

fn update_notify_interval_field(save: &mut NativeSave, seconds: u64) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("notifyIntervalSecs".to_string(), Value::from(seconds));
    }
}

fn update_sound_field(save: &mut NativeSave, on: bool) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("soundOn".to_string(), Value::Bool(on));
    }
}

fn update_offline_feed_field(save: &mut NativeSave, on: bool) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("isOfflineFeedEnabled".to_string(), Value::Bool(on));
    }
}

fn update_card_field(save: &mut NativeSave, field: CardField, text: &str) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert(field.key().to_string(), Value::String(text.to_string()));
    }
}

fn extension_card(
    emoji: &'static str,
    label: &'static str,
    description: &'static str,
    installed: bool,
    control: impl IntoElement,
) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .py(px(7.))
        .border_b(px(1.5))
        .border_color(rgb(theme::BORDER_LIGHT))
        .border_dashed()
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(34.))
                .rounded(px(10.))
                .bg(if installed {
                    rgb(TileColor::Purple.hex())
                } else {
                    rgb(theme::BG_DISABLED)
                })
                .opacity(if installed { 1. } else { 0.5 })
                .child(div().text_size(px(18.)).child(emoji)),
        )
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .child(
                            div()
                                .text_size(px(11.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(theme::TEXT))
                                .child(label),
                        )
                        .child(
                            div()
                                .text_size(px(9.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme::TEXT_2))
                                .child("内置"),
                        ),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(9.5))
                        .line_height(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_2))
                        .child(description),
                ),
        )
        .child(control)
}

fn sell_souvenir_change(
    coins: i64,
    souvenirs: &Value,
    index: usize,
) -> Result<(i64, Value, &'static str, &'static str, i64), String> {
    let list = souvenirs
        .as_array()
        .ok_or_else(|| "没有可卖的纪念品".to_string())?;
    let entry = list
        .get(index)
        .ok_or_else(|| "没有这件纪念品".to_string())?;
    let key = entry
        .as_str()
        .or_else(|| entry.get("key").and_then(Value::as_str))
        .ok_or_else(|| "纪念品没有 key".to_string())?;
    let (_, catalog) = souvenir_by_key(key).ok_or_else(|| "纪念品不在目录中".to_string())?;
    let mut next = list.clone();
    next.remove(index);
    Ok((
        coins + catalog.price,
        Value::Array(next),
        catalog.label,
        catalog.emoji,
        catalog.price,
    ))
}

fn travel_block_reason(
    trip: &piggy_core::travel::Trip,
    coins: i64,
    satiety: u8,
    health: u8,
    astronaut_unlocked: bool,
    active: bool,
) -> Option<String> {
    if active {
        return Some("旅途中".to_string());
    }
    if !trip.requires.is_empty() && trip.requires == "当过宇航员" && !astronaut_unlocked {
        return Some("需 当过宇航员".to_string());
    }
    if health <= 1 {
        return Some("健康太弱".to_string());
    }
    if satiety < 15 {
        return Some("太饿了".to_string());
    }
    if coins < trip.cost {
        return Some(format!("差{}🪙", trip.cost - coins));
    }
    None
}

fn work_block_reason(
    job: &Job,
    level: u32,
    lessons: &Value,
    interests: &Value,
    satiety: u8,
    health: u8,
) -> Option<String> {
    if health <= 1 {
        return Some("健康太弱".to_string());
    }
    if satiety < 15 {
        return Some("太饿了".to_string());
    }
    if level < job.level {
        return Some(format!("需 Lv.{}", job.level));
    }
    for (subject_key, need) in job.lessons {
        let have = lessons
            .get(*subject_key)
            .and_then(Value::as_u64)
            .unwrap_or(0);
        if have < u64::from(*need) {
            let label = SUBJECTS
                .iter()
                .find(|subject| subject.key == *subject_key)
                .map(|subject| subject.label)
                .unwrap_or(subject_key);
            return Some(format!("{label} {need} 节"));
        }
    }
    if let Some(every) = job.every {
        let reached = SUBJECTS
            .iter()
            .filter(|subject| {
                lessons
                    .get(subject.key)
                    .and_then(Value::as_u64)
                    .unwrap_or(0)
                    >= u64::from(every)
            })
            .count();
        if reached < SUBJECTS.len() {
            return Some(format!("九门各 {every} 节"));
        }
    }
    if let Some((count, need)) = job.any_of {
        let reached = SUBJECTS
            .iter()
            .filter(|subject| {
                lessons
                    .get(subject.key)
                    .and_then(Value::as_u64)
                    .unwrap_or(0)
                    >= u64::from(need)
            })
            .count();
        if reached < count as usize {
            return Some(format!("任意 {count} 门各 {need} 节"));
        }
    }
    if let Some(certificate) = job.certificate {
        let have = interests
            .get(certificate)
            .and_then(Value::as_u64)
            .unwrap_or(0);
        if have < 5 {
            return Some(format!("证书 {certificate}"));
        }
    }
    None
}

fn interest_block_reason(
    coins: i64,
    cost: i64,
    satiety: u8,
    health: u8,
    active: bool,
) -> Option<&'static str> {
    if active {
        Some("学习中")
    } else if health <= 1 {
        Some("健康太弱")
    } else if satiety < 15 {
        Some("太饿了")
    } else if coins < cost {
        Some("金币不足")
    } else {
        None
    }
}

fn study_block_reason(
    coins: i64,
    tuition: i64,
    satiety: u8,
    health: u8,
    dead: bool,
    studying: bool,
) -> Option<&'static str> {
    if studying {
        Some("上课中")
    } else if dead {
        Some("猪不在了")
    } else if health <= 1 {
        Some("健康太弱")
    } else if satiety < 15 {
        Some("太饿了")
    } else if coins < tuition {
        Some("金币不足")
    } else {
        None
    }
}

fn pomodoro_reward(coins: i64, happiness: u8) -> (i64, u8) {
    (coins + 8, (happiness + 6).min(100))
}

fn current_day_key(now_ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(now_ms)
        .map(|time| time.with_timezone(&Local).format("%Y-%m-%d").to_string())
        .unwrap_or_else(|| "1970-01-01".to_string())
}

fn pomodoro_from_save(save: Option<&NativeSave>, now_ms: i64) -> PomodoroState {
    let mut state = PomodoroState {
        day: current_day_key(now_ms),
        ..PomodoroState::default()
    };
    let Some(save) = save else {
        return state;
    };
    let Some(pig) = save.pig.as_object() else {
        return state;
    };
    if pig.get("pomodoroDay").and_then(Value::as_str) == Some(state.day.as_str()) {
        state.done_today = pig
            .get("pomodoroDone")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            .min(999) as u32;
    }
    let end_ms = pig.get("pomodoroRestEndsAtMs").and_then(Value::as_i64);
    let remaining = pig
        .get("pomodoroRestRemainingSecs")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if let Some(end_ms) = end_ms {
        if end_ms > now_ms {
            state.break_ends_at_ms = Some(end_ms);
            state.break_ends_at =
                Some(Instant::now() + Duration::from_millis((end_ms - now_ms) as u64));
        }
    } else if remaining > 0 {
        state.break_ends_at_ms = Some(now_ms + (remaining as i64) * 1000);
        state.break_ends_at = Some(Instant::now() + Duration::from_secs(remaining));
    }
    state
}

fn pomodoro_work_seconds(minutes: u32) -> u64 {
    pomodoro_work_seconds_with(
        minutes,
        std::env::var("PIGGY_POMODORO_TEST_SECONDS")
            .ok()
            .and_then(|value| value.parse::<u64>().ok()),
    )
}

fn pomodoro_work_seconds_with(minutes: u32, override_seconds: Option<u64>) -> u64 {
    override_seconds
        .filter(|seconds| *seconds > 0)
        .unwrap_or(u64::from(minutes) * 60)
}

fn pomodoro_break_seconds() -> u64 {
    pomodoro_break_seconds_with(
        std::env::var("PIGGY_POMODORO_TEST_BREAK_SECONDS")
            .ok()
            .and_then(|value| value.parse::<u64>().ok()),
    )
}

fn pomodoro_break_seconds_with(override_seconds: Option<u64>) -> u64 {
    override_seconds
        .filter(|seconds| *seconds > 0)
        .unwrap_or(u64::from(POMODORO_BREAK_MINUTES) * 60)
}

fn rarity_label(rarity: &str) -> &'static str {
    match rarity {
        "common" => "普通",
        "uncommon" => "少见",
        "rare" => "稀有",
        "legend" => "传说",
        _ => "未知",
    }
}

fn dex_section_tile(section: DexSection, got: usize, total: usize) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(3.))
        .min_w_0()
        .cursor_pointer()
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(56.))
                .rounded(px(15.))
                .bg(rgb(section.color().hex()))
                .shadow(vec![theme::tile_shadow(3.)])
                .child(
                    div()
                        .text_size(px(26.))
                        .line_height(px(28.))
                        .child(section.emoji()),
                ),
        )
        .child(
            div()
                .w_full()
                .truncate()
                .text_center()
                .text_size(px(10.5))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(section.label()),
        )
        .child(
            div()
                .text_size(px(9.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::TEXT_2))
                .child(if total == 0 {
                    "等待收录".to_string()
                } else {
                    format!("{got}/{total}")
                }),
        )
}

fn dex_entry_tile(entry: &DexEntry, acquired: Option<i64>, section: DexSection) -> Div {
    let unlocked = acquired.is_some();
    let mut square = div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .size(px(56.))
        .rounded(px(15.))
        .bg(rgb(section.color().hex()))
        .shadow(vec![theme::tile_shadow(3.)]);
    if !unlocked {
        square = square.opacity(0.35);
    }
    square = square.child(
        div()
            .text_size(px(26.))
            .line_height(px(28.))
            .child(entry.emoji),
    );
    if let Some(count) = acquired
        && count > 1
    {
        square = square.child(
            div()
                .absolute()
                .top(px(-5.))
                .right(px(-6.))
                .px(px(5.))
                .py(px(2.))
                .rounded(px(8.))
                .bg(rgb(theme::PRIMARY))
                .text_size(px(9.))
                .font_weight(FontWeight::BOLD)
                .text_color(gpui::white())
                .child(format!("×{count}")),
        );
    }
    if !unlocked {
        square = square.child(
            div()
                .absolute()
                .top(px(-5.))
                .left(px(-4.))
                .px(px(4.))
                .py(px(2.))
                .rounded(px(8.))
                .bg(rgb(theme::BG_CONTENT))
                .text_size(px(9.))
                .child("🔒"),
        );
    }
    let label = if unlocked {
        entry.label.to_string()
    } else {
        format!("未知{}", section.label())
    };
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.))
        .min_w_0()
        .child(square)
        .child(
            div()
                .w_full()
                .truncate()
                .text_center()
                .text_size(px(10.5))
                .font_weight(FontWeight::BOLD)
                .text_color(if unlocked {
                    rgb(theme::TEXT)
                } else {
                    rgb(theme::TEXT_2)
                })
                .child(label),
        )
}

fn dex_live_entry_tile(emoji: &str, label: &str, count: i64, section: DexSection) -> Div {
    let mut square = div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .size(px(56.))
        .rounded(px(15.))
        .bg(rgb(section.color().hex()))
        .shadow(vec![theme::tile_shadow(3.)])
        .child(
            div()
                .text_size(px(26.))
                .line_height(px(28.))
                .child(emoji.to_string()),
        );
    if count > 1 {
        square = square.child(
            div()
                .absolute()
                .top(px(-5.))
                .right(px(-6.))
                .px(px(5.))
                .py(px(2.))
                .rounded(px(8.))
                .bg(rgb(theme::PRIMARY))
                .text_size(px(9.))
                .font_weight(FontWeight::BOLD)
                .text_color(gpui::white())
                .child(format!("×{count}")),
        );
    }
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.))
        .min_w_0()
        .child(square)
        .child(
            div()
                .w_full()
                .truncate()
                .text_center()
                .text_size(px(10.5))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(label.to_string()),
        )
}

fn shop_item_tile(item: &'static piggy_core::items::Item, owned: i64, color: TileColor) -> Div {
    let mut badge = div()
        .absolute()
        .top(px(-5.))
        .right(px(-6.))
        .px(px(5.))
        .py(px(2.))
        .rounded(px(8.))
        .bg(rgb(theme::PRIMARY))
        .text_size(px(9.))
        .font_weight(FontWeight::BOLD)
        .text_color(gpui::white());
    if owned > 0 {
        badge = badge.child(format!("×{owned}"));
    } else {
        badge = badge.opacity(0.);
    }

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(3.))
        .min_w_0()
        .cursor_pointer()
        .child(
            div()
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .size(px(56.))
                .rounded(px(15.))
                .bg(rgb(color.hex()))
                .shadow(vec![theme::tile_shadow(3.)])
                .hover(|style| style.shadow(vec![theme::tile_shadow(5.)]))
                .child(
                    div()
                        .text_size(px(26.))
                        .line_height(px(28.))
                        .child(item.emoji),
                )
                .child(badge),
        )
        .child(
            div()
                .w_full()
                .truncate()
                .text_center()
                .text_size(px(10.5))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(item.label),
        )
        .child(
            div()
                .text_size(px(9.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::TEXT_2))
                .child(format!("{} 🪙", item.price)),
        )
}

fn birthday_from_born_at(born_at_ms: i64) -> Option<(u8, u8)> {
    if born_at_ms <= 0 {
        return None;
    }
    let utc = chrono::DateTime::from_timestamp_millis(born_at_ms)?;
    let local = utc.with_timezone(&Local);
    Some((
        u8::try_from(local.month()).ok()?,
        u8::try_from(local.day()).ok()?,
    ))
}

fn born_at_age_days(born_at_ms: i64) -> i64 {
    if born_at_ms <= 0 {
        return 0;
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0);
    (now - born_at_ms).max(0) / 86_400_000
}

/// Map a committed panel change to the scene reaction it should trigger.
fn scene_event_kind(change: &PendingChange, view: &PanelView) -> Option<&'static str> {
    match change {
        PendingChange::Pet(_) => Some("petted"),
        PendingChange::Bag {
            satiety,
            happiness,
            cleanliness,
            ..
        } => {
            if *satiety > view.satiety {
                Some("fed")
            } else if *cleanliness > view.cleanliness {
                Some("bathed")
            } else if *happiness > view.happiness {
                Some("played")
            } else {
                None
            }
        }
        PendingChange::FishCatch { .. } | PendingChange::AutoFishCatch { .. } => Some("fished"),
        PendingChange::Travel { .. } => Some("traveled"),
        PendingChange::SellSouvenir { .. } => Some("sold"),
        PendingChange::Pomodoro { .. } => Some("focused"),
        PendingChange::Skin(_) => Some("dressed"),
        _ => None,
    }
}

fn stats_since_ms(range: StatsRange, now_ms: i64) -> i64 {
    let now = chrono::DateTime::from_timestamp_millis(now_ms)
        .map(|time| time.with_timezone(&Local))
        .unwrap_or_else(Local::now);
    let start = match range {
        StatsRange::Day => now.date_naive() - chrono::Duration::days(6),
        StatsRange::Week => {
            let week_start = now.date_naive()
                - chrono::Duration::days(i64::from(now.weekday().num_days_from_monday()));
            week_start - chrono::Duration::weeks(7)
        }
        StatsRange::Month => {
            let mut year = now.year();
            let mut month = now.month() as i32 - 5;
            while month <= 0 {
                month += 12;
                year -= 1;
            }
            chrono::NaiveDate::from_ymd_opt(year, month as u32, 1)
                .unwrap_or_else(|| now.date_naive())
        }
    };
    Local
        .from_local_datetime(&start.and_hms_opt(0, 0, 0).unwrap())
        .single()
        .map(|time| time.timestamp_millis())
        .unwrap_or(now_ms)
}

fn coin_history_buckets(
    save: &Option<NativeSave>,
    range: StatsRange,
    now_ms: i64,
) -> Vec<(String, i64, i64)> {
    let now = chrono::DateTime::from_timestamp_millis(now_ms)
        .map(|time| time.with_timezone(&Local).date_naive())
        .unwrap_or_else(|| Local::now().date_naive());
    let mut map: std::collections::HashMap<chrono::NaiveDate, (i64, i64)> =
        std::collections::HashMap::new();
    if let Some(save) = save
        && let Some(history) = save
            .owner
            .get("stats")
            .and_then(|stats| stats.get("coinHistory"))
            .and_then(Value::as_array)
    {
        for entry in history {
            let Some(at) = entry.get("at").and_then(Value::as_i64) else {
                continue;
            };
            let Some(delta) = entry.get("delta").and_then(Value::as_i64) else {
                continue;
            };
            let Some(time) = chrono::DateTime::from_timestamp_millis(at) else {
                continue;
            };
            let date = time.with_timezone(&Local).date_naive();
            let bucket = match range {
                StatsRange::Day => date,
                StatsRange::Week => {
                    date - chrono::Duration::days(i64::from(date.weekday().num_days_from_monday()))
                }
                StatsRange::Month => {
                    chrono::NaiveDate::from_ymd_opt(date.year(), date.month(), 1).unwrap_or(date)
                }
            };
            let slot = map.entry(bucket).or_default();
            if delta >= 0 {
                slot.0 += delta;
            } else {
                slot.1 += -delta;
            }
        }
    }
    let mut out = Vec::new();
    match range {
        StatsRange::Day => {
            for offset in (0..7).rev() {
                let date = now - chrono::Duration::days(offset);
                let (income, expense) = map.get(&date).copied().unwrap_or((0, 0));
                out.push((date.format("%m-%d").to_string(), income, expense));
            }
        }
        StatsRange::Week => {
            let this_week =
                now - chrono::Duration::days(i64::from(now.weekday().num_days_from_monday()));
            for offset in (0..8).rev() {
                let week = this_week - chrono::Duration::weeks(offset);
                let (income, expense) = map.get(&week).copied().unwrap_or((0, 0));
                out.push((week.format("%m-%d").to_string(), income, expense));
            }
        }
        StatsRange::Month => {
            let mut months = Vec::new();
            let mut year = now.year();
            let mut month = now.month() as i32;
            for _ in 0..6 {
                months.push(chrono::NaiveDate::from_ymd_opt(year, month as u32, 1).unwrap_or(now));
                month -= 1;
                if month == 0 {
                    month = 12;
                    year -= 1;
                }
            }
            for date in months.into_iter().rev() {
                let (income, expense) = map.get(&date).copied().unwrap_or((0, 0));
                out.push((date.format("%m月").to_string(), income, expense));
            }
        }
    }
    out
}

fn stats_coin_chart(entries: &[(String, i64, i64)]) -> Div {
    let max = entries
        .iter()
        .map(|(_, income, expense)| (*income).max(*expense))
        .max()
        .unwrap_or(1)
        .max(1) as f32;
    let mut chart = div().flex().items_end().justify_between().h(px(66.));
    for (label, income, expense) in entries {
        let income_h = ((*income as f32 / max) * 48.).max(2.);
        let expense_h = ((*expense as f32 / max) * 48.).max(2.);
        chart = chart.child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(2.))
                .child(
                    div()
                        .flex()
                        .items_end()
                        .gap(px(1.))
                        .child(
                            div()
                                .w(px(7.))
                                .h(px(income_h))
                                .rounded(px(2.))
                                .bg(rgb(theme::PRIMARY)),
                        )
                        .child(
                            div()
                                .w(px(7.))
                                .h(px(expense_h))
                                .rounded(px(2.))
                                .bg(rgb(TileColor::Red.hex())),
                        ),
                )
                .child(
                    div()
                        .text_size(px(7.))
                        .text_color(rgb(theme::TEXT_2))
                        .child(label.clone()),
                ),
        );
    }
    chart
}

fn stats_size_chart(buckets: [i64; 6]) -> Div {
    const LABELS: [&str; 6] = ["0-20", "20-40", "40-60", "60-80", "80-100", "100+"];
    let max = buckets.iter().copied().max().unwrap_or(1).max(1) as f32;
    let mut chart = div().flex().items_end().justify_between().h(px(66.));
    for (index, count) in buckets.iter().enumerate() {
        let height = ((*count as f32 / max) * 48.).max(2.);
        chart = chart.child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(2.))
                .child(
                    div()
                        .w(px(14.))
                        .h(px(height))
                        .rounded(px(3.))
                        .bg(rgb(TileColor::Blue.hex())),
                )
                .child(
                    div()
                        .text_size(px(6.5))
                        .text_color(rgb(theme::TEXT_2))
                        .child(LABELS[index]),
                ),
        );
    }
    chart
}

fn onboarding_progress(save: Option<&NativeSave>, view: &PanelView) -> (u8, String, String) {
    if let Some(save) = save
        && !view.onboarding_done
    {
        let step = save
            .pig
            .get("onboardingStep")
            .and_then(Value::as_u64)
            .map(|step| (step as u8).min(2))
            .unwrap_or(0);
        let name = save
            .pig
            .get("onboardingName")
            .and_then(Value::as_str)
            .filter(|name| !name.trim().is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| view.name.clone());
        let skin = save
            .pig
            .get("onboardingSkin")
            .and_then(Value::as_str)
            .filter(|skin| !skin.trim().is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| view.current_skin.clone());
        (step, name, skin)
    } else {
        (0, view.name.clone(), view.current_skin.clone())
    }
}

fn update_onboarding_progress_field(save: &mut NativeSave, step: u8, name: &str, skin: &str) {
    let pig = save.pig.as_object_mut().expect("pig object");
    pig.insert("onboardingStep".to_string(), Value::from(step));
    pig.insert(
        "onboardingName".to_string(),
        Value::String(name.to_string()),
    );
    pig.insert(
        "onboardingSkin".to_string(),
        Value::String(skin.to_string()),
    );
}

fn update_onboarding_field(save: &mut NativeSave, name: &str, skin: &str) {
    let pig = save.pig.as_object_mut().expect("pig object");
    pig.insert("name".to_string(), Value::String(name.to_string()));
    pig.insert("skin".to_string(), Value::String(skin.to_string()));
    pig.insert("onboardingDone".to_string(), Value::Bool(true));
    pig.remove("onboardingStep");
    pig.remove("onboardingName");
    pig.remove("onboardingSkin");
}

fn record_status_sample(save: &mut NativeSave, now: i64) {
    let Some(pig) = save.pig.as_object() else {
        return;
    };
    let satiety = pig.get("satiety").and_then(Value::as_u64).unwrap_or(0) as u8;
    let happiness = pig.get("happiness").and_then(Value::as_u64).unwrap_or(0) as u8;
    let cleanliness = pig.get("cleanliness").and_then(Value::as_u64).unwrap_or(0) as u8;
    let Some(owner) = save.owner.as_object_mut() else {
        return;
    };
    let mut stats = owner
        .get("stats")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let mut history = stats
        .get("statusHistory")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let last = history.last();
    let last_at = last
        .and_then(|entry| entry.get("at"))
        .and_then(Value::as_i64)
        .unwrap_or(0);
    let last_values = last.map(|entry| {
        (
            entry.get("satiety").and_then(Value::as_u64).unwrap_or(0) as u8,
            entry.get("happiness").and_then(Value::as_u64).unwrap_or(0) as u8,
            entry
                .get("cleanliness")
                .and_then(Value::as_u64)
                .unwrap_or(0) as u8,
        )
    });
    if last_values == Some((satiety, happiness, cleanliness))
        && now.saturating_sub(last_at) < 5 * 60_000
    {
        return;
    }
    history.push(serde_json::json!({
        "at": now,
        "satiety": satiety,
        "happiness": happiness,
        "cleanliness": cleanliness,
    }));
    if history.len() > 500 {
        let keep = history.split_off(history.len() - 500);
        history = keep;
    }
    stats.insert("statusHistory".to_string(), Value::Array(history));
    owner.insert("stats".to_string(), Value::Object(stats));
}

fn status_history_hourly(save: &Option<NativeSave>, now: i64) -> Option<Vec<[u8; 3]>> {
    let save = save.as_ref()?;
    let history = save
        .owner
        .get("stats")
        .and_then(|stats| stats.get("statusHistory"))
        .and_then(Value::as_array)?;
    let mut samples = Vec::new();
    for entry in history {
        let Some(at) = entry.get("at").and_then(Value::as_i64) else {
            continue;
        };
        if at > now || now.saturating_sub(at) > 24 * 3_600_000 {
            continue;
        }
        samples.push((
            at,
            [
                entry.get("satiety").and_then(Value::as_u64).unwrap_or(0) as u8,
                entry.get("happiness").and_then(Value::as_u64).unwrap_or(0) as u8,
                entry
                    .get("cleanliness")
                    .and_then(Value::as_u64)
                    .unwrap_or(0) as u8,
            ],
        ));
    }
    if samples.is_empty() {
        return None;
    }
    samples.sort_by_key(|(at, _)| *at);
    let now_hour = now.div_euclid(3_600_000);
    let start_hour = now_hour - 23;
    let mut slots: [Option<[u8; 3]>; 24] = [None; 24];
    for (at, values) in samples {
        let hour = at.div_euclid(3_600_000);
        if hour >= start_hour && hour <= now_hour {
            slots[(hour - start_hour) as usize] = Some(values);
        }
    }
    let first = slots.iter().flatten().next().copied();
    let mut out = Vec::with_capacity(24);
    let mut last = first;
    for slot in slots {
        if let Some(values) = slot {
            last = Some(values);
        }
        out.push(last.unwrap_or([0, 0, 0]));
    }
    Some(out)
}

/// Track every coin delta that goes through the single save path.
fn record_coin_stats(
    candidate: &mut NativeSave,
    previous: &Option<NativeSave>,
    previous_coins: i64,
    now: i64,
) {
    let new_coins = candidate
        .owner
        .get("coins")
        .and_then(Value::as_i64)
        .unwrap_or(previous_coins);
    let delta = new_coins - previous_coins;
    if delta == 0 {
        return;
    }
    let old_stats = previous
        .as_ref()
        .and_then(|save| save.owner.get("stats"))
        .cloned()
        .unwrap_or_else(|| Value::Object(Default::default()));
    let income = old_stats
        .get("coinIncome")
        .or_else(|| old_stats.get("coinsEarned"))
        .and_then(Value::as_i64)
        .unwrap_or(0)
        + delta.max(0);
    let expense = old_stats
        .get("coinExpense")
        .and_then(Value::as_i64)
        .unwrap_or(0)
        + (-delta).max(0);
    let Some(owner) = candidate.owner.as_object_mut() else {
        return;
    };
    let mut stats = owner
        .get("stats")
        .filter(|stats| stats.is_object())
        .cloned()
        .unwrap_or_else(|| Value::Object(Default::default()));
    if let Some(stats) = stats.as_object_mut() {
        stats.insert("coinIncome".to_string(), Value::from(income));
        stats.insert("coinExpense".to_string(), Value::from(expense));
        let mut history = old_stats
            .get("coinHistory")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        history.push(serde_json::json!({"at": now, "delta": delta}));
        if history.len() > 500 {
            let keep = history.split_off(history.len() - 500);
            history = keep;
        }
        stats.insert("coinHistory".to_string(), Value::Array(history));
        owner.insert("stats".to_string(), Value::Object(stats.clone()));
    }
}

/// Write a small support report next to the save; never includes save contents.
fn write_diagnostics(
    root: &Path,
    save: Option<&piggy_core::save::NativeSave>,
    backup_count: usize,
    update_status: Option<&str>,
) -> std::io::Result<PathBuf> {
    let report = serde_json::json!({
        "version": piggy_core::VERSION,
        "generated_at_ms": now_ms(),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "save_schema": save.map(|save| save.schema_version),
        "save_format": save.map(|save| save.format.clone()),
        "backups": backup_count,
        "update_status": update_status,
    });
    std::fs::create_dir_all(root)?;
    let path = root.join("piggy.diagnostics.json");
    let temp = path.with_extension(format!("tmp-{}", std::process::id()));
    std::fs::write(&temp, serde_json::to_vec_pretty(&report)?)?;
    std::fs::rename(&temp, &path)?;
    Ok(path)
}

/// Update source: HTTP(S) URL or a local manifest path.
fn update_source() -> Result<String, String> {
    if let Ok(url) = std::env::var("PIGGY_UPDATE_URL") {
        return Ok(url);
    }
    if let Some(path) = std::env::var_os("PIGGY_UPDATE_MANIFEST") {
        return Ok(PathBuf::from(path).display().to_string());
    }
    save_root()
        .map(|root| root.join("piggy.update.json").display().to_string())
        .ok_or_else(|| "未找到存档目录，无法检查更新".to_string())
}

fn http_get_bytes(url: &str) -> Result<Vec<u8>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .into();
    let mut response = agent
        .get(url)
        .call()
        .map_err(|error| format!("HTTP 请求失败：{error}"))?;
    response
        .body_mut()
        .read_to_vec()
        .map_err(|error| format!("读取响应失败：{error}"))
}

fn read_update_source(source: &str) -> Result<Vec<u8>, String> {
    if source.starts_with("http://") || source.starts_with("https://") {
        http_get_bytes(source)
    } else {
        std::fs::read(source).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                "更新源未配置".to_string()
            } else {
                format!("读取更新源失败：{error}")
            }
        })
    }
}

/// Fetch and parse the manifest; `None` means up to date.
fn fetch_update_manifest() -> Result<Option<piggy_core::update::UpdateManifest>, String> {
    let source = update_source()?;
    let bytes = read_update_source(&source)?;
    let manifest = piggy_core::update::check_manifest(&bytes, piggy_core::VERSION)
        .map_err(|_| "更新源格式错误".to_string())?;
    if let Some(manifest) = &manifest {
        let key = update_public_key()?;
        piggy_core::update::verify_manifest_signature(manifest, &key)?;
        if manifest.channel.as_deref() != Some("stable") {
            return Err("更新清单不是稳定发布通道，已忽略".to_string());
        }
        let expected_tag = format!("v{}", version_key(&manifest.version));
        if manifest.tag.as_deref() != Some(expected_tag.as_str()) {
            return Err("更新清单 tag 与版本不一致".to_string());
        }
    }
    Ok(manifest)
}

/// Trusted Ed25519 key for update manifests.
///
/// Order: environment hex, environment file, `<save>/piggy.update.pub`,
/// `<exe dir>/piggy.update.pub`. Release builds should ship the file next to
/// the panel; the env override exists for local probes.
fn update_public_key() -> Result<String, String> {
    if let Ok(value) = std::env::var("PIGGY_UPDATE_PUBKEY") {
        let value = value.trim();
        if !value.is_empty() {
            return Ok(value.to_string());
        }
    }
    if let Some(path) = std::env::var_os("PIGGY_UPDATE_PUBKEY_FILE") {
        let text =
            std::fs::read_to_string(&path).map_err(|error| format!("读取更新公钥失败：{error}"))?;
        let text = text.trim();
        if !text.is_empty() {
            return Ok(text.to_string());
        }
    }
    let mut candidates = Vec::new();
    if let Some(root) = save_root() {
        candidates.push(root.join("piggy.update.pub"));
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join("piggy.update.pub"));
    }
    for path in candidates {
        if let Ok(text) = std::fs::read_to_string(&path) {
            let text = text.trim();
            if !text.is_empty() {
                return Ok(text.to_string());
            }
        }
    }
    Err("未配置更新公钥（piggy.update.pub 或 PIGGY_UPDATE_PUBKEY），拒绝安装".to_string())
}

fn safe_version_name(version: &str) -> String {
    version
        .chars()
        .map(|ch| match ch {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '.' | '-' | '_' => ch,
            _ => '_',
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct UpdateRetryState {
    failed_version: String,
    attempts: u32,
    next_at: i64,
    status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct UpdateRetryResult {
    ok: bool,
    version: String,
    at: i64,
    attempts: u32,
    status: String,
}

fn retry_state_path(root: &Path) -> PathBuf {
    root.join("updates").join("retry-state.json")
}

fn retry_result_path(root: &Path) -> PathBuf {
    root.join("updates").join("retry-result.json")
}

fn write_update_json(path: &Path, value: &impl Serialize) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| format!("创建更新目录失败：{error}"))?;
    }
    let temp = path.with_extension(format!("tmp-{}", std::process::id()));
    let bytes =
        serde_json::to_vec_pretty(value).map_err(|error| format!("序列化更新状态失败：{error}"))?;
    std::fs::write(&temp, bytes).map_err(|error| format!("写入更新状态失败：{error}"))?;
    std::fs::rename(&temp, path).map_err(|error| format!("发布更新状态失败：{error}"))
}

fn update_failure_path(root: &Path) -> PathBuf {
    root.join("updates").join("install-failures.json")
}

fn read_update_failures(root: &Path) -> Option<u32> {
    let bytes = std::fs::read(update_failure_path(root)).ok()?;
    let value: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    value
        .get("count")
        .and_then(serde_json::Value::as_u64)
        .map(|count| count as u32)
}

fn write_update_failure(root: &Path, count: u32, version: &str, error: &str) -> Result<(), String> {
    write_update_json(
        &update_failure_path(root),
        &serde_json::json!({
            "count": count,
            "version": version,
            "error": error,
            "at": now_ms(),
        }),
    )
}

fn read_update_retry_state(root: &Path) -> Option<UpdateRetryState> {
    let bytes = std::fs::read(retry_state_path(root)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn read_update_retry_result(root: &Path) -> Option<UpdateRetryResult> {
    let bytes = std::fs::read(retry_result_path(root)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn retry_cancel_path(root: &Path) -> PathBuf {
    root.join("updates").join("retry-cancel")
}

/// Sleep in short chunks so a user cancel is observed promptly.
fn sleep_retry(root: &Path, millis: i64) -> bool {
    let end = now_ms().saturating_add(millis.max(0));
    loop {
        if retry_cancel_path(root).exists() {
            let _ = std::fs::remove_file(retry_cancel_path(root));
            return true;
        }
        let remaining = end.saturating_sub(now_ms());
        if remaining <= 0 {
            return false;
        }
        std::thread::sleep(Duration::from_millis(remaining.min(250) as u64));
    }
}

fn retry_delay_ms(base_ms: i64, attempts: u32) -> i64 {
    let shift = attempts.min(10);
    base_ms.saturating_mul(1i64 << shift).clamp(500, 600_000)
}

fn version_key(version: &str) -> String {
    version.trim().trim_start_matches('v').to_string()
}

/// Background retry after rollback: fetch a signed manifest that is not the
/// version that just failed, download/verify it, and leave a restart prompt.
fn run_update_retry(root: PathBuf, failed_version: String, mut attempts: u32, mut next_at: i64) {
    let base_ms = std::env::var("PIGGY_UPDATE_RETRY_MS")
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(5_000)
        .max(500);
    let failed_version = version_key(&failed_version);
    let _ = std::fs::remove_file(retry_cancel_path(&root));
    loop {
        let delay = if next_at > 0 {
            next_at.saturating_sub(now_ms()).max(0)
        } else {
            retry_delay_ms(base_ms, attempts)
        };
        let state = UpdateRetryState {
            failed_version: failed_version.clone(),
            attempts,
            next_at: now_ms().saturating_add(delay),
            status: "等待后台重试".to_string(),
        };
        let _ = write_update_json(&retry_state_path(&root), &state);
        if sleep_retry(&root, delay) {
            return;
        }
        let result = match fetch_update_manifest() {
            Ok(Some(manifest)) if version_key(&manifest.version) != failed_version => {
                if retry_cancel_path(&root).exists() {
                    let _ = std::fs::remove_file(retry_cancel_path(&root));
                    return;
                }
                match download_update(&manifest).and_then(|path| {
                    if retry_cancel_path(&root).exists() {
                        let _ = std::fs::remove_file(retry_cancel_path(&root));
                        return Err("已取消后台重试".to_string());
                    }
                    piggy_core::update::install_panel_binary(
                        &root,
                        &path,
                        &manifest.version,
                        now_ms(),
                    )
                }) {
                    Ok(installed) => {
                        let _ = std::fs::remove_file(retry_state_path(&root));
                        let _ = write_update_json(
                            &retry_result_path(&root),
                            &UpdateRetryResult {
                                ok: true,
                                version: installed.version.clone(),
                                at: now_ms(),
                                attempts,
                                status: format!(
                                    "后台已装稳定版 v{} · 校验通过 · 重启生效",
                                    installed.version
                                ),
                            },
                        );
                        return;
                    }
                    Err(error) if error == "已取消后台重试" => return,
                    Err(error) => format!("后台下载 v{} 失败：{error}", manifest.version),
                }
            }
            Ok(Some(manifest)) => {
                format!("更新源仍是启动失败版本 v{}，等待稳定版", manifest.version)
            }
            Ok(None) => "已是最新，继续等待稳定版".to_string(),
            Err(error) => format!("后台检查更新失败：{error}"),
        };
        attempts = attempts.saturating_add(1);
        next_at = now_ms().saturating_add(retry_delay_ms(base_ms, attempts));
        let state = UpdateRetryState {
            failed_version: failed_version.clone(),
            attempts,
            next_at,
            status: result.clone(),
        };
        let _ = write_update_json(&retry_state_path(&root), &state);
        let _ = write_update_json(
            &retry_result_path(&root),
            &UpdateRetryResult {
                ok: false,
                version: failed_version.clone(),
                at: now_ms(),
                attempts,
                status: result,
            },
        );
    }
}

/// Download the artifact, verify its SHA-256, then atomically publish it.
const DOWNLOAD_CANCELLED: &str = "已取消下载";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PartMeta {
    version: String,
    size: u64,
    etag: Option<String>,
    last_modified: Option<String>,
    updated_at: i64,
}

fn part_validators_match(meta: &PartMeta, etag: Option<&str>, last_modified: Option<&str>) -> bool {
    if let Some(expected) = &meta.etag {
        return etag == Some(expected.as_str());
    }
    if let Some(expected) = &meta.last_modified {
        return last_modified == Some(expected.as_str());
    }
    false
}

fn if_range_value(meta: &PartMeta) -> Option<&str> {
    meta.etag.as_deref().or(meta.last_modified.as_deref())
}

fn part_meta_path(part: &Path) -> PathBuf {
    let name = part
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("piggy.part");
    part.with_file_name(format!("{name}.meta.json"))
}

fn read_part_meta(path: &Path) -> Option<PartMeta> {
    let bytes = std::fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn write_part_meta(path: &Path, meta: &PartMeta) -> Result<(), String> {
    write_update_json(path, meta)
}

fn remove_part(part: &Path) {
    let _ = std::fs::remove_file(part);
    let _ = std::fs::remove_file(part_meta_path(part));
}

enum DownloadEvent {
    Progress(u64, u64),
    Restarted(String),
    Finished(PathBuf),
    Failed(String),
    Cancelled,
}

fn download_progress_text(version: &str, downloaded: u64, total: u64) -> String {
    let percent = if total > 0 {
        downloaded
            .saturating_mul(100)
            .checked_div(total)
            .unwrap_or(0)
            .min(100)
    } else {
        0
    };
    format!(
        "正在下载 v{version}… {percent}%（{:.1}/{:.1} MB）",
        downloaded as f64 / 1_000_000.,
        total as f64 / 1_000_000.
    )
}

fn cleanup_update_temps() {
    let Some(root) = save_root() else {
        return;
    };
    let dir = root.join("updates");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return;
    };
    let ttl_secs = std::env::var("PIGGY_UPDATE_PART_TTL_SECS")
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(7 * 24 * 60 * 60)
        .max(0);
    let now = now_ms();
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with("piggy-") && name.contains(".tmp-") {
            let _ = std::fs::remove_file(path);
        } else if name.ends_with(".part") {
            let meta = read_part_meta(&part_meta_path(&path));
            let mtime = entry
                .metadata()
                .and_then(|metadata| metadata.modified())
                .ok()
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|duration| duration.as_millis() as i64)
                .unwrap_or(0);
            let touched = meta.map(|meta| meta.updated_at).unwrap_or(mtime).max(mtime);
            if ttl_secs > 0 && now.saturating_sub(touched) > ttl_secs.saturating_mul(1000) {
                remove_part(&path);
            }
        } else if name.ends_with(".part.meta.json") {
            let part_name = name.trim_end_matches(".meta.json");
            if !dir.join(part_name).exists() {
                let _ = std::fs::remove_file(path);
            }
        }
    }
}

fn download_update(manifest: &piggy_core::update::UpdateManifest) -> Result<PathBuf, String> {
    download_update_with_progress(manifest, None, None)
}

fn download_update_with_progress(
    manifest: &piggy_core::update::UpdateManifest,
    cancel: Option<Arc<AtomicBool>>,
    progress: Option<Sender<DownloadEvent>>,
) -> Result<PathBuf, String> {
    let url = manifest
        .url
        .as_deref()
        .ok_or_else(|| "清单未提供下载地址".to_string())?;
    let expected = manifest
        .sha256
        .as_deref()
        .ok_or_else(|| "清单未提供 SHA-256".to_string())?;
    let expected_size = manifest.size.ok_or_else(|| "清单未提供大小".to_string())?;
    let version = safe_version_name(manifest.version.trim_start_matches('v'));
    let key = update_public_key()?;
    piggy_core::update::verify_manifest_signature(manifest, &key)?;
    let root = save_root().ok_or_else(|| "没有可写入的存档目录".to_string())?;
    let dir = root.join("updates");
    std::fs::create_dir_all(&dir).map_err(|error| format!("创建更新目录失败：{error}"))?;
    let path = dir.join(format!("piggy-{version}.bin"));
    let temp = dir.join(format!("piggy-{version}.part"));
    let meta_path = part_meta_path(&temp);
    cleanup_update_temps();
    let mut meta = read_part_meta(&meta_path);
    let mut resume = std::fs::metadata(&temp).map(|meta| meta.len()).unwrap_or(0);
    if resume > expected_size {
        remove_part(&temp);
        resume = 0;
        meta = None;
    }
    let mut restart_reason: Option<String> = None;
    if resume > 0
        && meta
            .as_ref()
            .is_none_or(|meta| meta.version != version || meta.size != expected_size)
    {
        remove_part(&temp);
        resume = 0;
        meta = None;
        restart_reason = Some("断点校验信息缺失，已整包重下".to_string());
    }

    if url.starts_with("http://") || url.starts_with("https://") {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(120)))
            .build()
            .into();
        if resume > 0 {
            let validators = meta
                .as_ref()
                .and_then(|meta| meta.etag.clone().or_else(|| meta.last_modified.clone()));
            if validators.is_none() {
                remove_part(&temp);
                resume = 0;
                restart_reason = Some("断点缺少 ETag/Last-Modified，已整包重下".to_string());
            } else {
                match agent.head(url).call() {
                    Ok(head) => {
                        let head_etag = head
                            .headers()
                            .get("etag")
                            .and_then(|value| value.to_str().ok())
                            .map(str::to_string);
                        let head_modified = head
                            .headers()
                            .get("last-modified")
                            .and_then(|value| value.to_str().ok())
                            .map(str::to_string);
                        let changed = meta.as_ref().is_some_and(|meta| {
                            !part_validators_match(
                                meta,
                                head_etag.as_deref(),
                                head_modified.as_deref(),
                            )
                        });
                        if changed {
                            remove_part(&temp);
                            resume = 0;
                            restart_reason = Some("服务端文件已变化，已丢弃断点重下".to_string());
                        }
                    }
                    Err(_) => {
                        remove_part(&temp);
                        resume = 0;
                        restart_reason = Some("无法校验断点，已整包重下".to_string());
                    }
                }
            }
        }
        if let (Some(reason), Some(tx)) = (&restart_reason, &progress) {
            let _ = tx.send(DownloadEvent::Restarted(reason.clone()));
        }

        let mut request = agent.get(url);
        if resume > 0 {
            request = request.header("Range", format!("bytes={resume}-"));
            if let Some(value) = meta.as_ref().and_then(if_range_value) {
                request = request.header("If-Range", value);
            }
        }
        let mut response = request
            .call()
            .map_err(|error| format!("HTTP 请求失败：{error}"))?;
        let status = response.status().as_u16();
        let response_etag = response
            .headers()
            .get("etag")
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);
        let response_modified = response
            .headers()
            .get("last-modified")
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);
        if resume > 0 && status == 206 {
            if let Some(meta) = &meta
                && let Some(etag) = &meta.etag
                && response_etag.as_deref() != Some(etag.as_str())
            {
                remove_part(&temp);
                return Err("服务端文件已变化，已丢弃断点，请重试".to_string());
            }
        } else if resume > 0 && status == 200 {
            let changed = meta.as_ref().is_some_and(|meta| {
                !part_validators_match(meta, response_etag.as_deref(), response_modified.as_deref())
            });
            remove_part(&temp);
            resume = 0;
            restart_reason = Some(if changed {
                "服务端文件已变化，已整包重下".to_string()
            } else {
                "服务器不支持 Range，已整包重下".to_string()
            });
            if let Some(tx) = &progress {
                let _ = tx.send(DownloadEvent::Restarted(restart_reason.clone().unwrap()));
            }
        } else if status != 200 && status != 206 {
            return Err(format!("HTTP 状态异常：{status}"));
        }
        let start = if status == 206 { resume } else { 0 };
        let truncate = status != 206;
        if resume == 0 || status == 200 {
            meta = Some(PartMeta {
                version: version.clone(),
                size: expected_size,
                etag: response_etag.clone(),
                last_modified: response_modified.clone(),
                updated_at: now_ms(),
            });
            if let Some(meta) = &meta {
                let _ = write_part_meta(&meta_path, meta);
            }
        } else if let Some(meta) = &mut meta {
            meta.updated_at = now_ms();
            let _ = write_part_meta(&meta_path, meta);
        }

        let throttle_ms = update_throttle_ms();
        let copy_reader = make_copy_reader(
            &temp,
            cancel.clone(),
            progress.clone(),
            expected_size,
            throttle_ms,
        );
        let mut reader = response.body_mut().as_reader();
        if let Err(error) = copy_reader(&mut reader, start, truncate) {
            if error == DOWNLOAD_CANCELLED {
                remove_part(&temp);
            }
            return Err(error);
        }
    } else {
        if resume > 0 {
            remove_part(&temp);
        }
        let mut reader =
            std::fs::File::open(url).map_err(|error| format!("读取更新包失败：{error}"))?;
        let throttle_ms = update_throttle_ms();
        let copy_reader = make_copy_reader(
            &temp,
            cancel.clone(),
            progress.clone(),
            expected_size,
            throttle_ms,
        );
        if let Err(error) = copy_reader(&mut reader, 0, true) {
            if error == DOWNLOAD_CANCELLED {
                remove_part(&temp);
            }
            return Err(error);
        }
        meta = Some(PartMeta {
            version: version.clone(),
            size: expected_size,
            etag: None,
            last_modified: None,
            updated_at: now_ms(),
        });
        if let Some(meta) = &meta {
            let _ = write_part_meta(&meta_path, meta);
        }
    }

    let downloaded = std::fs::metadata(&temp).map(|meta| meta.len()).unwrap_or(0);
    if downloaded != expected_size {
        return Err(format!(
            "下载不完整（{downloaded}/{expected_size} 字节），可重试续传"
        ));
    }
    let bytes = std::fs::read(&temp).map_err(|error| format!("读取更新包失败：{error}"))?;
    if let Err(error) = piggy_core::update::verify_artifact(&bytes, expected_size, expected) {
        remove_part(&temp);
        return Err(error);
    }
    std::fs::rename(&temp, &path).map_err(|error| format!("落盘更新包失败：{error}"))?;
    let _ = std::fs::remove_file(part_meta_path(&temp));
    Ok(path)
}

fn update_throttle_ms() -> u64 {
    std::env::var("PIGGY_UPDATE_TEST_THROTTLE_MS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0)
        .min(1_000)
}

fn make_copy_reader(
    temp: &Path,
    cancel: Option<Arc<AtomicBool>>,
    progress: Option<Sender<DownloadEvent>>,
    expected_size: u64,
    throttle_ms: u64,
) -> impl Fn(&mut dyn Read, u64, bool) -> Result<u64, String> + '_ {
    move |reader, start, truncate| {
        let mut out = if truncate {
            std::fs::File::create(temp).map_err(|error| format!("创建下载临时文件失败：{error}"))?
        } else {
            std::fs::OpenOptions::new()
                .append(true)
                .open(temp)
                .map_err(|error| format!("打开断点临时文件失败：{error}"))?
        };
        let mut downloaded = start;
        let mut chunks = 0u64;
        let mut buffer = [0u8; 65_536];
        loop {
            if cancel
                .as_ref()
                .is_some_and(|cancel| cancel.load(Ordering::SeqCst))
            {
                return Err(DOWNLOAD_CANCELLED.to_string());
            }
            let read = reader
                .read(&mut buffer)
                .map_err(|error| format!("读取更新包失败：{error}"))?;
            if read == 0 {
                break;
            }
            out.write_all(&buffer[..read])
                .map_err(|error| format!("写入更新包失败：{error}"))?;
            downloaded = downloaded.saturating_add(read as u64);
            chunks = chunks.saturating_add(1);
            if let Some(tx) = &progress
                && (chunks.is_multiple_of(32) || downloaded >= expected_size)
            {
                let _ = tx.send(DownloadEvent::Progress(
                    downloaded.min(expected_size),
                    expected_size,
                ));
            }
            if throttle_ms > 0 {
                std::thread::sleep(Duration::from_millis(throttle_ms));
            }
        }
        out.sync_all()
            .map_err(|error| format!("同步更新包失败：{error}"))?;
        if let Some(tx) = &progress {
            let _ = tx.send(DownloadEvent::Progress(
                downloaded.min(expected_size),
                expected_size,
            ));
        }
        Ok(downloaded)
    }
}

fn event_window_ms() -> i64 {
    std::env::var("PIGGY_EVENT_WINDOW_SECS")
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(60)
        .max(1)
        * 1000
}

fn panel_action_cooldown_ms() -> i64 {
    std::env::var("PIGGY_PANEL_ACTION_COOLDOWN_MS")
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .or_else(|| {
            std::env::var("PIGGY_ACTION_COOLDOWN_MS")
                .ok()
                .and_then(|value| value.parse::<i64>().ok())
        })
        .unwrap_or(800)
        .max(0)
}

fn action_allowed(last_ms: i64, now_ms: i64, cooldown_ms: i64) -> bool {
    last_ms == 0 || now_ms.saturating_sub(last_ms) >= cooldown_ms
}

fn read_ping_from(path: &Path) -> Option<(i64, String, i64, String, String)> {
    let value: serde_json::Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    let seq = value.get("seq")?.as_i64()?;
    let kind = value
        .get("kind")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("clicked")
        .to_string();
    let ts = value.get("ts")?.as_i64()?;
    let nonce = value
        .get("nonce")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string();
    let signature = value
        .get("sig")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string();
    Some((seq, kind, ts, nonce, signature))
}

fn read_scene_ping() -> Option<(i64, String, i64, String, String)> {
    read_ping_from(&save_root()?.join("piggy.scene-ping.json"))
}

/// Clean the lock before exiting on SIGTERM/SIGINT. `flock` would release on
/// process death anyway, but removing the file keeps the scene's view tidy.
fn install_sigterm_cleanup(root: PathBuf) {
    static INSTALL: std::sync::Once = std::sync::Once::new();
    INSTALL.call_once(|| {
        #[cfg(unix)]
        {
            use signal_hook::consts::{SIGINT, SIGTERM};
            if let Ok(mut signals) = signal_hook::iterator::Signals::new([SIGTERM, SIGINT]) {
                std::thread::spawn(move || {
                    if let Some(signal) = signals.forever().next() {
                        mark_update_clean_exit();
                        piggy_core::panel_lock::cleanup_if_owned(&root, std::process::id());
                        std::process::exit(128 + signal);
                    }
                });
            }
        }
    });
}

/// Load native save, importing a legacy `state.json` when allowed and needed.
fn load_startup_save(
    store: Option<&SaveStore>,
    allow_import: bool,
    now: i64,
) -> (Option<NativeSave>, Option<String>) {
    let Some(store) = store else {
        return (None, None);
    };
    match store.read_native_with_recovery(now) {
        Ok((Some(save), Some(_))) => (
            Some(save),
            Some("存档损坏，已从备份恢复（损坏文件已留档）".to_string()),
        ),
        Ok((Some(save), None)) => (Some(save), None),
        Ok((None, _)) if allow_import && store.legacy_path().is_file() => {
            match store.import_legacy_file(now) {
                Ok(save) => (
                    Some(save),
                    Some("已从旧版 state.json 导入存档（已备份）".to_string()),
                ),
                Err(error) => (
                    None,
                    Some(format!("旧档导入失败，保留 state.json 未改动：{error}")),
                ),
            }
        }
        Ok((None, _)) if allow_import => match store.create_first_run(now) {
            Ok(save) => (Some(save), Some("已创建新存档".to_string())),
            Err(error) => (None, Some(format!("创建新存档失败：{error}"))),
        },
        Ok((None, _)) => (None, None),
        Err(error) => (None, Some(format!("存档读取失败，使用演示数据：{error}"))),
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

#[cfg(target_os = "linux")]
fn restore_window_position(x: i32, y: i32) {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{AtomEnum, ConfigureWindowAux, ConnectionExt};

    std::thread::spawn(move || {
        for _ in 0..10 {
            std::thread::sleep(Duration::from_millis(200));
            let Ok((connection, screen)) = x11rb::connect(None) else {
                return;
            };
            let root = connection.setup().roots[screen].root;
            let tree = match connection.query_tree(root) {
                Ok(cookie) => match cookie.reply() {
                    Ok(reply) => reply,
                    Err(_) => continue,
                },
                Err(_) => continue,
            };
            for window in tree.children {
                let property = match connection.get_property(
                    false,
                    window,
                    AtomEnum::WM_CLASS,
                    AtomEnum::STRING,
                    0,
                    1024,
                ) {
                    Ok(cookie) => match cookie.reply() {
                        Ok(reply) => reply,
                        Err(_) => continue,
                    },
                    Err(_) => continue,
                };
                if !property
                    .value
                    .split(|byte| *byte == 0)
                    .any(|part| part == b"piggy-panel")
                {
                    continue;
                }
                let aux = ConfigureWindowAux::new().x(x).y(y);
                let _ = connection.configure_window(window, &aux);
                let _ = connection.flush();
            }
        }
    });
}

fn update_rollback_grace_ms() -> i64 {
    std::env::var("PIGGY_UPDATE_ROLLBACK_MS")
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(10_000)
        .max(1_000)
}

/// Called by the installed binary once the panel has been constructed.
fn mark_update_healthy(root: &Path) {
    let Some(installed) = piggy_core::update::read_installed_update(root) else {
        return;
    };
    let Ok(current) = std::env::current_exe() else {
        return;
    };
    if current == installed.binary && installed.version == piggy_core::VERSION {
        let _ = piggy_core::update::mark_healthy(root, &installed, now_ms());
    }
}

fn update_watchdog_ms(name: &str, default: i64, minimum: i64) -> i64 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(default)
        .max(minimum)
}

#[cfg(target_os = "linux")]
fn process_alive(pid: u32) -> bool {
    std::path::Path::new(&format!("/proc/{pid}")).exists()
}

#[cfg(not(target_os = "linux"))]
fn process_alive(_pid: u32) -> bool {
    true
}

#[cfg(unix)]
fn kill_process(pid: u32) {
    unsafe {
        libc::kill(pid as i32, libc::SIGKILL);
    }
}

#[cfg(not(unix))]
fn kill_process(_pid: u32) {}

fn rollback_and_relaunch(
    root: &Path,
    installed: &piggy_core::update::InstalledUpdate,
    old_binary: &Path,
    reason: &str,
    pid: u32,
) {
    kill_process(pid);
    let _ = piggy_core::update::rollback_installed(root, installed, now_ms(), reason);
    if old_binary.exists() {
        let _ = std::process::Command::new(old_binary)
            .env_remove("PIGGY_UPDATE_WATCHDOG")
            .env("PIGGY_NO_UPDATE_EXEC", "1")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }
}

/// Child process that watches the exec'd update until it proves responsive.
fn run_update_watchdog() -> ! {
    let Some(root) = std::env::var_os("PIGGY_UPDATE_ROOT").map(PathBuf::from) else {
        std::process::exit(1);
    };
    let Some(version) = std::env::var_os("PIGGY_UPDATE_VERSION") else {
        std::process::exit(1);
    };
    let Some(binary) = std::env::var_os("PIGGY_UPDATE_BINARY").map(PathBuf::from) else {
        std::process::exit(1);
    };
    let Some(old_binary) = std::env::var_os("PIGGY_UPDATE_OLD_BINARY").map(PathBuf::from) else {
        std::process::exit(1);
    };
    let pid = std::env::var("PIGGY_UPDATE_TARGET_PID")
        .ok()
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(0);
    let started = std::env::var("PIGGY_UPDATE_STARTED_AT")
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or_else(now_ms);
    let installed = piggy_core::update::InstalledUpdate {
        version: version.to_string_lossy().to_string(),
        binary,
        installed_at: started,
    };
    let window = update_watchdog_ms("PIGGY_UPDATE_WATCHDOG_MS", 0, 0);
    let grace = update_watchdog_ms("PIGGY_UPDATE_STARTUP_GRACE_MS", 5_000, 500);
    let heartbeat_timeout = update_watchdog_ms("PIGGY_UPDATE_HEARTBEAT_MS", 8_000, 500);
    let deadline = if window > 0 {
        started.saturating_add(window.max(2_000))
    } else {
        i64::MAX
    };
    let grace_end = started.saturating_add(grace);
    loop {
        let now = now_ms();
        if now >= deadline {
            std::process::exit(0);
        }
        if pid == 0 || !process_alive(pid) {
            let clean = piggy_core::update::read_clean_exit(&root);
            if clean.is_some_and(|clean| {
                piggy_core::update::clean_exit_matches(&installed, &clean, started)
            }) {
                std::process::exit(0);
            }
            rollback_and_relaunch(&root, &installed, &old_binary, "启动后崩溃", pid);
            std::process::exit(0);
        }
        if now >= grace_end {
            let heartbeat = piggy_core::update::read_heartbeat(&root);
            let stale = heartbeat.is_none_or(|heartbeat| {
                heartbeat.version != installed.version
                    || heartbeat.binary != installed.binary
                    || now.saturating_sub(heartbeat.at) > heartbeat_timeout
            });
            if stale {
                rollback_and_relaunch(&root, &installed, &old_binary, "心跳超时", pid);
                std::process::exit(0);
            }
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

#[cfg(target_os = "linux")]
fn spawn_update_watchdog(
    root: &Path,
    installed: &piggy_core::update::InstalledUpdate,
    old_binary: &Path,
) {
    let _ = std::process::Command::new(old_binary)
        .env("PIGGY_UPDATE_WATCHDOG", "1")
        .env("PIGGY_UPDATE_ROOT", root)
        .env("PIGGY_UPDATE_VERSION", &installed.version)
        .env("PIGGY_UPDATE_BINARY", &installed.binary)
        .env("PIGGY_UPDATE_OLD_BINARY", old_binary)
        .env("PIGGY_UPDATE_TARGET_PID", std::process::id().to_string())
        .env("PIGGY_UPDATE_STARTED_AT", now_ms().to_string())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}

#[cfg(not(target_os = "linux"))]
fn spawn_update_watchdog(
    _root: &Path,
    _installed: &piggy_core::update::InstalledUpdate,
    _old_binary: &Path,
) {
}

fn mark_update_clean_exit() {
    let Some(root) = save_root() else {
        return;
    };
    let Some(installed) = piggy_core::update::read_installed_update(&root) else {
        return;
    };
    let Ok(current) = std::env::current_exe() else {
        return;
    };
    if current == installed.binary && installed.version == piggy_core::VERSION {
        let _ = piggy_core::update::mark_clean_exit(&root, &installed, now_ms());
    }
}

fn maybe_exec_installed_update() {
    if std::env::var_os("PIGGY_NO_UPDATE_EXEC").is_some() {
        return;
    }
    let Some(root) = save_root() else {
        return;
    };
    let Some(installed) = piggy_core::update::read_installed_update(&root) else {
        return;
    };
    let Ok(current) = std::env::current_exe() else {
        return;
    };
    if !piggy_core::update::should_restart_into(&installed, piggy_core::VERSION, &current) {
        return;
    }
    let now = now_ms();
    let attempt = piggy_core::update::read_attempt(&root);
    let health = piggy_core::update::read_health(&root);
    if piggy_core::update::rollback_due(
        &installed,
        attempt.as_ref(),
        health.as_ref(),
        now,
        update_rollback_grace_ms(),
    ) {
        let _ = piggy_core::update::rollback_installed(&root, &installed, now, "启动超时");
        return;
    }
    let _ = piggy_core::update::write_attempt(&root, &installed, now);
    spawn_update_watchdog(&root, &installed, &current);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let error = std::process::Command::new(&installed.binary).exec();
        let _ = piggy_core::update::rollback_installed(
            &root,
            &installed,
            now_ms(),
            &format!("exec 失败：{error}"),
        );
    }
    #[cfg(not(unix))]
    {
        if std::process::Command::new(&installed.binary)
            .spawn()
            .is_err()
        {
            let _ = piggy_core::update::rollback_installed(
                &root,
                &installed,
                now_ms(),
                "新进程启动失败",
            );
        } else {
            std::process::exit(0);
        }
    }
}

fn main() {
    if std::env::var("PIGGY_UPDATE_WATCHDOG").as_deref() == Ok("1") {
        run_update_watchdog();
    }
    maybe_exec_installed_update();
    let saved_position = save_root()
        .map(|root| root.join("piggy.save.json"))
        .and_then(|path| read_window_position(&path));
    let env_x = std::env::var("PIGGY_X")
        .ok()
        .and_then(|value| value.parse::<f32>().ok());
    let env_y = std::env::var("PIGGY_Y")
        .ok()
        .and_then(|value| value.parse::<f32>().ok());
    let x = env_x
        .or(saved_position.map(|position| position.0))
        .unwrap_or(100.0);
    let y = env_y
        .or(saved_position.map(|position| position.1))
        .unwrap_or(100.0);
    let restore_position = if env_x.is_none() && env_y.is_none() {
        saved_position.map(|(saved_x, saved_y)| (saved_x.round() as i32, saved_y.round() as i32))
    } else {
        None
    };

    Application::new().run(move |cx: &mut App| {
        cx.bind_keys([
            KeyBinding::new("backspace", Backspace, None),
            KeyBinding::new("delete", Delete, None),
            KeyBinding::new("left", Left, None),
            KeyBinding::new("right", Right, None),
            KeyBinding::new("shift-left", SelectLeft, None),
            KeyBinding::new("shift-right", SelectRight, None),
            KeyBinding::new("ctrl-a", SelectAll, None),
            KeyBinding::new("ctrl-v", Paste, None),
            KeyBinding::new("ctrl-c", Copy, None),
            KeyBinding::new("ctrl-x", Cut, None),
            KeyBinding::new("home", Home, None),
            KeyBinding::new("end", End, None),
        ]);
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
                window.on_window_should_close(cx, |_, _| {
                    mark_update_clean_exit();
                    true
                });
                let panel = cx.new(|_| PiggyPanel::new());
                panel.update(cx, |panel, cx| {
                    panel.watch_window_bounds(window, cx);
                    panel.start_update_heartbeat(cx);
                    panel.start_rollback_retry(cx);
                });
                cx.on_app_quit(|_| {
                    mark_update_clean_exit();
                    async {}
                })
                .detach();
                cx.on_window_closed(|cx| {
                    mark_update_clean_exit();
                    cx.quit();
                })
                .detach();
                if let Some((x, y)) = restore_position {
                    restore_window_position(x, y);
                }
                panel
            },
        )
        .expect("open piggy panel window");
        cx.activate(true);
    });
}

#[cfg(test)]
mod tests;
