//! M1 panel: the cream card, the home tile grid, the shared app header, and
//! the status page. Remaining app bodies are placeholders until their M1 commit.

use std::borrow::Cow;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, TryRecvError};
use std::time::{Duration, Instant};

mod notify;
mod sound;

use chrono::{Datelike, Local, TimeZone};
use gpui::{
    AnyElement, App, Application, Bounds, Context, Div, Entity, Focusable, FontWeight, KeyBinding,
    Render, Timer, Window, WindowBackgroundAppearance, WindowBounds, WindowDecorations,
    WindowOptions, div, point, prelude::*, px, rgb, size,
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
/// Settings page height (all desktop setting blocks).
const SETTINGS_HEIGHT: f32 = 1040.0;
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
                SETTINGS_HEIGHT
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

    fn render_onboarding(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let step = self.onboarding_step.min(2);
        let skip = mini_button("onboarding-skip", "跳过", false)
            .on_click(cx.listener(|this, _, window, cx| this.finish_onboarding(true, window, cx)));

        let mut content = panel_content();
        content = content.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .mb(px(8.))
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(theme::TEXT))
                        .child(format!("新手引导 · {}/3", step + 1)),
                )
                .child(skip),
        );

        match step {
            0 => {
                if self.onboarding_input.is_none() {
                    let input =
                        cx.new(|cx| TextField::new(String::new(), "给猪猪起个名字", Some(12), cx));
                    let focus = input.read(cx).focus_handle(cx);
                    window.focus(&focus);
                    self.onboarding_input = Some(input);
                }
                let input = self.onboarding_input.clone().expect("onboarding input");
                content =
                    content
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(8.))
                                .py(px(16.))
                                .child(div().text_size(px(38.)).child("🐷"))
                                .child(
                                    div()
                                        .text_size(px(15.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(theme::TEXT))
                                        .child("先给猪猪起个名字"),
                                )
                                .child(div().w_full().child(input)),
                        )
                        .child(button("onboarding-name-next", "→", "下一步").on_click(
                            cx.listener(|this, _, window, cx| {
                                let typed = this
                                    .onboarding_input
                                    .as_ref()
                                    .map(|input| input.read(cx).content().trim().to_string())
                                    .unwrap_or_default();
                                if !typed.is_empty() {
                                    this.onboarding_name = typed;
                                }
                                this.onboarding_step = 1;
                                this.persist_onboarding_progress(1, window, cx);
                            }),
                        ));
            }
            1 => {
                let options = [
                    ("default", "团子", "🐷"),
                    ("mint", "薄荷", "🌿"),
                    ("detective", "侦探", "🔎"),
                    ("angel", "天使", "😇"),
                ];
                let mut grid = div().grid().grid_cols(2).gap(px(8.)).py(px(10.));
                for (key, label, emoji) in options {
                    let selected = self.onboarding_skin == key;
                    grid = grid.child(
                        div()
                            .id(gpui::SharedString::from(format!("onboarding-skin-{key}")))
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(3.))
                            .p(px(9.))
                            .rounded(px(14.))
                            .border_2()
                            .border_color(if selected {
                                rgb(theme::PRIMARY)
                            } else {
                                rgb(theme::BORDER_LIGHT)
                            })
                            .bg(if selected {
                                rgb(theme::PRIMARY_SOFT)
                            } else {
                                rgb(theme::BG_INPUT)
                            })
                            .cursor_pointer()
                            .child(div().text_size(px(28.)).child(emoji))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::BOLD)
                                    .child(label),
                            )
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.onboarding_skin = key.to_string();
                                this.persist_onboarding_progress(1, window, cx);
                            })),
                    );
                }
                content = content
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(4.))
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child("挑一个初始外观"),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(theme::TEXT_2))
                                    .child("之后还可以在换肤里换"),
                            ),
                    )
                    .child(grid)
                    .child(
                        div()
                            .flex()
                            .gap(px(6.))
                            .child(mini_button("onboarding-back", "上一步", false).on_click(
                                cx.listener(|this, _, window, cx| {
                                    this.onboarding_step = 0;
                                    window.resize(size(
                                        px(this.panel_width()),
                                        px(this.height_for()),
                                    ));
                                    cx.notify();
                                }),
                            ))
                            .child(button("onboarding-skin-next", "→", "下一步").on_click(
                                cx.listener(|this, _, window, cx| {
                                    this.onboarding_step = 2;
                                    window.resize(size(
                                        px(this.panel_width()),
                                        px(this.height_for()),
                                    ));
                                    cx.notify();
                                }),
                            )),
                    );
            }
            _ => {
                content =
                    content
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(6.))
                                .py(px(10.))
                                .child(div().text_size(px(34.)).child("🐷"))
                                .child(
                                    div()
                                        .text_size(px(15.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(theme::TEXT))
                                        .child("基本操作"),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(5.))
                                .p(px(10.))
                                .rounded(px(12.))
                                .bg(rgb(theme::BG_INPUT))
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(rgb(theme::TEXT_BODY))
                                        .child("• 点图标打开状态、背包、商店、钓鱼"),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(rgb(theme::TEXT_BODY))
                                        .child("• 背包里喂食、洗澡、陪玩"),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(rgb(theme::TEXT_BODY))
                                        .child("• 设置里调面板、气泡和鱼篓"),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .gap(px(6.))
                                .mt(px(8.))
                                .child(mini_button("onboarding-back2", "上一步", false).on_click(
                                    cx.listener(|this, _, window, cx| {
                                        this.onboarding_step = 1;
                                        this.persist_onboarding_progress(1, window, cx);
                                    }),
                                ))
                                .child(button("onboarding-finish", "✓", "开始").on_click(
                                    cx.listener(|this, _, window, cx| {
                                        this.finish_onboarding(false, window, cx);
                                    }),
                                )),
                        );
            }
        }

        content
    }

    fn render_home(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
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
            .child(section_title(
                format!(
                    "{} Lv.{}",
                    self.view.name,
                    level_progress(self.view.xp).level
                ),
                Some(format!("🪙 {}", self.view.coins).into()),
            ))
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
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });

        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content = content.child(self.dialogue_bubble(cx));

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
                    if action == "pet" {
                        this.apply_pet(window, cx);
                        cx.notify();
                        return;
                    } else {
                        this.bag_shelf = match action {
                            "feed" => BagShelf::Food,
                            "bathe" => BagShelf::Bath,
                            _ => BagShelf::Toy,
                        };
                        this.bag_back = Route::App(AppKey::Status);
                        this.route = Route::App(AppKey::Bag);
                        this.notice = None;
                    }
                    window.resize(size(px(this.panel_width()), px(this.height_for())));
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
            .children(self.status_hints().into_iter().map(|hint| {
                div()
                    .mt(px(2.))
                    .px(px(7.))
                    .py(px(3.))
                    .rounded(px(8.))
                    .bg(rgb(theme::BG_DISABLED))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(TileColor::Orange.hex()))
                    .child(hint)
            }))
            .child(if let Some(text) = self.offline_status_text() {
                div()
                    .mt(px(2.))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child(text)
                    .into_any_element()
            } else {
                div().into_any_element()
            })
            .child(
                if let Some(history) = status_history_hourly(&self.save, now_ms()) {
                    let rows = [
                        ("饱食", 0usize, TileColor::Yellow, self.view.satiety),
                        ("心情", 1usize, TileColor::Pink, self.view.happiness),
                        ("清洁", 2usize, TileColor::Teal, self.view.cleanliness),
                    ];
                    let mut block = div()
                        .mt(px(4.))
                        .child(section_title("24 小时走势", Some("最新值".into())));
                    for (label, index, color, current) in rows {
                        block = block.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.))
                                .child(
                                    div()
                                        .w(px(38.))
                                        .text_size(px(9.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(theme::TEXT_2))
                                        .child(label),
                                )
                                .child(status_sparkline(&history, index, color))
                                .child(
                                    div()
                                        .w(px(30.))
                                        .text_right()
                                        .text_size(px(9.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(theme::TEXT))
                                        .child(format!("{current}%")),
                                ),
                        );
                    }
                    block.into_any_element()
                } else {
                    div().into_any_element()
                },
            )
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

    fn start_card_edit(&mut self, field: CardField, window: &mut Window, cx: &mut Context<Self>) {
        let value = match field {
            CardField::Name => self.view.name.clone(),
            CardField::Catchphrase => self.view.catchphrase.clone(),
            CardField::Motto => self.view.motto.clone(),
        };
        let input = cx.new(|cx| {
            TextField::new(
                value,
                format!("输入{}", field.label()),
                Some(field.max_chars()),
                cx,
            )
        });
        let focus = input.read(cx).focus_handle(cx);
        self.card_edit = Some(CardEdit { field, input });
        window.focus(&focus);
        cx.notify();
    }

    fn commit_card_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(edit) = self.card_edit.take() else {
            return;
        };
        let field = edit.field;
        let text = edit.input.read(cx).content().trim().to_string();
        if text.is_empty() {
            self.card_edit = Some(edit);
            return;
        }

        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_card_field(save, field, &text);
        }
        let change = PendingChange::Card {
            field,
            text: text.clone(),
        };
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
                    "已保存到 piggy.save.json（旧档已备份）".to_string()
                } else {
                    "已改（没有找到可写入的存档）".to_string()
                });
            }
            Err(error) => {
                self.notice = Some(format!("保存失败，可点重试：{error}"));
            }
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn cancel_card_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.card_edit = None;
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn card_pencil(&self, field: CardField, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        div()
            .id(gpui::SharedString::from(format!(
                "card-edit-{}",
                field.label()
            )))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(22.))
            .rounded(px(11.))
            .border_2()
            .border_color(rgb(0xd4c4a8))
            .bg(rgb(theme::BG_INPUT))
            .text_size(px(11.))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(theme::PRIMARY_SOFT)))
            .child("✏️")
            .on_click(cx.listener(move |this, _, window, cx| {
                this.start_card_edit(field, window, cx);
            }))
    }

    fn render_card_editor(&mut self, label: Option<&'static str>, cx: &mut Context<Self>) -> Div {
        let Some(edit) = self.card_edit.as_ref() else {
            return div();
        };
        let field = edit.field;
        let input = edit.input.clone();
        let mut row = div().flex().items_center().gap(px(4.)).mt(px(7.));
        if let Some(label) = label {
            row = row.child(
                div()
                    .w(px(44.))
                    .flex_none()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT))
                    .child(label),
            );
        }
        row.child(div().flex_1().min_w_0().child(input))
            .child(
                mini_button(
                    gpui::SharedString::from(format!("card-save-{}", field.label())),
                    "好",
                    true,
                )
                .on_click(cx.listener(|this, _, window, cx| this.commit_card_edit(window, cx))),
            )
            .child(
                mini_button(
                    gpui::SharedString::from(format!("card-cancel-{}", field.label())),
                    "算了",
                    false,
                )
                .on_click(cx.listener(|this, _, window, cx| this.cancel_card_edit(window, cx))),
            )
    }

    fn render_bag(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let shelf = self.bag_shelf;
        let back_route = self.bag_back;
        let on_back = cx.listener(move |this, _, window, cx| {
            this.route = back_route;
            this.notice = None;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });

        let mut chips = div().flex().flex_wrap().gap(px(5.)).mb(px(8.));
        for candidate in BagShelf::ALL {
            let count = self
                .view
                .inventory
                .iter()
                .filter(|(key, _)| item_by_key(key).map(|item| item.kind) == Some(candidate.kind()))
                .map(|(_, count)| *count)
                .sum::<i64>();
            let id = gpui::SharedString::from(format!("bag-shelf-{}", candidate.label()));
            chips = chips.child(
                filter_chip(
                    id,
                    candidate.emoji(),
                    candidate.label(),
                    Some(count),
                    candidate == shelf,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.bag_shelf = candidate;
                    this.notice = None;
                    window.resize(size(px(this.panel_width()), px(this.height_for())));
                    cx.notify();
                })),
            );
        }

        let mut grid = div().grid().grid_cols(3).gap(px(8.)).pt(px(4.));
        let mut count = 0;
        for (key, quantity) in &self.view.inventory {
            let Some(item) = item_by_key(key) else {
                continue;
            };
            if item.kind != shelf.kind() {
                continue;
            }
            count += 1;
            let key = key.clone();
            grid = grid.child(
                bag_item_tile(item.emoji, item.label, *quantity, shelf.color())
                    .id(gpui::SharedString::from(format!("bag-item-{key}")))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.notice = None;
                        if item.kind == ItemKind::Bait {
                            this.notice =
                                Some(format!("{} {}要在钓鱼页用。", item.emoji, item.label));
                            this.bag_confirm = None;
                        } else {
                            this.bag_confirm = Some(key.clone());
                            this.bag_confirm_qty = 1;
                            this.bag_hold_direction = 0;
                        }
                        window.resize(size(px(this.panel_width()), px(this.height_for())));
                        cx.notify();
                    })),
            );
        }

        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        if let Some(key) = self.bag_confirm.clone()
            && let Some(item) = item_by_key(&key)
        {
            let available = self
                .view
                .inventory
                .iter()
                .find(|(inventory_key, _)| inventory_key == &key)
                .map(|(_, count)| *count)
                .unwrap_or(0);
            let max_qty = if item.default { 1 } else { available.max(1) };
            let qty = self.bag_confirm_qty.clamp(1, max_qty);
            let mut effects = Vec::new();
            if item.satiety != 0 {
                effects.push(format!("饱食 {:+}", i64::from(item.satiety) * qty));
            }
            if item.happiness != 0 {
                effects.push(format!("心情 {:+}", i64::from(item.happiness) * qty));
            }
            if item.cleanliness != 0 {
                effects.push(format!("清洁 {:+}", i64::from(item.cleanliness) * qty));
            }
            if effects.is_empty() {
                effects.push("这个物品没有数值效果。".to_string());
            }
            let confirm = mini_button("bag-confirm-use", "确认使用", true).on_click(cx.listener(
                move |this, _, window, cx| {
                    let message = this.use_bag_items(&key, qty);
                    this.bag_confirm = None;
                    this.bag_confirm_qty = 1;
                    this.notice = Some(message);
                    window.resize(size(px(this.panel_width()), px(this.height_for())));
                    cx.notify();
                },
            ));
            let cancel = mini_button("bag-confirm-cancel", "取消", false).on_click(cx.listener(
                |this, _, window, cx| {
                    this.bag_confirm = None;
                    this.bag_confirm_qty = 1;
                    window.resize(size(px(this.panel_width()), px(this.height_for())));
                    cx.notify();
                },
            ));
            let minus = mini_button("bag-qty-minus", "-", false)
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.start_bag_hold(-1, cx)),
                )
                .on_mouse_up(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.stop_bag_hold(cx)),
                )
                .on_mouse_up_out(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.stop_bag_hold(cx)),
                );
            let plus = mini_button("bag-qty-plus", "+", false)
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.start_bag_hold(1, cx)),
                )
                .on_mouse_up(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.stop_bag_hold(cx)),
                )
                .on_mouse_up_out(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.stop_bag_hold(cx)),
                );
            let all = mini_button("bag-qty-all", "全部", false).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.bag_confirm_qty = max_qty;
                    cx.notify();
                },
            ));
            content = content.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .p(px(8.))
                    .mb(px(6.))
                    .rounded(px(12.))
                    .bg(rgb(theme::BG_INPUT))
                    .border(px(1.5))
                    .border_color(rgb(theme::PRIMARY))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .text_size(px(11.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::TEXT))
                            .child(format!(
                                "{} {}（可用 {}）",
                                item.emoji, item.label, available
                            ))
                            .child("使用前确认"),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(theme::TEXT_2))
                            .child(effects.join(" · ")),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.))
                            .child(minus)
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(format!("×{qty}")),
                            )
                            .child(plus)
                            .child(all),
                    )
                    .child(div().flex().gap(px(6.)).child(confirm).child(cancel)),
            );
        }

        content
            .child(app_header(
                shelf.emoji(),
                shelf.label(),
                Some("点一下确认使用".into()),
                on_back,
            ))
            .child(chips)
            .child(if count == 0 {
                empty_state("这个货架是空的。").into_any_element()
            } else {
                grid.into_any_element()
            })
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

    fn notify_config(&self) -> notify::Config {
        notify::Config {
            enabled: self.view.notify_enabled,
            quiet: notify::QuietMode::parse(&self.view.notify_quiet),
            min_interval_secs: self.view.notify_interval_secs,
        }
    }

    fn notify_event(&mut self, event: &str, summary: &str, body: &str, cx: &mut Context<Self>) {
        let config = self.notify_config();
        if let notify::Outcome::Fallback(error) =
            self.notifier
                .notify(event, summary, body, &config, now_ms())
        {
            self.notice = Some(format!("🔔 {summary}：{body}（系统通知失败：{error}）"));
            cx.notify();
        }
    }

    fn check_status_notifications(&mut self, cx: &mut Context<Self>) {
        let current = (self.view.satiety, self.view.happiness);
        let previous = self.status_notify_prev;
        self.status_notify_prev = Some(current);
        if current.0 < 20 && previous.is_none_or(|previous| previous.0 >= 20) {
            self.notify_event(
                notify::EVENT_HUNGRY,
                "🍚 小猪饿了",
                &format!("饱食度只剩 {}%，该喂点东西了。", current.0),
                cx,
            );
        }
        if current.1 < 20 && previous.is_none_or(|previous| previous.1 >= 20) {
            self.notify_event(
                notify::EVENT_UNHAPPY,
                "💔 小猪心情低落",
                &format!("心情只剩 {}%，陪它玩一会儿吧。", current.1),
                cx,
            );
        }
    }

    fn refresh_pomodoro_day(&mut self) {
        let today = current_day_key(now_ms());
        if self.pomodoro.day != today {
            self.pomodoro.day = today;
            self.pomodoro.done_today = 0;
        }
    }

    fn settle_pomodoro(&mut self, cx: &mut Context<Self>) {
        self.refresh_pomodoro_day();
        if !self.pomodoro.mark_settled() {
            return;
        }
        let break_seconds = pomodoro_break_seconds();
        let break_end_ms = now_ms() + (break_seconds as i64) * 1000;
        self.pomodoro.break_ends_at = Some(Instant::now() + Duration::from_secs(break_seconds));
        self.pomodoro.break_ends_at_ms = Some(break_end_ms);
        let (coins, happiness) = pomodoro_reward(self.view.coins, self.view.happiness);
        let change = PendingChange::Pomodoro { coins, happiness };
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            if let Some(owner) = save.owner.as_object_mut() {
                owner.insert("coins".to_string(), Value::from(coins));
            }
            if let Some(pig) = save.pig.as_object_mut() {
                pig.insert("happiness".to_string(), Value::from(happiness));
                pig.insert(
                    "pomodoroDone".to_string(),
                    Value::from(self.pomodoro.done_today),
                );
                pig.insert(
                    "pomodoroDay".to_string(),
                    Value::from(self.pomodoro.day.clone()),
                );
                pig.insert(
                    "pomodoroRestEndsAtMs".to_string(),
                    Value::from(break_end_ms),
                );
                pig.insert(
                    "pomodoroRestRemainingSecs".to_string(),
                    Value::from(break_seconds),
                );
            }
        }
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) if has_save => "🍅 完成一个番茄：+8 🪙 · +6 💗（已保存）".to_string(),
            Ok(_) => "🍅 完成一个番茄：+8 🪙 · +6 💗（未找到可写入的存档）".to_string(),
            Err(error) => format!("番茄结算保存失败，可点重试：{error}"),
        });
        let minutes = self.pomodoro.minutes;
        self.notify_event(
            notify::EVENT_POMODORO_DONE,
            "🍅 番茄完成",
            &format!("专注 {minutes} 分钟，+8 金币 · +6 心情。"),
            cx,
        );
        cx.notify();
    }

    fn start_pomodoro(&mut self, minutes: u32, cx: &mut Context<Self>) {
        self.refresh_pomodoro_day();
        self.pomodoro.generation = self.pomodoro.generation.wrapping_add(1);
        let generation = self.pomodoro.generation;
        self.pomodoro_ticker_generation = Some(generation);
        let seconds = pomodoro_work_seconds(minutes);
        self.pomodoro.active = true;
        self.pomodoro.minutes = minutes;
        self.pomodoro.settled = false;
        self.pomodoro.break_ends_at = None;
        self.pomodoro.break_ends_at_ms = None;
        self.pomodoro.ends_at = Some(Instant::now() + Duration::from_secs(seconds));
        self.notice = None;
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_secs(1)).await;
                let keep_going = this
                    .update(cx, |state, cx| {
                        if state.pomodoro.generation != generation {
                            return false;
                        }
                        state.refresh_pomodoro_day();
                        let now = Instant::now();
                        if state.pomodoro.active {
                            let done = state
                                .pomodoro
                                .ends_at
                                .map(|end| now >= end)
                                .unwrap_or(false);
                            if done {
                                state.pomodoro.active = false;
                                state.pomodoro.ends_at = None;
                                state.settle_pomodoro(cx);
                                cx.notify();
                                true
                            } else {
                                cx.notify();
                                true
                            }
                        } else if let Some(end) = state.pomodoro.break_ends_at {
                            if now >= end {
                                state.pomodoro.break_ends_at = None;
                                state.pomodoro.break_ends_at_ms = None;
                                state.pomodoro_ticker_generation = None;
                                state.notify_event(
                                    notify::EVENT_POMODORO_REST_DONE,
                                    "☕ 休息结束",
                                    "休息结束，可以开始下一轮了。",
                                    cx,
                                );
                                cx.notify();
                                false
                            } else {
                                cx.notify();
                                true
                            }
                        } else {
                            false
                        }
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
        cx.notify();
    }

    fn cancel_pomodoro(&mut self, cx: &mut Context<Self>) {
        self.pomodoro.active = false;
        self.pomodoro.ends_at = None;
        self.pomodoro.break_ends_at = None;
        self.pomodoro.break_ends_at_ms = None;
        self.pomodoro_ticker_generation = None;
        self.pomodoro.generation = self.pomodoro.generation.wrapping_add(1);
        cx.notify();
    }

    fn start_pomodoro_rest_ticker(&mut self, cx: &mut Context<Self>) {
        if self.pomodoro_ticker_generation == Some(self.pomodoro.generation)
            || self.pomodoro.break_ends_at.is_none()
        {
            return;
        }
        let generation = self.pomodoro.generation;
        self.pomodoro_ticker_generation = Some(generation);
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_secs(1)).await;
                let keep_going = this
                    .update(cx, |state, cx| {
                        if state.pomodoro.generation != generation {
                            return false;
                        }
                        state.refresh_pomodoro_day();
                        let Some(end) = state.pomodoro.break_ends_at else {
                            state.pomodoro_ticker_generation = None;
                            return false;
                        };
                        if Instant::now() >= end {
                            state.pomodoro.break_ends_at = None;
                            state.pomodoro.break_ends_at_ms = None;
                            state.pomodoro_ticker_generation = None;
                            state.notify_event(
                                notify::EVENT_POMODORO_REST_DONE,
                                "☕ 休息结束",
                                "休息结束，可以开始下一轮了。",
                                cx,
                            );
                            cx.notify();
                            false
                        } else {
                            cx.notify();
                            true
                        }
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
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

    fn start_scene_ping_watcher(&mut self, cx: &mut Context<Self>) {
        self.scene_ping_watcher_started = true;
        if !self.panel_lock.owned() {
            return;
        }
        // Ignore a ping left over from the previous run; only react to new clicks.
        let mut last = read_scene_ping()
            .map(|(seq, _, _, _, _)| seq)
            .unwrap_or(self.scene_ping_seq);
        let cooldown_ms = panel_action_cooldown_ms();
        let mut last_action_ms = 0i64;
        let mut replay = save_root().map(|root| {
            piggy_core::event_auth::PersistentReplayCache::open(
                root.join("piggy.nonce-ledger-panel.jsonl"),
                event_window_ms(),
                now_ms(),
            )
        });
        let verify_root = save_root();
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_millis(250)).await;
                if !this
                    .update(cx, |state, _| {
                        state.panel_lock.refresh(std::process::id(), now_ms())
                    })
                    .unwrap_or(false)
                {
                    break;
                }
                let Some((seq, kind, ts, nonce, signature)) = read_scene_ping() else {
                    continue;
                };
                if seq == last {
                    continue;
                }
                last = seq;
                let Some(root) = &verify_root else {
                    continue;
                };
                if !piggy_core::event_auth::verify_signature(
                    root,
                    piggy_core::event_auth::Role::Scene,
                    seq,
                    &kind,
                    ts,
                    &nonce,
                    &signature,
                ) || !replay
                    .as_mut()
                    .is_some_and(|cache| cache.accept(&nonce, ts, now_ms()))
                {
                    continue;
                }
                let actionable = matches!(kind.as_str(), "pet" | "feed" | "clicked");
                let now = now_ms();
                let allowed = !actionable || action_allowed(last_action_ms, now, cooldown_ms);
                if actionable && allowed {
                    last_action_ms = now;
                }
                let _ = this.update(cx, |state, cx| {
                    state.scene_ping_seq = seq;
                    if !allowed {
                        cx.notify();
                        return;
                    }
                    state.dialogue_reply = Some(match kind.as_str() {
                        "feed" => {
                            let food_key = state
                                .view
                                .inventory
                                .iter()
                                .find(|(key, count)| {
                                    *count > 0
                                        && item_by_key(key)
                                            .is_some_and(|item| item.kind == ItemKind::Food)
                                })
                                .map(|(key, _)| key.clone());
                            match food_key {
                                Some(key) => state.use_bag_item(&key),
                                None => "背包里没有食物了。".to_string(),
                            }
                        }
                        "pet" | "clicked" => state.pet_from_scene(),
                        _ => "桌宠动了一下。".to_string(),
                    });
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn start_update_check(&mut self, cx: &mut Context<Self>) {
        self.update_status = Some("检查中…".to_string());
        self.update_manifest = None;
        self.update_error = None;
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(fetch_update_manifest());
        });
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_millis(150)).await;
                match rx.try_recv() {
                    Ok(result) => {
                        let _ = this.update(cx, |state, cx| {
                            match result {
                                Ok(Some(manifest)) => {
                                    state.update_status =
                                        Some(format!("发现新版本 v{}", manifest.version));
                                    state.update_manifest = Some(manifest);
                                }
                                Ok(None) => {
                                    state.update_status = Some("已是最新".to_string());
                                    state.update_manifest = None;
                                }
                                Err(error) => {
                                    state.update_status = Some(format!("更新检查失败：{error}"));
                                    state.update_manifest = None;
                                }
                            }
                            cx.notify();
                        });
                        break;
                    }
                    Err(TryRecvError::Empty) => continue,
                    Err(TryRecvError::Disconnected) => {
                        let _ = this.update(cx, |state, cx| {
                            state.update_status = Some("更新检查线程异常退出".to_string());
                            cx.notify();
                        });
                        break;
                    }
                }
            }
        })
        .detach();
    }

    fn start_update_download(
        &mut self,
        manifest: piggy_core::update::UpdateManifest,
        cx: &mut Context<Self>,
    ) {
        if self.update_progress.is_some() {
            return;
        }
        self.update_status = Some(format!("准备下载 v{}…", manifest.version));
        self.update_error = None;
        let total = manifest.size.unwrap_or(0);
        self.update_progress = Some((0, total));
        self.update_fallback = None;
        let cancel = Arc::new(AtomicBool::new(false));
        self.update_cancel = Some(cancel.clone());
        cleanup_update_temps();
        let version = manifest.version.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let result = download_update_with_progress(&manifest, Some(cancel), Some(tx.clone()));
            let event = match result {
                Ok(path) => DownloadEvent::Finished(path),
                Err(error) if error == DOWNLOAD_CANCELLED => DownloadEvent::Cancelled,
                Err(error) => DownloadEvent::Failed(error),
            };
            let _ = tx.send(event);
        });
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_millis(100)).await;
                match rx.try_recv() {
                    Ok(DownloadEvent::Progress(downloaded, total)) => {
                        let _ = this.update(cx, |state, cx| {
                            state.update_progress = Some((downloaded, total));
                            let mut text = download_progress_text(&version, downloaded, total);
                            if let Some(reason) = &state.update_fallback {
                                text = format!("{reason} · {text}");
                            }
                            state.update_status = Some(text);
                            cx.notify();
                        });
                    }
                    Ok(DownloadEvent::Restarted(reason)) => {
                        let _ = this.update(cx, |state, cx| {
                            state.update_fallback = Some(reason.clone());
                            state.update_status = Some(reason);
                            cx.notify();
                        });
                    }
                    Ok(DownloadEvent::Finished(path)) => {
                        let _ = this.update(cx, |state, cx| {
                            state.update_progress = None;
                            state.update_cancel = None;
                            state.update_fallback = None;
                            match save_root() {
                                Some(root) => match piggy_core::update::install_panel_binary(
                                    &root,
                                    &path,
                                    &version,
                                    now_ms(),
                                ) {
                                    Ok(installed) => {
                                        let installed_version = installed.version.clone();
                                        state.update_installed = Some(installed);
                                        state.update_error = None;
                                        state.update_status = Some(format!(
                                            "已装 v{installed_version} · 校验通过 · 重启生效"
                                        ));
                                    }
                                    Err(error) => {
                                        state.update_failures =
                                            state.update_failures.saturating_add(1);
                                        state.update_error = Some(error.clone());
                                        let count = state.update_failures;
                                        let _ =
                                            write_update_failure(&root, count, &version, &error);
                                        state.update_status =
                                            Some(format!("安装失败（第 {count} 次）：{error}"));
                                    }
                                },
                                None => {
                                    state.update_failures = state.update_failures.saturating_add(1);
                                    state.update_error = Some("没有可写入的存档目录".to_string());
                                    state.update_status = Some(format!(
                                        "安装失败（第 {} 次）：没有可写入的存档目录",
                                        state.update_failures
                                    ));
                                }
                            }
                            cx.notify();
                        });
                        break;
                    }
                    Ok(DownloadEvent::Cancelled) => {
                        let _ = this.update(cx, |state, cx| {
                            state.update_progress = None;
                            state.update_cancel = None;
                            state.update_fallback = None;
                            state.update_error = Some("下载已取消".to_string());
                            state.update_status = Some("已取消下载，可重新下载安装".to_string());
                            cx.notify();
                        });
                        break;
                    }
                    Ok(DownloadEvent::Failed(error)) => {
                        let _ = this.update(cx, |state, cx| {
                            state.update_progress = None;
                            state.update_cancel = None;
                            state.update_fallback = None;
                            state.update_failures = state.update_failures.saturating_add(1);
                            state.update_error = Some(error.clone());
                            let count = state.update_failures;
                            if let Some(root) = save_root() {
                                let _ = write_update_failure(&root, count, &version, &error);
                            }
                            state.update_status =
                                Some(format!("下载失败（第 {count} 次）：{error}"));
                            cx.notify();
                        });
                        break;
                    }
                    Err(TryRecvError::Empty) => continue,
                    Err(TryRecvError::Disconnected) => {
                        let _ = this.update(cx, |state, cx| {
                            state.update_progress = None;
                            state.update_cancel = None;
                            state.update_error = Some("下载线程异常退出".to_string());
                            state.update_status = Some("下载线程异常退出".to_string());
                            cx.notify();
                        });
                        break;
                    }
                }
            }
        })
        .detach();
    }

    fn cancel_update_download(&mut self, cx: &mut Context<Self>) {
        if let Some(cancel) = &self.update_cancel {
            cancel.store(true, Ordering::SeqCst);
            self.update_status = Some("正在取消下载…".to_string());
            cx.notify();
        }
    }

    fn start_update_heartbeat(&mut self, cx: &mut Context<Self>) {
        let Some(root) = save_root() else {
            return;
        };
        let Some(installed) = piggy_core::update::read_installed_update(&root) else {
            return;
        };
        let Ok(current) = std::env::current_exe() else {
            return;
        };
        if current != installed.binary || installed.version != piggy_core::VERSION {
            return;
        }
        cx.spawn(async move |_this, _cx| {
            loop {
                let Some(root) = save_root() else {
                    return;
                };
                let Some(current) = piggy_core::update::read_installed_update(&root) else {
                    return;
                };
                if current.binary != installed.binary {
                    return;
                }
                if piggy_core::update::write_heartbeat(&root, &installed, now_ms()).is_err() {
                    return;
                }
                Timer::after(Duration::from_millis(1_000)).await;
            }
        })
        .detach();
    }

    fn cancel_rollback_retry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(root) = save_root() else {
            self.notice = Some("没有可取消的后台更新重试。".to_string());
            cx.notify();
            return;
        };
        let Some(state) = self.retry_state.clone() else {
            self.notice = Some("没有进行中的后台更新重试。".to_string());
            cx.notify();
            return;
        };
        if self.retry_running {
            let _ = std::fs::write(retry_cancel_path(&root), b"1");
        }
        let _ = std::fs::remove_file(retry_state_path(&root));
        let _ = write_update_json(
            &retry_result_path(&root),
            &UpdateRetryResult {
                ok: false,
                version: state.failed_version.clone(),
                at: now_ms(),
                attempts: state.attempts,
                status: "已取消后台更新重试".to_string(),
            },
        );
        self.retry_state = None;
        self.retry_running = false;
        self.update_status = Some("已取消后台更新重试".to_string());
        self.notice = Some("已取消后台更新重试，可在设置页手动检查更新。".to_string());
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn start_rollback_retry(&mut self, cx: &mut Context<Self>) {
        if !cfg!(test) && !self.panel_lock.owned() {
            return;
        }
        let state = self.retry_state.clone();
        let rollback = self.update_rollback.clone();
        let Some((failed_version, attempts, next_at, resumed)) = state
            .map(|state| (state.failed_version, state.attempts, state.next_at, true))
            .or_else(|| rollback.map(|rollback| (rollback.version, 0, 0, false)))
        else {
            return;
        };
        let Some(root) = save_root() else {
            return;
        };
        if !self.retry_running {
            self.retry_running = true;
            if resumed {
                self.update_status = Some(format!(
                    "后台重试已恢复（第 {} 次）",
                    attempts.saturating_add(1)
                ));
            }
            self.retry_state = Some(UpdateRetryState {
                failed_version: failed_version.clone(),
                attempts,
                next_at,
                status: if resumed {
                    "后台重试已恢复".to_string()
                } else {
                    "等待后台重试".to_string()
                },
            });
            std::thread::spawn(move || {
                run_update_retry(root, failed_version, attempts, next_at);
            });
        }
        if self.retry_watch_started {
            return;
        }
        self.retry_watch_started = true;
        let Some(root) = save_root() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let mut last_at = 0i64;
            loop {
                Timer::after(Duration::from_millis(500)).await;
                if let Some(state) = read_update_retry_state(&root) {
                    let _ = this.update(cx, |panel, cx| {
                        panel.retry_state = Some(state.clone());
                        cx.notify();
                    });
                }
                let Some(result) = read_update_retry_result(&root) else {
                    continue;
                };
                if result.at == last_at {
                    continue;
                }
                last_at = result.at;
                let ok = result.ok;
                let version = result.version.clone();
                let status = result.status.clone();
                let _ = this.update(cx, |state, cx| {
                    state.update_status = Some(status.clone());
                    if ok {
                        state.update_installed = piggy_core::update::read_installed_update(&root);
                        state.notice = Some(format!("后台已装稳定版 v{version} · 重启生效"));
                        state.retry_running = false;
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn restart_for_update(&mut self, cx: &mut Context<Self>) {
        let Some(installed) = self.update_installed.clone() else {
            self.notice = Some("没有已安装的更新。".to_string());
            cx.notify();
            return;
        };
        if let Some(root) = save_root() {
            let _ = piggy_core::update::write_attempt(&root, &installed, now_ms());
            if let Ok(current) = std::env::current_exe() {
                spawn_update_watchdog(&root, &installed, &current);
            }
        }
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            let error = std::process::Command::new(&installed.binary).exec();
            let rollback = save_root().map(|root| {
                piggy_core::update::rollback_installed(
                    &root,
                    &installed,
                    now_ms(),
                    "新二进制无法启动",
                )
            });
            self.update_installed = None;
            self.update_status = Some(format!("v{} 启动失败，已回滚", installed.version));
            self.notice = Some(match rollback {
                Some(Ok(_)) => format!(
                    "更新 v{} 启动失败，已回滚到 v{}",
                    installed.version,
                    piggy_core::VERSION
                ),
                Some(Err(rollback_error)) => {
                    format!(
                        "重启到 v{} 失败：{error}；回滚失败：{rollback_error}",
                        installed.version
                    )
                }
                None => format!("重启到 v{} 失败：{error}", installed.version),
            });
        }
        #[cfg(not(unix))]
        {
            match std::process::Command::new(&installed.binary).spawn() {
                Ok(_) => std::process::exit(0),
                Err(error) => {
                    self.notice = Some(format!("重启到 v{} 失败：{error}", installed.version));
                }
            }
        }
        cx.notify();
    }

    fn apply_scene_scale(&mut self, scale: u8, window: &mut Window, cx: &mut Context<Self>) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_scene_scale_field(save, scale);
        }
        let change = PendingChange::SceneScale(scale);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        match result {
            Ok(_) => {
                self.notice = Some("小猪尺寸已保存，场景 5 秒内跟随".to_string());
            }
            Err(error) => {
                self.notice = Some(format!("保存失败，可点重试：{error}"));
            }
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn watch_window_bounds(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.window_watch_since = Some(Instant::now());
        self._window_bounds_subscription =
            Some(cx.observe_window_bounds(window, |this, window, cx| {
                if this
                    .window_watch_since
                    .is_none_or(|since| since.elapsed() < Duration::from_secs(2))
                {
                    return;
                }
                let origin = window.bounds().origin;
                let x = f32::from(origin.x).round() as i32;
                let y = f32::from(origin.y).round() as i32;
                if (x, y) == (this.view.window_x, this.view.window_y) {
                    return;
                }
                this.view.window_x = x;
                this.view.window_y = y;
                this.window_save_pending = Some((x, y));
                this.window_save_generation = this.window_save_generation.wrapping_add(1);
                let generation = this.window_save_generation;
                cx.spawn(async move |this, cx| {
                    Timer::after(Duration::from_millis(700)).await;
                    let _ = this.update(cx, |state, cx| {
                        if state.window_save_generation != generation {
                            return;
                        }
                        if let Some((x, y)) = state.window_save_pending.take() {
                            state.persist_window_position(x, y, cx);
                        }
                    });
                })
                .detach();
                cx.notify();
            }));
    }

    fn persist_window_position(&mut self, x: i32, y: i32, cx: &mut Context<Self>) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_window_position_field(save, x, y);
        }
        let change = PendingChange::WindowPosition { x, y };
        match candidate {
            Some(candidate) => {
                let _ = self.save_change(candidate, change);
            }
            None => self.apply_change(change),
        }
        cx.notify();
    }

    fn apply_window_position(
        &mut self,
        x: i32,
        y: i32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_window_position_field(save, x, y);
        }
        let change = PendingChange::WindowPosition { x, y };
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) => format!("窗口位置已保存：({x}, {y})，下次启动恢复"),
            Err(error) => format!("保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn apply_fish_bag_cap(&mut self, cap: usize, window: &mut Window, cx: &mut Context<Self>) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_fish_bag_cap_field(save, cap);
        }
        let change = PendingChange::FishBagCap(cap);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) if fish_over_cap(self.view.fish_bag, cap) => format!(
                "容量已设为 {cap}，当前鱼篓 {} 条超限，先卖鱼（已保存）",
                self.view.fish_bag
            ),
            Ok(_) => format!("鱼篓容量已设为 {cap}（已保存）"),
            Err(error) => format!("保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn apply_quiet(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_quiet_field(save, on);
        }
        let change = PendingChange::Quiet(on);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) => {
                if on {
                    "免打扰已开启（已保存）".to_string()
                } else {
                    "免打扰已关闭（已保存）".to_string()
                }
            }
            Err(error) => format!("保存失败：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn apply_notify_change(
        &mut self,
        change: PendingChange,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            match &change {
                PendingChange::NotifyEnabled(on) => update_notify_enabled_field(save, *on),
                PendingChange::NotifyQuiet(value) => update_notify_quiet_field(save, value),
                PendingChange::NotifyInterval(seconds) => {
                    update_notify_interval_field(save, *seconds);
                }
                _ => {}
            }
        }
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) => "通知设置已保存".to_string(),
            Err(error) => format!("保存失败：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn apply_extension_toggle(
        &mut self,
        key: &str,
        on: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let label = EXTENSIONS
            .iter()
            .find(|extension| extension.key == key)
            .map(|extension| extension.label)
            .unwrap_or(key);
        let mut values = self.view.extensions.clone();
        if let Some(object) = values.as_object_mut() {
            object.insert(key.to_string(), Value::Bool(on));
        }
        let removed = self.view.extensions_removed.clone();
        let change = PendingChange::Extensions { values, removed };
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            set_extension_enabled_in_save(save, key, on);
        }
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) if has_save => format!("{label}已{}（已保存）", if on { "开" } else { "关" }),
            Ok(_) => format!(
                "{label}已{}（未找到可写入的存档）",
                if on { "开" } else { "关" }
            ),
            Err(error) => format!("保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn apply_extension_installed(
        &mut self,
        key: &str,
        installed: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let label = EXTENSIONS
            .iter()
            .find(|extension| extension.key == key)
            .map(|extension| extension.label)
            .unwrap_or(key);
        let mut removed = self.view.extensions_removed.clone();
        let mut values = self.view.extensions.clone();
        if installed {
            removed.retain(|entry| entry != key);
            if let Some(object) = values.as_object_mut() {
                object.insert(key.to_string(), Value::Bool(true));
            }
        } else {
            if !removed.iter().any(|entry| entry == key) {
                removed.push(key.to_string());
            }
            if let Some(object) = values.as_object_mut() {
                object.remove(key);
            }
        }
        let change = PendingChange::Extensions { values, removed };
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            set_extension_installed_in_save(save, key, installed);
        }
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) if has_save => format!(
                "{label}已{}（已保存）",
                if installed { "安装" } else { "移除" }
            ),
            Ok(_) => format!(
                "{label}已{}（未找到可写入的存档）",
                if installed { "安装" } else { "移除" }
            ),
            Err(error) => format!("保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn render_extensions(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.route = Route::Home;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });

        let removed = &self.view.extensions_removed;
        let installed: Vec<_> = EXTENSIONS
            .iter()
            .filter(|extension| !removed.iter().any(|key| key == extension.key))
            .collect();
        let missing: Vec<_> = EXTENSIONS
            .iter()
            .filter(|extension| removed.iter().any(|key| key == extension.key))
            .collect();

        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content = content
            .child(app_header(
                "🧩",
                "扩展",
                Some(format!("{} / {}", installed.len(), EXTENSIONS.len()).into()),
                on_back,
            ))
            .child(
                div()
                    .mb(px(6.))
                    .text_size(px(9.5))
                    .line_height(px(14.))
                    .text_color(rgb(theme::TEXT_2))
                    .child("开关/安装/移除写入 piggy.save.json。"),
            )
            .child(section_title(
                "已安装",
                Some(format!("{} 个", installed.len()).into()),
            ));

        if installed.is_empty() {
            content = content.child(empty_state("一个扩展都没装。"));
        } else {
            let enabled = |key: &str| {
                self.view
                    .extensions
                    .get(key)
                    .and_then(Value::as_bool)
                    .unwrap_or(true)
            };
            let mut list = div().flex().flex_col();
            for extension in installed {
                let key = extension.key;
                let on = enabled(key);
                let control = div()
                    .flex()
                    .flex_none()
                    .flex_col()
                    .items_end()
                    .gap(px(3.))
                    .child(
                        switch(gpui::SharedString::from(format!("ext-toggle-{key}")), on).on_click(
                            cx.listener(move |this, _, window, cx| {
                                this.apply_extension_toggle(key, !on, window, cx);
                            }),
                        ),
                    )
                    .child(
                        mini_button(
                            gpui::SharedString::from(format!("ext-remove-{key}")),
                            "移除",
                            false,
                        )
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.apply_extension_installed(key, false, window, cx);
                            },
                        )),
                    );
                list = list.child(extension_card(
                    extension.emoji,
                    extension.label,
                    extension.description,
                    true,
                    control,
                ));
            }
            content = content.child(list);
        }

        content = content.child(div().mt(px(10.)).child(section_title(
            "未安装",
            Some(format!("{} 个", missing.len()).into()),
        )));
        if missing.is_empty() {
            content = content.child(empty_state("内置扩展都已安装。"));
        } else {
            let mut list = div().flex().flex_col();
            for extension in missing {
                let key = extension.key;
                let control = mini_button(
                    gpui::SharedString::from(format!("ext-install-{key}")),
                    "安装",
                    true,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_extension_installed(key, true, window, cx);
                }));
                list = list.child(extension_card(
                    extension.emoji,
                    extension.label,
                    extension.description,
                    false,
                    control,
                ));
            }
            content = content.child(list);
        }
        content
    }

    fn apply_auto_fish(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        let every = if on {
            i64::try_from(activity_duration_seconds(30)).unwrap_or(1_800) * 1_000
        } else {
            0
        };
        let at = if on { now_ms() + every } else { 0 };
        let change = PendingChange::AutoFish { on, at, every };
        let mut candidate = self.save.clone();
        if let Some(pig) = candidate.as_mut().and_then(|save| save.pig.as_object_mut()) {
            pig.insert("autoFish".to_string(), Value::Bool(on));
            pig.insert("autoFishAt".to_string(), Value::from(at));
            pig.insert("autoFishEvery".to_string(), Value::from(every));
        }
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.auto_fish_generation = self.auto_fish_generation.wrapping_add(1);
        let succeeded = result.is_ok();
        let interval = if every > 0 {
            format_clock((every / 1_000) as u64)
        } else {
            "—".to_string()
        };
        self.notice = Some(match result {
            Ok(_) if on => format!("自动钓鱼已开启：每 {interval} 收一竿（已保存）"),
            Ok(_) => "自动钓鱼已关闭（已保存）".to_string(),
            Err(error) => format!("自动钓鱼保存失败，可点重试：{error}"),
        });
        if on && succeeded {
            self.start_auto_fish_timer(cx);
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn start_auto_fish_timer(&mut self, cx: &mut Context<Self>) {
        if !self.view.auto_fish || self.retry_save.is_some() {
            return;
        }
        self.auto_fish_generation = self.auto_fish_generation.wrapping_add(1);
        let generation = self.auto_fish_generation;
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_secs(1)).await;
                let keep_going = this
                    .update(cx, |state, cx| {
                        if state.auto_fish_generation != generation {
                            return false;
                        }
                        if !state.view.auto_fish {
                            return false;
                        }
                        let at = state.view.auto_fish_at;
                        if at > 0 && now_ms() >= at {
                            state.settle_auto_fish_now(cx);
                            cx.notify();
                            false
                        } else {
                            cx.notify();
                            true
                        }
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    fn ensure_auto_fish_timer(&mut self, cx: &mut Context<Self>) {
        if self.view.auto_fish && self.auto_fish_generation == 0 && self.retry_save.is_none() {
            self.start_auto_fish_timer(cx);
        }
    }

    fn settle_auto_fish_now(&mut self, cx: &mut Context<Self>) {
        self.auto_fish_generation = self.auto_fish_generation.wrapping_add(1);
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let Some(catch) = catch_auto_fish(&mut candidate, now_ms(), 1) else {
            self.notice = Some("自动钓鱼没有可结算的鱼。".to_string());
            cx.notify();
            return;
        };
        let dex = candidate
            .owner
            .get("dex")
            .cloned()
            .unwrap_or_else(|| self.view.dex.clone());
        let at = candidate
            .pig
            .get("autoFishAt")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let fish_list = candidate
            .pig
            .get("fishing")
            .and_then(|fishing| fishing.get("bag"))
            .cloned()
            .unwrap_or_else(|| self.view.fish_list.clone());
        let change = PendingChange::AutoFishCatch { dex, at, fish_list };
        let message = if catch.count > 1 {
            format!(
                "自动钓鱼：收 {} 条，首条「{}」{}",
                catch.count, catch.label, catch.emoji
            )
        } else {
            format!("自动钓鱼：钓到「{}」{}", catch.label, catch.emoji)
        };
        let result = self.save_change(candidate, change);
        let succeeded = result.is_ok();
        self.notice = Some(match result {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("自动钓鱼保存失败，可点重试：{error}"),
        });
        if succeeded && self.view.auto_fish {
            self.start_auto_fish_timer(cx);
        }
        cx.notify();
    }

    fn selected_fishing_bait(&self) -> Option<(&str, i64)> {
        let key = self.view.fishing_bait.as_str();
        self.view
            .inventory
            .iter()
            .find(|(inventory_key, _)| inventory_key == key)
            .filter(|(_, count)| *count > 0)
            .map(|(_, count)| (key, *count))
    }

    fn buy_fishing_bait(&mut self, key: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let result = buy_bait(&mut candidate, key, 5, now_ms());
        let (label, total) = match result {
            Ok(result) => result,
            Err(reason) => {
                self.notice = Some(reason);
                cx.notify();
                return;
            }
        };
        let coins = candidate
            .owner
            .get("coins")
            .and_then(Value::as_i64)
            .unwrap_or(self.view.coins);
        let inventory = candidate
            .owner
            .get("inventory")
            .and_then(Value::as_object)
            .map(|inventory| {
                inventory
                    .iter()
                    .filter_map(|(key, value)| {
                        let count = value.as_i64().unwrap_or(0);
                        (count > 0).then(|| (key.clone(), count))
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_else(|| self.view.inventory.clone());
        let change = PendingChange::BaitBuy { coins, inventory };
        self.notice = Some(match self.save_change(candidate, change) {
            Ok(_) => format!("买了 {label} ×5：-{total}🪙（已保存）"),
            Err(error) => format!("鱼饵购买保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn apply_fishing_spot(
        &mut self,
        key: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let already_owned = self.view.owned_spots.iter().any(|owned| owned == key);
        let result = if already_owned {
            switch_spot(&mut candidate, key)
        } else {
            buy_spot(&mut candidate, key, now_ms())
        };
        let spot = match result {
            Ok(spot) => spot,
            Err(reason) => {
                self.notice = Some(reason);
                cx.notify();
                return;
            }
        };
        let coins = candidate
            .owner
            .get("coins")
            .and_then(Value::as_i64)
            .unwrap_or(self.view.coins);
        let owned = owned_spots(&candidate);
        let change = PendingChange::Spot {
            key: key.to_string(),
            coins,
            owned,
        };
        let message = if already_owned {
            format!("已切换到{}", spot.label)
        } else {
            format!("购买并切换到{}：-{}🪙", spot.label, spot.price)
        };
        self.notice = Some(match self.save_change(candidate, change) {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("钓点保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn apply_fishing_rod(&mut self, level: u8, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let already_owned = self.view.owned_rods.contains(&level);
        let result = if already_owned {
            switch_rod(&mut candidate, level)
        } else {
            buy_rod(&mut candidate, level, now_ms())
        };
        let rod = match result {
            Ok(rod) => rod,
            Err(reason) => {
                self.notice = Some(reason);
                cx.notify();
                return;
            }
        };
        let coins = candidate
            .owner
            .get("coins")
            .and_then(Value::as_i64)
            .unwrap_or(self.view.coins);
        let owned = owned_rods(&candidate);
        let change = PendingChange::Rod {
            level,
            coins,
            owned: owned.clone(),
        };
        let message = if !already_owned {
            format!("购买并换上了{}：-{}🪙", rod.label, rod.price)
        } else {
            format!("已换上{}", rod.label)
        };
        self.notice = Some(match self.save_change(candidate, change) {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("鱼竿保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn apply_fishing_bait(
        &mut self,
        key: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        if let Err(reason) = select_bait(&mut candidate, key) {
            self.notice = Some(reason);
            cx.notify();
            return;
        }
        let change = PendingChange::BaitSelect(key.to_string());
        self.notice = Some(match self.save_change(candidate, change) {
            Ok(_) => {
                let label = item_by_key(key).map(|item| item.label).unwrap_or("鱼饵");
                format!("鱼饵已选：{label}（已保存）")
            }
            Err(error) => format!("鱼饵保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn cast_fishing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.view.fish_bag >= self.view.fish_bag_cap as i64 {
            self.notice = Some(format!(
                "鱼篓已满（{}/{}），先卖几条鱼再抛竿。",
                self.view.fish_bag, self.view.fish_bag_cap
            ));
            window.resize(size(px(self.panel_width()), px(self.height_for())));
            cx.notify();
            return;
        }
        if !matches!(self.fishing_phase, FishingPhase::Idle) {
            return;
        }
        if self.view.satiety < 1 {
            self.notice = Some("太饿了，先吃点东西再钓。".to_string());
            cx.notify();
            return;
        }
        let Some((bait_key, _)) = self.selected_fishing_bait() else {
            self.notice = Some("没有鱼饵，先去商店买一点。".to_string());
            cx.notify();
            return;
        };
        let bait_key = bait_key.to_string();
        let Some(fish) = pick_fish_with_boost(
            &self.view.fishing_spot,
            now_ms() as u64,
            bait_boost(&bait_key),
        ) else {
            self.notice = Some("这个钓点现在没有鱼。".to_string());
            cx.notify();
            return;
        };
        let mut inventory = self.view.inventory.clone();
        if let Some((_, count)) = inventory
            .iter_mut()
            .find(|(inventory_key, _)| inventory_key == &bait_key)
        {
            *count = (*count - 1).max(0);
        }
        inventory.retain(|(_, count)| *count > 0);
        let mut candidate = self.save.clone();
        if let Some(owner) = candidate
            .as_mut()
            .and_then(|save| save.owner.as_object_mut())
        {
            let mut object = serde_json::Map::new();
            for (key, count) in &inventory {
                object.insert(key.clone(), Value::from(*count));
            }
            owner.insert("inventory".to_string(), Value::Object(object));
        }
        let change = PendingChange::BaitUsed {
            inventory: inventory.clone(),
        };
        match candidate {
            Some(candidate) => {
                if let Err(error) = self.save_change(candidate, change) {
                    self.notice = Some(format!("鱼饵保存失败，可点重试：{error}"));
                    cx.notify();
                    return;
                }
            }
            None => self.apply_change(change),
        }
        let preview = FishingPreview {
            key: fish.key.to_string(),
            label: fish.label.to_string(),
            emoji: fish.emoji,
            rarity: fish.rarity,
        };
        let bait_label = item_by_key(&bait_key)
            .map(|item| item.label)
            .unwrap_or("鱼饵");
        self.notice = Some(format!(
            "{} 鱼咬钩了！点「提竿」（消耗 1 个{bait_label}）",
            preview.emoji
        ));
        self.fishing_phase = FishingPhase::Bite(preview);
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn hook_fishing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let FishingPhase::Bite(fish) = self.fishing_phase.clone() else {
            return;
        };
        let rod = RODS
            .iter()
            .find(|rod| u32::from(rod.level) == u32::from(self.view.fishing_rod))
            .unwrap_or(&RODS[0]);
        let (gain, decay, seconds) = fish_fight_params(&fish.key, fish.rarity, rod);
        self.fishing_phase = FishingPhase::Fight {
            fish,
            progress: 20,
            gain,
            decay,
            pulls: 0,
            ends_at: Instant::now() + Duration::from_secs(seconds),
        };
        self.notice = Some("上钩了！快速连点「拉！」，别让它跑掉。".to_string());
        self.start_fishing_fight_timer(cx);
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn start_fishing_fight_timer(&mut self, cx: &mut Context<Self>) {
        self.fishing_fight_generation = self.fishing_fight_generation.wrapping_add(1);
        let generation = self.fishing_fight_generation;
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_millis(500)).await;
                let keep_going = this
                    .update(cx, |state, cx| {
                        if state.fishing_fight_generation != generation {
                            return false;
                        }
                        let FishingPhase::Fight {
                            fish,
                            progress,
                            gain,
                            decay,
                            pulls,
                            ends_at,
                        } = state.fishing_phase.clone()
                        else {
                            return false;
                        };
                        if Instant::now() >= ends_at {
                            state.fishing_phase = FishingPhase::Idle;
                            state.notice = Some("鱼脱钩了…再抛一竿试试。".to_string());
                            cx.notify();
                            return false;
                        }
                        let progress = progress.saturating_sub(decay);
                        if progress == 0 {
                            state.fishing_phase = FishingPhase::Idle;
                            state.notice = Some("鱼脱钩了…再抛一竿试试。".to_string());
                            cx.notify();
                            false
                        } else {
                            state.fishing_phase = FishingPhase::Fight {
                                fish,
                                progress,
                                gain,
                                decay,
                                pulls,
                                ends_at,
                            };
                            cx.notify();
                            true
                        }
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    fn pull_fishing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let FishingPhase::Fight {
            fish,
            progress,
            gain,
            decay,
            pulls,
            ends_at,
        } = self.fishing_phase.clone()
        else {
            return;
        };
        if Instant::now() >= ends_at {
            self.fishing_phase = FishingPhase::Idle;
            self.notice = Some("鱼脱钩了…再抛一竿试试。".to_string());
            cx.notify();
            return;
        }
        let rod = RODS
            .iter()
            .find(|rod| u32::from(rod.level) == u32::from(self.view.fishing_rod))
            .unwrap_or(&RODS[0]);
        let chance = fish_escape_chance(&fish.key, rod, &self.view.fishing_bait, pulls);
        let (seed, roll) = fishing_roll(self.fishing_seed);
        self.fishing_seed = seed;
        if roll < chance {
            self.fishing_phase = FishingPhase::Idle;
            self.fishing_fight_generation = self.fishing_fight_generation.wrapping_add(1);
            self.notice = Some(format!("鱼挣脱了！逃脱风险 {:.0}%", chance * 100.));
            cx.notify();
            return;
        }
        let next = progress.saturating_add(gain);
        if next >= 100 {
            self.fishing_phase = FishingPhase::Idle;
            self.fishing_fight_generation = self.fishing_fight_generation.wrapping_add(1);
            self.settle_manual_fish(fish, window, cx);
        } else {
            self.fishing_phase = FishingPhase::Fight {
                fish,
                progress: next,
                gain,
                decay,
                pulls: pulls.saturating_add(1),
                ends_at,
            };
            cx.notify();
        }
    }

    fn settle_manual_fish(
        &mut self,
        fish: FishingPreview,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let Some(catch) = award_manual_fish(&mut candidate, &fish.key, now_ms()) else {
            self.notice = Some("鱼获写入失败。".to_string());
            cx.notify();
            return;
        };
        let dex = candidate
            .owner
            .get("dex")
            .cloned()
            .unwrap_or_else(|| self.view.dex.clone());
        let fish_list = candidate
            .pig
            .get("fishing")
            .and_then(|fishing| fishing.get("bag"))
            .cloned()
            .unwrap_or_else(|| self.view.fish_list.clone());
        let change = PendingChange::FishCatch { dex, fish_list };
        let message = format!("钓到「{}」{}", catch.label, catch.emoji);
        self.fishing_phase = FishingPhase::Caught(fish);
        let result = self.save_change(candidate, change);
        self.notice = Some(match result {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("鱼获保存失败，可点重试：{error}"),
        });
        cx.spawn(async move |this, cx| {
            Timer::after(Duration::from_secs(5)).await;
            let _ = this.update(cx, |state, cx| {
                if matches!(state.fishing_phase, FishingPhase::Caught(_)) {
                    state.fishing_phase = FishingPhase::Idle;
                    cx.notify();
                }
            });
        })
        .detach();
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn prune_fish_undo(&mut self) {
        let now = now_ms();
        let before = self.fish_sale_undo.len();
        self.fish_sale_undo
            .retain(|undo| fish_undo_available(undo.at, now));
        if self.fish_sale_undo.len() != before {
            self.persist_fish_undo();
        }
    }

    fn persist_fish_undo(&self) {
        let Some(root) = save_root() else {
            return;
        };
        let path = root.join("piggy.fish-undo.json");
        if self.fish_sale_undo.is_empty() {
            let _ = std::fs::remove_file(&path);
        } else {
            let _ = write_fish_undo_stack(&path, &self.fish_sale_undo);
        }
    }

    fn ensure_undo_timer(&mut self, cx: &mut Context<Self>) {
        if self.undo_tick_running || self.fish_sale_undo.is_empty() {
            return;
        }
        self.undo_tick_running = true;
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_secs(1)).await;
                let keep_going = this
                    .update(cx, |state, cx| {
                        state.prune_fish_undo();
                        if state.fish_sale_undo.is_empty() {
                            state.undo_tick_running = false;
                            false
                        } else {
                            cx.notify();
                            true
                        }
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    fn undo_fish_sale(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.prune_fish_undo();
        let Some(undo) = self.fish_sale_undo.pop() else {
            self.notice = Some("没有可撤销的卖鱼记录。".to_string());
            cx.notify();
            return;
        };
        let mut candidate = undo.snapshot.clone();
        stamp_last_seen(&mut candidate);
        match self.write_candidate(&candidate) {
            Ok(_) => {
                self.view = PanelView::from_native(&candidate);
                self.save = Some(candidate);
                self.retry_save = None;
                self.fish_selected.clear();
                self.notice = Some(format!(
                    "已撤销卖鱼：退回 {} 条鱼 / -{}🪙",
                    undo.count, undo.coins
                ));
                self.persist_fish_undo();
                self.ensure_undo_timer(cx);
            }
            Err(error) => {
                self.fish_sale_undo.push(undo);
                self.persist_fish_undo();
                self.notice = Some(format!("撤销失败，可重试：{error}"));
            }
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn sell_selected_fish(
        &mut self,
        indices: Vec<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let snapshot = self.save.clone();
        let mut undo_stack: Vec<FishSaleUndo> = std::mem::take(&mut self.fish_sale_undo);
        let Some(mut candidate) = self.save.clone() else {
            self.fish_sale_undo = undo_stack;
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let batch = match sell_fish_selected(&mut candidate, &indices, now_ms()) {
            Ok(batch) => batch,
            Err(reason) => {
                self.fish_sell_confirm = None;
                self.fish_selected.clear();
                self.notice = Some(reason);
                window.resize(size(px(self.panel_width()), px(self.height_for())));
                cx.notify();
                return;
            }
        };
        let coins = candidate
            .owner
            .get("coins")
            .and_then(Value::as_i64)
            .unwrap_or(self.view.coins);
        let fish_list = candidate
            .pig
            .get("fishing")
            .and_then(|fishing| fishing.get("bag"))
            .cloned()
            .unwrap_or_else(|| self.view.fish_list.clone());
        let change = PendingChange::FishAction {
            coins,
            satiety: self.view.satiety,
            happiness: self.view.happiness,
            fish_list,
        };
        let message = format!("卖掉 {} 条鱼：+{}🪙", batch.count, batch.coins);
        self.fish_sell_confirm = None;
        self.fish_selected.clear();
        let result = self.save_change(candidate, change);
        if result.is_ok()
            && let Some(snapshot) = snapshot
        {
            undo_stack.push(FishSaleUndo {
                snapshot,
                at: now_ms(),
                count: batch.count,
                coins: batch.coins,
            });
            if undo_stack.len() > 5 {
                undo_stack.remove(0);
            }
            self.fish_sale_undo = undo_stack;
            self.persist_fish_undo();
            self.ensure_undo_timer(cx);
        } else if result.is_err() {
            self.fish_sale_undo = undo_stack;
            self.persist_fish_undo();
        }
        self.notice = Some(match result {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("批量卖鱼保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn sell_caught_fish(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let snapshot = self.save.clone();
        let mut undo_stack: Vec<FishSaleUndo> = std::mem::take(&mut self.fish_sale_undo);
        let Some(mut candidate) = self.save.clone() else {
            self.fish_sale_undo = undo_stack;
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let sale = match sell_fish(&mut candidate, index, now_ms()) {
            Ok(sale) => sale,
            Err(reason) => {
                self.notice = Some(reason);
                cx.notify();
                return;
            }
        };
        let coins = candidate
            .owner
            .get("coins")
            .and_then(Value::as_i64)
            .unwrap_or(self.view.coins);
        let fish_list = candidate
            .pig
            .get("fishing")
            .and_then(|fishing| fishing.get("bag"))
            .cloned()
            .unwrap_or_else(|| self.view.fish_list.clone());
        let change = PendingChange::FishAction {
            coins,
            satiety: self.view.satiety,
            happiness: self.view.happiness,
            fish_list,
        };
        self.fish_selected.clear();
        let price = sale.price;
        let message = format!("卖掉「{}」：+{}🪙", sale.label, price);
        let result = self.save_change(candidate, change);
        if result.is_ok()
            && let Some(snapshot) = snapshot
        {
            undo_stack.push(FishSaleUndo {
                snapshot,
                at: now_ms(),
                count: 1,
                coins: price,
            });
            if undo_stack.len() > 5 {
                undo_stack.remove(0);
            }
            self.fish_sale_undo = undo_stack;
            self.persist_fish_undo();
            self.ensure_undo_timer(cx);
        } else if result.is_err() {
            self.fish_sale_undo = undo_stack;
            self.persist_fish_undo();
        }
        self.notice = Some(match result {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("卖鱼保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn feed_caught_fish(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let feed = match feed_fish(&mut candidate, index, now_ms()) {
            Ok(feed) => feed,
            Err(reason) => {
                self.notice = Some(reason);
                cx.notify();
                return;
            }
        };
        let satiety = candidate
            .pig
            .get("satiety")
            .and_then(Value::as_u64)
            .map(|value| value.min(100) as u8)
            .unwrap_or(self.view.satiety);
        let happiness = candidate
            .pig
            .get("happiness")
            .and_then(Value::as_u64)
            .map(|value| value.min(100) as u8)
            .unwrap_or(self.view.happiness);
        let fish_list = candidate
            .pig
            .get("fishing")
            .and_then(|fishing| fishing.get("bag"))
            .cloned()
            .unwrap_or_else(|| self.view.fish_list.clone());
        let change = PendingChange::FishAction {
            coins: self.view.coins,
            satiety,
            happiness,
            fish_list,
        };
        let message = format!(
            "喂了「{}」：饱食 +{} · 心情 +{}",
            feed.label, feed.satiety, feed.happiness
        );
        self.notice = Some(match self.save_change(candidate, change) {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("喂鱼保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn render_fishing(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.fishing_phase = FishingPhase::Idle;
            this.fishing_fight_generation = this.fishing_fight_generation.wrapping_add(1);
            this.route = Route::Home;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });

        let has_bait = self.selected_fishing_bait().is_some();
        let bait_note = ["bait_worm", "bait_shrimp", "bait_glow"]
            .into_iter()
            .filter_map(|key| {
                let item = item_by_key(key)?;
                let count = self
                    .view
                    .inventory
                    .iter()
                    .find(|(inventory_key, _)| inventory_key == key)
                    .map(|(_, count)| *count)
                    .unwrap_or(0);
                Some(format!("{}{}", item.emoji, count))
            })
            .collect::<Vec<_>>()
            .join(" ");
        let manual: AnyElement = match self.fishing_phase.clone() {
            FishingPhase::Idle => div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .py(px(7.))
                .border_b(px(1.5))
                .border_color(rgb(theme::BORDER_LIGHT))
                .border_dashed()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(theme::TEXT))
                                .child("手动钓鱼"),
                        )
                        .child(
                            div()
                                .text_size(px(9.5))
                                .line_height(px(13.))
                                .text_color(rgb(theme::TEXT_2))
                                .child(format!("抛竿 → 提竿 → 搏斗 · 鱼饵 {bait_note}")),
                        ),
                )
                .child(if has_bait {
                    mini_button("fish-cast", "抛竿", true)
                        .on_click(cx.listener(|this, _, window, cx| this.cast_fishing(window, cx)))
                        .into_any_element()
                } else {
                    div()
                        .flex_none()
                        .px(px(6.))
                        .py(px(3.))
                        .rounded(px(50.))
                        .bg(rgb(theme::BG_DISABLED))
                        .text_size(px(9.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(theme::TEXT_DISABLED))
                        .child("没鱼饵")
                        .into_any_element()
                })
                .into_any_element(),
            FishingPhase::Bite(fish) => div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .py(px(7.))
                .border_b(px(1.5))
                .border_color(rgb(theme::BORDER_LIGHT))
                .border_dashed()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(px(11.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(theme::TEXT))
                                .child(format!(
                                    "{} {} · {} 咬钩了！",
                                    fish.emoji,
                                    fish.label,
                                    rarity_label(fish.rarity)
                                )),
                        )
                        .child(
                            div()
                                .text_size(px(9.5))
                                .text_color(rgb(theme::TEXT_2))
                                .child("快点「提竿」，别让它跑了。"),
                        ),
                )
                .child(
                    mini_button("fish-hook", "提竿", true)
                        .on_click(cx.listener(|this, _, window, cx| this.hook_fishing(window, cx))),
                )
                .into_any_element(),
            FishingPhase::Fight {
                fish,
                progress,
                pulls,
                ends_at,
                ..
            } => {
                let left = ends_at.saturating_duration_since(Instant::now()).as_secs();
                let rod = RODS
                    .iter()
                    .find(|rod| u32::from(rod.level) == u32::from(self.view.fishing_rod))
                    .unwrap_or(&RODS[0]);
                let escape =
                    fish_escape_chance(&fish.key, rod, &self.view.fishing_bait, pulls) * 100.;
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .py(px(7.))
                    .border_b(px(1.5))
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .border_dashed()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(format!(
                                        "🎣 {} · 剩 {left}s · 逃脱 {escape:.0}%",
                                        fish.label
                                    )),
                            )
                            .child(mini_button("fish-pull", "拉！", true).on_click(cx.listener(
                                |this, _, window, cx| {
                                    this.pull_fishing(window, cx);
                                },
                            ))),
                    )
                    .child(labelled_bar(
                        "搏斗",
                        format!("{progress}%"),
                        f32::from(progress),
                        MeterColor::Warning,
                    ))
                    .into_any_element()
            }
            FishingPhase::Caught(fish) => div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .py(px(7.))
                .border_b(px(1.5))
                .border_color(rgb(theme::BORDER_LIGHT))
                .border_dashed()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(px(11.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(theme::TEXT))
                                .child(format!("✅ 钓到「{}」{}", fish.label, fish.emoji)),
                        )
                        .child(
                            div()
                                .text_size(px(9.5))
                                .text_color(rgb(theme::TEXT_2))
                                .child("鱼已经放进鱼篓。"),
                        ),
                )
                .child(
                    mini_button("fish-again", "再来一竿", false).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.fishing_phase = FishingPhase::Idle;
                            cx.notify();
                        },
                    )),
                )
                .into_any_element(),
        };
        let mut spots = div().flex().flex_col();
        for (index, spot) in SPOTS.iter().enumerate() {
            let current = self.view.fishing_spot == spot.key;
            let owned = self.view.owned_spots.iter().any(|owned| owned == spot.key);
            let spot_control = if current {
                div()
                    .flex_none()
                    .px(px(6.))
                    .py(px(2.))
                    .rounded(px(50.))
                    .bg(rgb(theme::PRIMARY))
                    .text_size(px(9.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(gpui::white())
                    .child("使用中")
                    .into_any_element()
            } else if owned {
                mini_button(
                    gpui::SharedString::from(format!("spot-{}", spot.key)),
                    "切换",
                    false,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_fishing_spot(spot.key, window, cx);
                }))
                .into_any_element()
            } else if self.view.coins >= spot.price {
                mini_button(
                    gpui::SharedString::from(format!("spot-{}", spot.key)),
                    format!("{}🪙", spot.price),
                    true,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_fishing_spot(spot.key, window, cx);
                }))
                .into_any_element()
            } else {
                div()
                    .flex_none()
                    .px(px(6.))
                    .py(px(2.))
                    .rounded(px(50.))
                    .bg(rgb(theme::BG_DISABLED))
                    .text_size(px(9.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT_DISABLED))
                    .child("金币不足")
                    .into_any_element()
            };
            let color = [TileColor::Blue, TileColor::Teal, TileColor::Yellow][index % 3];
            spots = spots.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .py(px(4.))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(30.))
                            .rounded(px(9.))
                            .bg(rgb(color.hex()))
                            .shadow(vec![theme::tile_shadow(2.)])
                            .child(div().text_size(px(16.)).child(spot.emoji)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(11.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::TEXT))
                            .child(spot.label),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_size(px(9.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme::TEXT_2))
                            .child(if spot.price == 0 {
                                "免费".to_string()
                            } else {
                                format!("{}🪙 解锁", spot.price)
                            }),
                    )
                    .child(spot_control),
            );
        }

        let mut rods = div().flex().flex_col();
        for rod in RODS {
            let current = self.view.fishing_rod == rod.level;
            let owned = self.view.owned_rods.contains(&rod.level);
            let rod_control = if current {
                div()
                    .flex_none()
                    .px(px(6.))
                    .py(px(2.))
                    .rounded(px(50.))
                    .bg(rgb(theme::PRIMARY))
                    .text_size(px(9.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(gpui::white())
                    .child("使用中")
                    .into_any_element()
            } else if owned {
                mini_button(
                    gpui::SharedString::from(format!("rod-{}", rod.level)),
                    "切换",
                    false,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_fishing_rod(rod.level, window, cx);
                }))
                .into_any_element()
            } else if self.view.coins >= rod.price {
                mini_button(
                    gpui::SharedString::from(format!("rod-{}", rod.level)),
                    format!("{}🪙", rod.price),
                    true,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_fishing_rod(rod.level, window, cx);
                }))
                .into_any_element()
            } else {
                div()
                    .flex_none()
                    .px(px(6.))
                    .py(px(2.))
                    .rounded(px(50.))
                    .bg(rgb(theme::BG_DISABLED))
                    .text_size(px(9.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT_DISABLED))
                    .child("金币不足")
                    .into_any_element()
            };
            rods = rods.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .py(px(4.))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(30.))
                            .rounded(px(9.))
                            .bg(rgb(TileColor::Brown.hex()))
                            .shadow(vec![theme::tile_shadow(2.)])
                            .child(div().text_size(px(16.)).child(rod.emoji)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(rod.label),
                            )
                            .child(
                                div()
                                    .text_size(px(8.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(format!(
                                        "难度 {:.2} · 稀有 ×{:.1}",
                                        rod.difficulty, rod.rare
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_size(px(9.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme::TEXT_2))
                            .child(if rod.price == 0 {
                                "自带".to_string()
                            } else {
                                format!("{}🪙", rod.price)
                            }),
                    )
                    .child(rod_control),
            );
        }

        let fish_entries = self.view.fish_list.as_array().cloned().unwrap_or_default();
        let mut fish_rows = div().flex().flex_col();
        if fish_entries.is_empty() {
            fish_rows = fish_rows.child(
                div()
                    .py(px(3.))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child("鱼篓是空的，先钓一条。"),
            );
        } else {
            for (index, entry) in fish_entries.iter().enumerate() {
                if index >= FISH_ROWS_SHOWN {
                    break;
                }
                let emoji = entry
                    .get("emoji")
                    .and_then(Value::as_str)
                    .unwrap_or("🐟")
                    .to_string();
                let label = entry
                    .get("label")
                    .and_then(Value::as_str)
                    .unwrap_or("鱼")
                    .to_string();
                let rarity = entry
                    .get("rarity")
                    .and_then(Value::as_str)
                    .unwrap_or("common");
                let (size_cm, price) = fish_entry_measure(entry, index as u64);
                let (satiety_gain, _) = fish_feed_gain(rarity);
                fish_rows = fish_rows.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .py(px(4.))
                        .border_b(px(1.))
                        .border_color(rgb(theme::BORDER_LIGHT))
                        .border_dashed()
                        .child(
                            mini_button(
                                gpui::SharedString::from(format!("fish-select-{index}")),
                                if self.fish_selected.contains(&index) {
                                    "☑"
                                } else {
                                    "☐"
                                },
                                self.fish_selected.contains(&index),
                            )
                            .on_click(cx.listener(
                                move |this, _, window, cx| {
                                    if let Some(position) =
                                        this.fish_selected.iter().position(|value| *value == index)
                                    {
                                        this.fish_selected.remove(position);
                                    } else {
                                        this.fish_selected.push(index);
                                    }
                                    window.resize(size(
                                        px(this.panel_width()),
                                        px(this.height_for()),
                                    ));
                                    cx.notify();
                                },
                            )),
                        )
                        .child(
                            div()
                                .id(gpui::SharedString::from(format!("fish-detail-{index}")))
                                .flex_none()
                                .cursor_pointer()
                                .text_size(px(15.))
                                .child(gpui::SharedString::from(emoji))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.selected_fish = Some(index);
                                    cx.notify();
                                })),
                        )
                        .child(
                            div()
                                .id(gpui::SharedString::from(format!("fish-name-{index}")))
                                .flex()
                                .flex_1()
                                .min_w_0()
                                .flex_col()
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.selected_fish = Some(index);
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(10.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(theme::TEXT))
                                        .child(gpui::SharedString::from(label)),
                                )
                                .child(
                                    div()
                                        .text_size(px(9.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(theme::TEXT_2))
                                        .child(format!(
                                            "{} · {} cm · 值{}🪙",
                                            rarity_label(rarity),
                                            size_cm,
                                            price
                                        )),
                                ),
                        )
                        .child(
                            mini_button(
                                gpui::SharedString::from(format!("sell-fish-{index}")),
                                format!("卖{price}🪙"),
                                false,
                            )
                            .on_click(cx.listener(
                                move |this, _, window, cx| {
                                    this.sell_caught_fish(index, window, cx);
                                },
                            )),
                        )
                        .child(
                            mini_button(
                                gpui::SharedString::from(format!("feed-fish-{index}")),
                                format!("喂+{satiety_gain}"),
                                true,
                            )
                            .on_click(cx.listener(
                                move |this, _, window, cx| {
                                    this.feed_caught_fish(index, window, cx);
                                },
                            )),
                        ),
                );
            }
        }
        if fish_entries.len() > FISH_ROWS_SHOWN {
            fish_rows = fish_rows.child(
                div()
                    .py(px(4.))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child(format!(
                        "还有 {} 条未展开；可使用「全部卖出」",
                        fish_entries.len() - FISH_ROWS_SHOWN
                    )),
            );
        }
        let mut bait_chips = div().flex().gap(px(4.)).mb(px(4.));
        for (key, emoji, label) in [
            ("bait_worm", "🪱", "蚯蚓"),
            ("bait_shrimp", "🦐", "鲜虾"),
            ("bait_glow", "✨", "夜光"),
        ] {
            let count = self
                .view
                .inventory
                .iter()
                .find(|(inventory_key, _)| inventory_key == key)
                .map(|(_, count)| *count)
                .unwrap_or(0);
            bait_chips = bait_chips.child(
                filter_chip(
                    gpui::SharedString::from(format!("bait-{key}")),
                    emoji,
                    label,
                    Some(count),
                    self.view.fishing_bait == key,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_fishing_bait(key, window, cx);
                })),
            );
        }
        let mut bait_buy = div().flex().gap(px(4.)).mb(px(4.));
        for (key, emoji) in [
            ("bait_worm", "🪱"),
            ("bait_shrimp", "🦐"),
            ("bait_glow", "✨"),
        ] {
            bait_buy = bait_buy.child(
                mini_button(
                    gpui::SharedString::from(format!("buy-{key}")),
                    format!("{emoji}+5"),
                    false,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.buy_fishing_bait(key, window, cx);
                })),
            );
        }
        let fish_detail: AnyElement = match self.selected_fish {
            Some(index) => self
                .view
                .fish_list
                .as_array()
                .and_then(|fish| fish.get(index))
                .map(|entry| {
                    let label = entry.get("label").and_then(Value::as_str).unwrap_or("鱼");
                    let emoji = entry.get("emoji").and_then(Value::as_str).unwrap_or("🐟");
                    let rarity = entry
                        .get("rarity")
                        .and_then(Value::as_str)
                        .unwrap_or("common");
                    let (size, price) = fish_entry_measure(entry, index as u64);
                    let caught = entry
                        .get("caughtAt")
                        .and_then(Value::as_i64)
                        .map(format_caught_at)
                        .unwrap_or_else(|| "—".to_string());
                    div()
                        .mb(px(6.))
                        .px(px(9.))
                        .py(px(7.))
                        .rounded(px(12.))
                        .border_2()
                        .border_color(rgb(theme::BORDER_LIGHT))
                        .bg(rgb(theme::BG_CONTENT))
                        .text_size(px(9.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_BODY))
                        .child(format!(
                            "📋 {emoji} {label} · {} · {size}cm · 值{price}🪙 · 钓于 {caught}",
                            rarity_label(rarity)
                        ))
                        .into_any_element()
                })
                .unwrap_or_else(|| div().into_any_element()),
            None => div().into_any_element(),
        };
        let mut rarity_chips = div().flex().gap(px(4.)).flex_wrap();
        for (rarity, label) in [
            ("common", "普通"),
            ("uncommon", "少见"),
            ("rare", "稀有"),
            ("legend", "传说"),
        ] {
            let indices: Vec<usize> = fish_entries
                .iter()
                .enumerate()
                .filter(|(_, entry)| {
                    entry
                        .get("rarity")
                        .and_then(Value::as_str)
                        .unwrap_or("common")
                        == rarity
                })
                .map(|(index, _)| index)
                .collect();
            if indices.is_empty() {
                continue;
            }
            let selected = indices
                .iter()
                .all(|index| self.fish_selected.contains(index));
            rarity_chips = rarity_chips.child(
                mini_button(
                    gpui::SharedString::from(format!("fish-rarity-{rarity}")),
                    format!("{label} {}", indices.len()),
                    selected,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    if !this.fish_selected.is_empty()
                        && this
                            .fish_selected
                            .iter()
                            .all(|index| indices.contains(index))
                        && !indices.is_empty()
                    {
                        this.fish_selected.clear();
                    } else {
                        this.fish_selected = indices.clone();
                    }
                    window.resize(size(px(this.panel_width()), px(this.height_for())));
                    cx.notify();
                })),
            );
        }
        let valid_selected: Vec<usize> = self
            .fish_selected
            .iter()
            .copied()
            .filter(|index| *index < fish_entries.len())
            .collect();
        let selected_total: i64 = valid_selected
            .iter()
            .map(|index| fish_entry_measure(&fish_entries[*index], *index as u64).1)
            .sum();
        let mut selection_tools = div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .mb(px(4.))
            .child(rarity_chips);
        if !valid_selected.is_empty() {
            let selected_count = valid_selected.len();
            let selected_indices = valid_selected.clone();
            let sell_selected = mini_button("sell-selected-fish", "卖出选中", true).on_click(
                cx.listener(move |this, _, window, cx| {
                    this.fish_sell_confirm = Some(selected_indices.clone());
                    window.resize(size(px(this.panel_width()), px(this.height_for())));
                    cx.notify();
                }),
            );
            let clear = mini_button("clear-fish-selection", "清空", false).on_click(cx.listener(
                |this, _, window, cx| {
                    this.fish_selected.clear();
                    window.resize(size(px(this.panel_width()), px(this.height_for())));
                    cx.notify();
                },
            ));
            selection_tools = selection_tools.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .text_size(px(9.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::TEXT_BODY))
                            .child(format!("已选 {} 条 · {}🪙", selected_count, selected_total)),
                    )
                    .child(sell_selected)
                    .child(clear),
            );
        }
        let undo_bar =
            if let Some(undo) = self
                .fish_sale_undo
                .last()
                .filter(|undo| fish_undo_available(undo.at, now_ms()))
            {
                let count = undo.count;
                let coins = undo.coins;
                let remaining =
                    ((FISH_UNDO_MS - (now_ms().saturating_sub(undo.at))).max(0) + 999) / 1000;
                let stack_len = self.fish_sale_undo.len();
                let mut label = format!("已卖 {count} 条 +{coins}🪙 · 剩余 {remaining}s");
                if stack_len > 1 {
                    label.push_str(&format!(" · 可撤销 {stack_len} 笔"));
                }
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(6.))
                    .p(px(7.))
                    .mb(px(4.))
                    .rounded(px(10.))
                    .bg(rgb(theme::BG_INPUT))
                    .border(px(1.))
                    .border_color(rgb(theme::BORDER))
                    .child(
                        div()
                            .text_size(px(9.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme::TEXT_BODY))
                            .child(label),
                    )
                    .child(mini_button("undo-fish-sale", "撤销", false).on_click(
                        cx.listener(|this, _, window, cx| this.undo_fish_sale(window, cx)),
                    ))
                    .into_any_element()
            } else {
                div().into_any_element()
            };
        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
            .child(app_header(
                "🎣",
                "钓鱼",
                Some(format!("鱼篓 {}/{}", self.view.fish_bag, self.view.fish_bag_cap).into()),
                on_back,
            ))
            .child(
                if fish_over_cap(self.view.fish_bag, self.view.fish_bag_cap) {
                    div()
                        .mb(px(4.))
                        .px(px(7.))
                        .py(px(3.))
                        .rounded(px(8.))
                        .bg(rgb(theme::BG_DISABLED))
                        .text_size(px(9.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(TileColor::Red.hex()))
                        .child(format!(
                            "鱼篓超限 {} 条，先卖鱼再抛竿",
                            self.view.fish_bag - self.view.fish_bag_cap as i64
                        ))
                        .into_any_element()
                } else {
                    div().into_any_element()
                },
            )
            .child(bait_chips)
            .child(bait_buy)
            .child(manual)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .py(px(7.))
                    .border_b(px(1.5))
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .border_dashed()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child("自动钓鱼"),
                            )
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .line_height(px(13.))
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(if self.view.auto_fish {
                                        if self.view.auto_fish_at > 0 {
                                            format!(
                                                "下一次收竿 · {}",
                                                format_clock(
                                                    ((self.view.auto_fish_at - now_ms()).max(0)
                                                        / 1_000)
                                                        as u64
                                                )
                                            )
                                        } else {
                                            "自动钓鱼中…".to_string()
                                        }
                                    } else {
                                        "开启后按间隔自动收竿，离线也会结算。".to_string()
                                    }),
                            ),
                    )
                    .child(
                        switch("auto-fish", self.view.auto_fish).on_click(cx.listener(
                            |this, _, window, cx| {
                                this.apply_auto_fish(!this.view.auto_fish, window, cx);
                            },
                        )),
                    ),
            )
            .child(section_title("鱼篓", None))
            .child(selection_tools)
            .child(undo_bar)
            .child(if fish_entries.is_empty() {
                div().into_any_element()
            } else {
                let total: i64 = fish_entries
                    .iter()
                    .enumerate()
                    .map(|(index, entry)| fish_entry_measure(entry, index as u64).1)
                    .sum();
                let all_indices: Vec<usize> = (0..fish_entries.len()).collect();
                let batch = mini_button("sell-all-fish", format!("全部卖出 {total}🪙"), false)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.fish_sell_confirm = Some(all_indices.clone());
                        window.resize(size(px(this.panel_width()), px(this.height_for())));
                        cx.notify();
                    }));
                div()
                    .flex()
                    .justify_end()
                    .mb(px(4.))
                    .child(batch)
                    .into_any_element()
            })
            .child(if let Some(indices) = self.fish_sell_confirm.clone() {
                let valid: Vec<usize> = indices
                    .into_iter()
                    .filter(|index| *index < fish_entries.len())
                    .collect();
                let count = valid.len();
                let total: i64 = valid
                    .iter()
                    .map(|index| fish_entry_measure(&fish_entries[*index], *index as u64).1)
                    .sum();
                let confirm = mini_button("confirm-sell-all-fish", "确认卖出", true).on_click(
                    cx.listener(move |this, _, window, cx| {
                        this.sell_selected_fish(valid.clone(), window, cx);
                    }),
                );
                let cancel = mini_button("cancel-sell-all-fish", "取消", false).on_click(
                    cx.listener(|this, _, window, cx| {
                        this.fish_sell_confirm = None;
                        window.resize(size(px(this.panel_width()), px(this.height_for())));
                        cx.notify();
                    }),
                );
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(6.))
                    .p(px(8.))
                    .mb(px(6.))
                    .rounded(px(12.))
                    .bg(rgb(theme::BG_INPUT))
                    .border(px(1.5))
                    .border_color(rgb(theme::PRIMARY))
                    .child(
                        div()
                            .text_size(px(10.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::TEXT))
                            .child(format!("卖出 {count} 条鱼，共 {total}🪙")),
                    )
                    .child(div().flex().gap(px(4.)).child(confirm).child(cancel))
                    .into_any_element()
            } else {
                div().into_any_element()
            })
            .child(fish_detail)
            .child(fish_rows)
            .child(div().mt(px(6.)).child(section_title("钓点", None)))
            .child(spots)
            .child(div().mt(px(8.)).child(section_title("鱼竿", None)))
            .child(rods)
            .child(
                div()
                    .mt(px(8.))
                    .text_size(px(9.5))
                    .line_height(px(14.))
                    .text_color(rgb(theme::TEXT_2))
                    .child("自动钓鱼会写到存档；手动抛竿/搏斗仍待接。"),
            )
    }

    fn skin_unlocked(&self, key: &str) -> bool {
        if key == "default" {
            return true;
        }
        if let Some(skin) = SKINS.iter().find(|skin| skin.key == key) {
            return skin.source != "职业解锁"
                || self.dex_acquired(DexSection::Skins, key).is_some();
        }
        self.view.custom_skins.iter().any(|skin| skin.key == key)
    }

    fn apply_skin_change(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        if !self.skin_unlocked(key) {
            self.notice = Some("这款皮肤还没解锁。".to_string());
            cx.notify();
            return;
        }
        if self.view.current_skin == key {
            self.notice = Some("已经在用这款皮肤。".to_string());
            cx.notify();
            return;
        }
        let label = if key == "default" {
            "默认小猪".to_string()
        } else if let Some(skin) = SKINS.iter().find(|skin| skin.key == key) {
            skin.label.to_string()
        } else {
            self.view
                .custom_skins
                .iter()
                .find(|skin| skin.key == key)
                .map(|skin| skin.label.clone())
                .unwrap_or_else(|| key.to_string())
        };
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            set_skin_in_save(save, key);
        }
        let change = PendingChange::Skin(key.to_string());
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) if has_save => format!("已换上 {label}（已保存）"),
            Ok(_) => format!("已换上 {label}（未找到可写入的存档）"),
            Err(error) => format!("换肤保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn render_skins(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.route = Route::Home;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });

        let mut entries: Vec<(String, String, String, String, String, bool)> = vec![(
            "default".to_string(),
            "默认小猪".to_string(),
            "🐷".to_string(),
            "熟悉的小猪。".to_string(),
            "dsh-piggy".to_string(),
            true,
        )];
        for skin in SKINS {
            let unlocked = if skin.source == "职业解锁" {
                self.dex_acquired(DexSection::Skins, skin.key).is_some()
            } else {
                true
            };
            entries.push((
                skin.key.to_string(),
                skin.label.to_string(),
                skin.emoji.to_string(),
                skin.description.to_string(),
                skin.source.to_string(),
                unlocked,
            ));
        }
        for skin in &self.view.custom_skins {
            entries.push((
                skin.key.clone(),
                skin.label.clone(),
                skin.emoji.clone(),
                skin.description.clone(),
                format!("玩家 · {}", skin.author),
                true,
            ));
        }

        let unlocked_count = entries.iter().filter(|entry| entry.5).count();
        let mut list = div().flex().flex_col();
        for (key, label, emoji, description, source, unlocked) in entries {
            let current = self.view.current_skin == key;
            let control = if current {
                div()
                    .flex_none()
                    .px(px(7.))
                    .py(px(3.))
                    .rounded(px(50.))
                    .border_2()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .bg(rgb(theme::PRIMARY))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(gpui::white())
                    .child("使用中")
                    .into_any_element()
            } else if !unlocked {
                div()
                    .flex_none()
                    .px(px(7.))
                    .py(px(3.))
                    .rounded(px(50.))
                    .border_2()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .bg(rgb(theme::BG_DISABLED))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT_DISABLED))
                    .child("🔒 职业解锁")
                    .into_any_element()
            } else {
                let key = key.clone();
                mini_button(
                    gpui::SharedString::from(format!("skin-use-{key}")),
                    "使用",
                    true,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_skin_change(&key, window, cx);
                }))
                .into_any_element()
            };
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .py(px(6.))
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
                            .bg(if unlocked {
                                rgb(TileColor::Purple.hex())
                            } else {
                                rgb(theme::BG_DISABLED)
                            })
                            .opacity(if unlocked { 1. } else { 0.5 })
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
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(label),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(if unlocked {
                                        if description.is_empty() {
                                            source
                                        } else {
                                            format!("{description} · {source}")
                                        }
                                    } else {
                                        "完成对应职业工作后解锁".to_string()
                                    }),
                            ),
                    )
                    .child(control),
            );
        }

        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
            .child(app_header(
                "🎨",
                "换肤",
                Some(
                    format!(
                        "{} / {}",
                        unlocked_count,
                        self.view.custom_skins.len() + SKINS.len() + 1
                    )
                    .into(),
                ),
                on_back,
            ))
            .child(
                div()
                    .mb(px(4.))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child("换肤会写回 piggy.save.json；形态优先显示。"),
            )
            .child(list)
    }

    fn apply_travel(
        &mut self,
        trip: &'static piggy_core::travel::Trip,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.recall_confirm = false;
        if self.view.study_activity.is_some() {
            self.notice = Some("上课中，不能出发。".to_string());
            cx.notify();
            return;
        }
        if self.view.work_activity.is_some() {
            self.notice = Some("打工中，不能出发。".to_string());
            cx.notify();
            return;
        }
        if self.view.interest_activity.is_some() {
            self.notice = Some("兴趣课中，不能出发。".to_string());
            cx.notify();
            return;
        }
        let astronaut_unlocked = self.dex_acquired(DexSection::Skins, "astronaut").is_some();
        if let Some(reason) = travel_block_reason(
            trip,
            self.view.coins,
            self.view.satiety,
            self.view.health,
            astronaut_unlocked,
            self.view.activity.is_some() || self.view.study_activity.is_some(),
        ) {
            self.notice = Some(reason);
            cx.notify();
            return;
        }
        let now = now_ms();
        let activity = TripActivity::start(trip, now, travel_duration_seconds(trip.minutes));
        let activity_value = activity.to_value();
        let coins = self.view.coins - trip.cost;
        let happiness = (i64::from(self.view.happiness) + trip.happiness).clamp(0, 100) as u8;
        let satiety = (i64::from(self.view.satiety) + trip.satiety).clamp(0, 100) as u8;
        let change = PendingChange::Travel {
            coins,
            happiness,
            satiety,
            souvenirs: self.view.souvenir_list.clone(),
            dex: self.view.dex.clone(),
            activity: Some(activity_value.clone()),
        };
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            if let Some(owner) = save.owner.as_object_mut() {
                owner.insert("coins".to_string(), Value::from(coins));
            }
            if let Some(pig) = save.pig.as_object_mut() {
                pig.insert("happiness".to_string(), Value::from(happiness));
                pig.insert("satiety".to_string(), Value::from(satiety));
                pig.insert("activity".to_string(), activity_value);
            }
        }
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        let left = format_clock(activity.seconds_left(now));
        let succeeded = result.is_ok();
        self.notice = Some(match result {
            Ok(_) if has_save => format!(
                "出发去{}：-{}🪙 · 心情+{} · 饱食{} · {} 后回来（已保存）",
                trip.label, trip.cost, trip.happiness, trip.satiety, left
            ),
            Ok(_) => format!(
                "出发去{}：-{}🪙 · 心情+{} · 饱食{} · {} 后回来（未找到可写入的存档）",
                trip.label, trip.cost, trip.happiness, trip.satiety, left
            ),
            Err(error) => format!("出发保存失败，可点重试：{error}"),
        });
        if succeeded {
            self.start_travel_timer(cx);
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn start_travel_timer(&mut self, cx: &mut Context<Self>) {
        if self.view.activity.is_none() || self.retry_save.is_some() {
            return;
        }
        self.travel_generation = self.travel_generation.wrapping_add(1);
        let generation = self.travel_generation;
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_secs(1)).await;
                let keep_going = this
                    .update(cx, |state, cx| {
                        if state.travel_generation != generation {
                            return false;
                        }
                        let Some(activity) = state.view.activity.clone() else {
                            return false;
                        };
                        if activity.is_due(now_ms()) {
                            state.settle_travel(cx);
                            cx.notify();
                            false
                        } else {
                            cx.notify();
                            true
                        }
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    fn ensure_travel_timer(&mut self, cx: &mut Context<Self>) {
        if self.view.activity.is_some() && self.travel_generation == 0 && self.retry_save.is_none()
        {
            self.start_travel_timer(cx);
        }
    }

    fn settle_travel(&mut self, cx: &mut Context<Self>) {
        self.recall_confirm = false;
        self.travel_generation = self.travel_generation.wrapping_add(1);
        let Some(activity) = self.view.activity.clone() else {
            self.notice = Some("没有进行中的旅行。".to_string());
            cx.notify();
            return;
        };
        let Some(trip) = trip_by_key(&activity.key) else {
            self.notice = Some("旅行目的地不在目录中。".to_string());
            cx.notify();
            return;
        };
        let now = now_ms();
        let pick = pick_souvenir(trip, now as u64);
        let mut souvenirs = self
            .view
            .souvenir_list
            .as_array()
            .cloned()
            .unwrap_or_default();
        souvenirs.push(serde_json::json!({
            "key": pick.key,
            "emoji": pick.emoji,
            "label": pick.label,
            "rarity": pick.rarity,
            "story": pick.story,
            "from": trip.key,
            "fromLabel": trip.label,
            "gotAt": now,
        }));
        let souvenir_list = Value::Array(souvenirs);
        let mut dex = self.view.dex.clone();
        if !dex.is_object() {
            dex = Value::Object(Default::default());
        }
        if let Some(root) = dex.as_object_mut() {
            let mut sections = root
                .get("souvenirs")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let mut record = sections
                .get(pick.key)
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let count = record.get("count").and_then(Value::as_i64).unwrap_or(0) + 1;
            record.insert("count".to_string(), Value::from(count));
            record
                .entry("firstAt".to_string())
                .or_insert(Value::from(now));
            sections.insert(pick.key.to_string(), Value::Object(record));
            root.insert("souvenirs".to_string(), Value::Object(sections));
        }

        let change = PendingChange::Travel {
            coins: self.view.coins,
            happiness: self.view.happiness,
            satiety: self.view.satiety,
            souvenirs: souvenir_list.clone(),
            dex: dex.clone(),
            activity: None,
        };
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            if let Some(owner) = save.owner.as_object_mut() {
                owner.insert("souvenirs".to_string(), souvenir_list);
                owner.insert("dex".to_string(), dex);
            }
            if let Some(pig) = save.pig.as_object_mut() {
                pig.insert("activity".to_string(), Value::Null);
            }
        }
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) if has_save => format!(
                "从{}回来：带回「{}」{}（已保存）",
                trip.label,
                pick.label,
                rarity_label(pick.rarity)
            ),
            Ok(_) => format!(
                "从{}回来：带回「{}」{}（未找到可写入的存档）",
                trip.label,
                pick.label,
                rarity_label(pick.rarity)
            ),
            Err(error) => format!("旅行结算保存失败，可点重试：{error}"),
        });
        cx.notify();
    }

    fn recall_travel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.recall_confirm = false;
        self.travel_generation = self.travel_generation.wrapping_add(1);
        let Some(activity) = self.view.activity.clone() else {
            self.notice = Some("没有进行中的旅行。".to_string());
            cx.notify();
            return;
        };
        let refund = activity.recall_refund(now_ms());
        let coins = self.view.coins + refund.coins;
        let happiness = (i64::from(self.view.happiness) - refund.happiness).clamp(0, 100) as u8;
        let satiety = (i64::from(self.view.satiety) + refund.satiety).clamp(0, 100) as u8;
        let change = PendingChange::Travel {
            coins,
            happiness,
            satiety,
            souvenirs: self.view.souvenir_list.clone(),
            dex: self.view.dex.clone(),
            activity: None,
        };
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            if let Some(owner) = save.owner.as_object_mut() {
                owner.insert("coins".to_string(), Value::from(coins));
            }
            if let Some(pig) = save.pig.as_object_mut() {
                pig.insert("happiness".to_string(), Value::from(happiness));
                pig.insert("satiety".to_string(), Value::from(satiety));
                pig.insert("activity".to_string(), Value::Null);
            }
        }
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) if has_save => format!(
                "提前召回：+{}🪙 · -{}💗 · +{}🍚（已保存）",
                refund.coins, refund.happiness, refund.satiety
            ),
            Ok(_) => format!(
                "提前召回：+{}🪙 · -{}💗 · +{}🍚（未找到可写入的存档）",
                refund.coins, refund.happiness, refund.satiety
            ),
            Err(error) => format!("召回保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn sell_souvenir(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let (coins, souvenirs, label, emoji, price) =
            match sell_souvenir_change(self.view.coins, &self.view.souvenir_list, index) {
                Ok(result) => result,
                Err(reason) => {
                    self.notice = Some(reason);
                    cx.notify();
                    return;
                }
            };
        let change = PendingChange::SellSouvenir {
            coins,
            souvenirs: souvenirs.clone(),
        };
        let mut candidate = self.save.clone();
        if let Some(owner) = candidate
            .as_mut()
            .and_then(|save| save.owner.as_object_mut())
        {
            owner.insert("coins".to_string(), Value::from(coins));
            owner.insert("souvenirs".to_string(), souvenirs);
            let mut stats = owner
                .get("stats")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let sales = stats.get("sales").and_then(Value::as_i64).unwrap_or(0) + 1;
            stats.insert("sales".to_string(), Value::from(sales));
            owner.insert("stats".to_string(), Value::Object(stats));
        }
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                crate::PiggyPanel::apply_change(self, change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) if has_save => {
                format!("卖掉「{emoji} {label}」：+{price}🪙（已保存）")
            }
            Ok(_) => format!("卖掉「{emoji} {label}」：+{price}🪙（未找到可写入的存档）"),
            Err(error) => format!("出售保存失败，可点重试：{error}"),
        });
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn render_travel(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.recall_confirm = false;
            this.route = Route::Home;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });
        let colors = [
            TileColor::Green,
            TileColor::Pink,
            TileColor::Orange,
            TileColor::Lime,
            TileColor::Blue,
            TileColor::Teal,
            TileColor::Brown,
            TileColor::Red,
            TileColor::Yellow,
        ];
        let astronaut_unlocked = self.dex_acquired(DexSection::Skins, "astronaut").is_some();
        let mut list = div().flex().flex_col();
        for (index, trip) in TRIPS.iter().enumerate() {
            let trip: &'static piggy_core::travel::Trip = trip;
            let color = colors[index % colors.len()];
            let rarity = match best_rarity(trip) {
                "legend" => "🟡传说",
                "rare" => "🔵稀有",
                _ => "⚪普通",
            };
            let right_note = if trip.requires.is_empty() {
                format!("纪念品 {} · 最高 {}", trip.souvenirs.len(), rarity)
            } else {
                format!("需 {}", trip.requires)
            };
            let control = if let Some(reason) = travel_block_reason(
                trip,
                self.view.coins,
                self.view.satiety,
                self.view.health,
                astronaut_unlocked,
                self.view.activity.is_some(),
            ) {
                div()
                    .flex_none()
                    .max_w(px(76.))
                    .truncate()
                    .px(px(6.))
                    .py(px(3.))
                    .rounded(px(50.))
                    .bg(rgb(theme::BG_DISABLED))
                    .text_size(px(9.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT_DISABLED))
                    .child(reason)
                    .into_any_element()
            } else {
                mini_button(
                    gpui::SharedString::from(format!("travel-{}", trip.key)),
                    "出发",
                    true,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_travel(trip, window, cx);
                }))
                .into_any_element()
            };
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .py(px(5.))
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
                            .bg(rgb(color.hex()))
                            .shadow(vec![theme::tile_shadow(2.)])
                            .child(div().text_size(px(18.)).child(trip.emoji)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(trip.label),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(format!(
                                        "{} 分钟 · {}🪙 · 心情+{}",
                                        trip.minutes, trip.cost, trip.happiness
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .flex_col()
                            .items_end()
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(format!("🍚{}", trip.satiety)),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(right_note),
                            ),
                    )
                    .child(control),
            );
        }

        let active_banner: AnyElement = if let Some(activity) = self.view.activity.clone() {
            let left = activity.seconds_left(now_ms());
            let refund = activity.recall_refund(now_ms());
            let mut card = div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .mb(px(6.))
                .px(px(9.))
                .py(px(6.))
                .rounded(px(12.))
                .border_2()
                .border_color(rgb(theme::PRIMARY))
                .bg(rgb(theme::PRIMARY_SOFT))
                .text_size(px(10.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT));
            let title = if self.recall_confirm {
                format!("召回「{}」？", activity.label)
            } else {
                let status = if left == 0 {
                    "已到时间".to_string()
                } else {
                    format!("{} 后回来", format_clock(left))
                };
                format!(
                    "{} 旅途中 · {} · {}",
                    activity.emoji, activity.label, status
                )
            };
            let mut top = div().flex().items_center().justify_between().child(title);
            if self.recall_confirm {
                top =
                    top.child(
                        div()
                            .flex()
                            .gap(px(4.))
                            .child(mini_button("recall-cancel", "取消", false).on_click(
                                cx.listener(|this, _, window, cx| {
                                    this.recall_confirm = false;
                                    window.resize(size(
                                        px(this.panel_width()),
                                        px(this.height_for()),
                                    ));
                                    cx.notify();
                                }),
                            ))
                            .child(mini_button("recall-confirm", "确认召回", true).on_click(
                                cx.listener(|this, _, window, cx| this.recall_travel(window, cx)),
                            )),
                    );
            } else {
                let mut actions = div().flex().gap(px(4.)).child(
                    mini_button("recall-travel", "召回", false).on_click(cx.listener(
                        |this, _, window, cx| {
                            this.recall_confirm = true;
                            window.resize(size(px(this.panel_width()), px(this.height_for())));
                            cx.notify();
                        },
                    )),
                );
                if left == 0 {
                    actions = actions.child(
                        mini_button("settle-travel", "结算", true)
                            .on_click(cx.listener(|this, _, _, cx| this.settle_travel(cx))),
                    );
                }
                top = top.child(actions);
            }
            card = card.child(top);
            if self.recall_confirm {
                card = card.child(
                    div()
                        .text_size(px(9.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_2))
                        .child(format!(
                            "按剩余时间退：+{}🪙 · -{}💗 · +{}🍚",
                            refund.coins, refund.happiness, refund.satiety
                        )),
                );
            }
            card.into_any_element()
        } else {
            div().into_any_element()
        };
        let owned = self
            .view
            .souvenir_list
            .as_array()
            .cloned()
            .unwrap_or_default();
        let souvenirs = owned.len();
        let mut souvenir_rows = div().flex().flex_col();
        if owned.is_empty() {
            souvenir_rows = souvenir_rows.child(
                div()
                    .py(px(3.))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child("还没有纪念品，先去旅行。"),
            );
        } else {
            for (index, entry) in owned.iter().enumerate() {
                let key = entry
                    .as_str()
                    .or_else(|| entry.get("key").and_then(Value::as_str))
                    .unwrap_or_default();
                let catalog = souvenir_by_key(key);
                let emoji = catalog
                    .map(|(_, souvenir)| souvenir.emoji)
                    .or_else(|| entry.get("emoji").and_then(Value::as_str))
                    .unwrap_or("🧳")
                    .to_string();
                let label = catalog
                    .map(|(_, souvenir)| souvenir.label)
                    .or_else(|| entry.get("label").and_then(Value::as_str))
                    .unwrap_or(key)
                    .to_string();
                let rarity = catalog
                    .map(|(_, souvenir)| souvenir.rarity)
                    .or_else(|| entry.get("rarity").and_then(Value::as_str))
                    .unwrap_or("common");
                let price = catalog.map(|(_, souvenir)| souvenir.price).unwrap_or(0);
                souvenir_rows = souvenir_rows.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .py(px(3.))
                        .border_b(px(1.))
                        .border_color(rgb(theme::BORDER_LIGHT))
                        .border_dashed()
                        .child(
                            div()
                                .flex_none()
                                .text_size(px(14.))
                                .child(gpui::SharedString::from(emoji)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_1()
                                .min_w_0()
                                .flex_col()
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(10.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(theme::TEXT))
                                        .child(gpui::SharedString::from(label)),
                                )
                                .child(
                                    div()
                                        .text_size(px(9.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(theme::TEXT_2))
                                        .child(rarity_label(rarity)),
                                ),
                        )
                        .child(
                            mini_button(
                                gpui::SharedString::from(format!("sell-souvenir-{index}")),
                                format!("卖掉 +{price}🪙"),
                                true,
                            )
                            .on_click(cx.listener(
                                move |this, _, window, cx| {
                                    this.sell_souvenir(index, window, cx);
                                },
                            )),
                        ),
                );
            }
        }
        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
            .child(app_header(
                "🧳",
                "旅行",
                Some(format!("{} 地点", TRIPS.len()).into()),
                on_back,
            ))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .mb(px(6.))
                    .px(px(9.))
                    .py(px(7.))
                    .rounded(px(12.))
                    .border_2()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .bg(rgb(theme::BG_CONTENT))
                    .text_size(px(10.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT))
                    .child(format!("🪙 {}", self.view.coins))
                    .child(format!("💗 {}", self.view.happiness))
                    .child(format!("🍚 {}", self.view.satiety))
                    .child(format!("🧳 {souvenirs}")),
            )
            .child(active_banner)
            .child(
                div()
                    .mb(px(4.))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child("出发会写回金币 / 心情 / 饱食 / 纪念品；纪念品可卖掉换金币。"),
            )
            .child(section_title("纪念品", None))
            .child(souvenir_rows)
            .child(div().mt(px(6.)).child(section_title("目的地", None)))
            .child(list)
    }

    fn render_pomodoro(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        self.refresh_pomodoro_day();
        if !self.pomodoro.active && self.pomodoro.break_ends_at.is_some() {
            self.start_pomodoro_rest_ticker(cx);
        }
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.route = Route::Home;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });
        let active = self.pomodoro.active;
        let on_break = !active && self.pomodoro.break_ends_at.is_some();
        let seconds_left = self
            .pomodoro
            .ends_at
            .map(|end| {
                let millis = end.saturating_duration_since(Instant::now()).as_millis();
                millis.div_ceil(1000) as u64
            })
            .unwrap_or(0);
        let break_left = self
            .pomodoro
            .break_ends_at
            .map(|end| {
                let millis = end.saturating_duration_since(Instant::now()).as_millis();
                millis.div_ceil(1000) as u64
            })
            .unwrap_or(0);

        let mut hero = div().flex().flex_col().items_center().gap(px(6.));
        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }

        let mut options = div().grid().grid_cols(2).gap(px(8.)).w_full().mt(px(8.));
        for minutes in [15u32, 25, 45, 60] {
            options = options.child(
                pomodoro_option(minutes, minutes == 25)
                    .id(gpui::SharedString::from(format!("pomo-{minutes}")))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.start_pomodoro(minutes, cx);
                    })),
            );
        }

        if active {
            hero = hero
                .child(div().text_size(px(44.)).line_height(px(48.)).child("🍅"))
                .child(
                    div()
                        .text_size(px(34.))
                        .line_height(px(38.))
                        .font_weight(FontWeight(800.))
                        .text_color(rgb(theme::TEXT))
                        .child(clock_text(seconds_left)),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_2))
                        .child(format!("{} 分钟 · 到点提醒", self.pomodoro.minutes)),
                )
                .child(
                    button("pomodoro-cancel", "⏹", "放弃这一个")
                        .on_click(cx.listener(|this, _, _, cx| this.cancel_pomodoro(cx))),
                );
            content = content.child(app_header("🍅", "番茄钟", Some("专注中".into()), on_back));
        } else if on_break {
            hero = hero
                .child(div().text_size(px(38.)).line_height(px(42.)).child("☕"))
                .child(
                    div()
                        .text_size(px(34.))
                        .line_height(px(38.))
                        .font_weight(FontWeight(800.))
                        .text_color(rgb(theme::TEXT))
                        .child(clock_text(break_left)),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_2))
                        .child(format!(
                            "休息 {} 分钟 · 也可以直接开下一个",
                            POMODORO_BREAK_MINUTES
                        )),
                )
                .child(options);
            content = content.child(app_header("🍅", "番茄钟", Some("休息中".into()), on_back));
        } else {
            hero = hero
                .child(div().text_size(px(38.)).line_height(px(42.)).child("🍅"))
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight(800.))
                        .text_color(rgb(theme::TEXT))
                        .child("专注多久？"),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_2))
                        .child("挑个时长，我陪你"),
                )
                .child(options);
            content = content.child(app_header("🍅", "番茄钟", None, on_back));
        }

        content
            .child(hero)
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .mt(px(10.))
                    .px(px(10.))
                    .py(px(8.))
                    .rounded(px(12.))
                    .border_2()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .bg(rgb(theme::BG_CONTENT))
                    .child(
                        div()
                            .text_size(px(10.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme::TEXT_2))
                            .child(format!("今天完成 {} 个", self.pomodoro.done_today)),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::TEXT))
                            .child("+8 🪙 · +6 💗"),
                    ),
            )
            .child(
                div()
                    .mt(px(8.))
                    .text_center()
                    .text_size(px(9.5))
                    .line_height(px(14.))
                    .text_color(rgb(theme::TEXT_2))
                    .child("到点会结算金币/心情；休息 5 分钟，可直接开下一个。"),
            )
    }

    fn apply_work_job(&mut self, job: &'static Job, window: &mut Window, cx: &mut Context<Self>) {
        if self.view.activity.is_some()
            || self.view.study_activity.is_some()
            || self.view.work_activity.is_some()
            || self.view.interest_activity.is_some()
        {
            self.notice = Some("活动中，先结束当前活动。".to_string());
            cx.notify();
            return;
        }
        let level = piggy_core::growth::level_for(self.view.xp);
        if let Some(reason) = work_block_reason(
            job,
            level,
            &self.view.lessons,
            &self.view.interests,
            self.view.satiety,
            self.view.health,
        ) {
            self.notice = Some(reason);
            cx.notify();
            return;
        }
        let now = now_ms();
        let activity = WorkActivity::start(job, now, activity_duration_seconds(job.minutes));
        let activity_value = activity.to_value();
        let change = PendingChange::WorkStart {
            activity: activity_value.clone(),
        };
        let mut candidate = self.save.clone();
        if let Some(pig) = candidate.as_mut().and_then(|save| save.pig.as_object_mut()) {
            pig.insert("activity".to_string(), activity_value);
        }
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        let succeeded = result.is_ok();
        let left = format_clock(activity.seconds_left(now));
        self.notice = Some(match result {
            Ok(_) if has_save => format!(
                "开始{}：{} 后收工 · 预计 +{}🪙 · 饱食{} · 清洁{}（已保存）",
                job.label, left, job.coins, job.satiety, job.cleanliness
            ),
            Ok(_) => format!(
                "开始{}：{} 后收工 · 预计 +{}🪙 · 饱食{} · 清洁{}（未找到可写入的存档）",
                job.label, left, job.coins, job.satiety, job.cleanliness
            ),
            Err(error) => format!("上工保存失败，可点重试：{error}"),
        });
        if succeeded {
            self.start_work_timer(cx);
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn start_work_timer(&mut self, cx: &mut Context<Self>) {
        if self.view.work_activity.is_none() || self.retry_save.is_some() {
            return;
        }
        self.work_generation = self.work_generation.wrapping_add(1);
        let generation = self.work_generation;
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_secs(1)).await;
                let keep_going = this
                    .update(cx, |state, cx| {
                        if state.work_generation != generation {
                            return false;
                        }
                        let Some(activity) = state.view.work_activity.clone() else {
                            return false;
                        };
                        if activity.is_due(now_ms()) {
                            state.settle_work_now(cx);
                            cx.notify();
                            false
                        } else {
                            cx.notify();
                            true
                        }
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    fn ensure_work_timer(&mut self, cx: &mut Context<Self>) {
        if self.view.work_activity.is_some()
            && self.work_generation == 0
            && self.retry_save.is_none()
        {
            self.start_work_timer(cx);
        }
    }

    fn settle_work_now(&mut self, cx: &mut Context<Self>) {
        self.work_generation = self.work_generation.wrapping_add(1);
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let report = settle_due_activity(&mut candidate, now_ms());
        let Some(work) = report.work.clone() else {
            self.notice = Some("没有到期的班次。".to_string());
            cx.notify();
            return;
        };
        let change = self.offline_change_from_candidate(&candidate);
        let message = format!(
            "{}收工：+{}🪙 · 饱食{} · 清洁{}",
            work.job_label, work.coins, work.satiety, work.cleanliness
        );
        self.notice = Some(match self.save_change(candidate, change) {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("收工结算保存失败，可点重试：{error}"),
        });
        cx.notify();
    }

    fn render_work(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.route = Route::Home;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });
        let filter = self.work_trait;
        let filtered: Vec<_> = JOBS
            .iter()
            .filter(|job| {
                filter
                    .map(|trait_key| job.trait_key == trait_key)
                    .unwrap_or(true)
            })
            .collect();

        let mut chips = div().flex().gap(px(4.)).mb(px(6.));
        let filters: [(Option<&'static str>, &'static str, &'static str); 4] = [
            (None, "💼", "全部"),
            (Some("strong"), "💪", "武力"),
            (Some("charm"), "✨", "魅力"),
            (Some("intel"), "🧠", "智力"),
        ];
        for (trait_key, emoji, label) in filters {
            let selected = filter == trait_key;
            chips = chips.child(
                filter_chip(
                    gpui::SharedString::from(format!("work-filter-{label}")),
                    emoji,
                    label,
                    None,
                    selected,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.work_trait = trait_key;
                    cx.notify();
                })),
            );
        }

        let mut list = div().flex().flex_col();
        let level = piggy_core::growth::level_for(self.view.xp);
        for job in filtered.iter() {
            let job = *job;
            let color = match job.trait_key {
                "intel" => TileColor::Blue,
                "charm" => TileColor::Pink,
                _ => TileColor::Orange,
            };
            let blocked = if self.view.work_activity.is_some() {
                Some("打工中".to_string())
            } else if self.view.study_activity.is_some()
                || self.view.activity.is_some()
                || self.view.interest_activity.is_some()
            {
                Some("活动中".to_string())
            } else {
                work_block_reason(
                    job,
                    level,
                    &self.view.lessons,
                    &self.view.interests,
                    self.view.satiety,
                    self.view.health,
                )
            };
            let control = if let Some(reason) = blocked {
                div()
                    .flex_none()
                    .max_w(px(76.))
                    .truncate()
                    .px(px(6.))
                    .py(px(3.))
                    .rounded(px(50.))
                    .bg(rgb(theme::BG_DISABLED))
                    .text_size(px(9.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT_DISABLED))
                    .child(reason)
                    .into_any_element()
            } else {
                mini_button(
                    gpui::SharedString::from(format!("work-{}", job.key)),
                    "上工",
                    true,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_work_job(job, window, cx);
                }))
                .into_any_element()
            };
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .py(px(5.))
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
                            .bg(rgb(color.hex()))
                            .shadow(vec![theme::tile_shadow(2.)])
                            .child(div().text_size(px(18.)).child(job.emoji)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(job.label),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(job.requirements),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .flex_col()
                            .items_end()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(format!("+{} 🪙", job.coins)),
                            )
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(format!(
                                        "{} 分钟 · {}",
                                        job.minutes,
                                        job_trait_label(job.trait_key)
                                    )),
                            )
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(format!("🍚{} · 🫧{}", job.satiety, job.cleanliness)),
                            ),
                    )
                    .child(control),
            );
        }

        let active_banner: AnyElement = if let Some(activity) = self.view.work_activity.clone() {
            let job = JOBS.iter().find(|job| job.key == activity.job_key);
            let label = job.map(|job| job.label).unwrap_or("班次");
            let left = activity.seconds_left(now_ms());
            let status = if left == 0 {
                "结算中…".to_string()
            } else {
                format!("{} 后收工", format_clock(left))
            };
            div()
                .mb(px(6.))
                .px(px(9.))
                .py(px(7.))
                .rounded(px(12.))
                .border_2()
                .border_color(rgb(theme::PRIMARY))
                .bg(rgb(theme::PRIMARY_SOFT))
                .text_size(px(10.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(format!("💼 打工中 · {label} · {status}"))
                .into_any_element()
        } else {
            div().into_any_element()
        };
        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
            .child(app_header(
                "💼",
                "打工",
                Some(format!("{} 职业 · {}🪙", JOBS.len(), self.view.coins).into()),
                on_back,
            ))
            .child(active_banner)
            .child(chips)
            .child(
                div()
                    .mb(px(4.))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child("上工计时收工后写回金币 / 饱食 / 清洁。"),
            )
            .child(list)
    }

    fn apply_interest_course(
        &mut self,
        interest: &'static Interest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.view.activity.is_some()
            || self.view.study_activity.is_some()
            || self.view.work_activity.is_some()
            || self.view.interest_activity.is_some()
        {
            self.notice = Some("活动中，先结束当前活动。".to_string());
            cx.notify();
            return;
        }
        if let Some(reason) = interest_block_reason(
            self.view.coins,
            interest.cost,
            self.view.satiety,
            self.view.health,
            false,
        ) {
            self.notice = Some(if reason == "金币不足" {
                format!("{}：{} 需要 {}🪙", reason, interest.label, interest.cost)
            } else {
                reason.to_string()
            });
            cx.notify();
            return;
        }
        let now = now_ms();
        let activity =
            InterestActivity::start(interest, now, activity_duration_seconds(interest.minutes));
        let activity_value = activity.to_value();
        let coins = self.view.coins - interest.cost;
        let change = PendingChange::InterestStart {
            coins,
            activity: activity_value.clone(),
        };
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            if let Some(owner) = save.owner.as_object_mut() {
                owner.insert("coins".to_string(), Value::from(coins));
            }
            if let Some(pig) = save.pig.as_object_mut() {
                pig.insert("activity".to_string(), activity_value);
            }
        }
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        let succeeded = result.is_ok();
        let left = format_clock(activity.seconds_left(now));
        self.notice = Some(match result {
            Ok(_) if has_save => format!(
                "开始学{}：-{}🪙 · {} 后下课（已保存）",
                interest.label, interest.cost, left
            ),
            Ok(_) => format!(
                "开始学{}：-{}🪙 · {} 后下课（未找到可写入的存档）",
                interest.label, interest.cost, left
            ),
            Err(error) => format!("开班保存失败，可点重试：{error}"),
        });
        if succeeded {
            self.start_interest_timer(cx);
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn start_interest_timer(&mut self, cx: &mut Context<Self>) {
        if self.view.interest_activity.is_none() || self.retry_save.is_some() {
            return;
        }
        self.interest_generation = self.interest_generation.wrapping_add(1);
        let generation = self.interest_generation;
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_secs(1)).await;
                let keep_going = this
                    .update(cx, |state, cx| {
                        if state.interest_generation != generation {
                            return false;
                        }
                        let Some(activity) = state.view.interest_activity.clone() else {
                            return false;
                        };
                        if activity.is_due(now_ms()) {
                            state.settle_interest_now(cx);
                            cx.notify();
                            false
                        } else {
                            cx.notify();
                            true
                        }
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    fn ensure_interest_timer(&mut self, cx: &mut Context<Self>) {
        if self.view.interest_activity.is_some()
            && self.interest_generation == 0
            && self.retry_save.is_none()
        {
            self.start_interest_timer(cx);
        }
    }

    fn settle_interest_now(&mut self, cx: &mut Context<Self>) {
        self.interest_generation = self.interest_generation.wrapping_add(1);
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let report = settle_due_activity(&mut candidate, now_ms());
        let Some(interest) = report.interest.clone() else {
            self.notice = Some("没有到期的兴趣课。".to_string());
            cx.notify();
            return;
        };
        let change = self.offline_change_from_candidate(&candidate);
        let mut message = format!(
            "{}下课：{} +{}",
            interest.label, interest.trait_label, interest.gain
        );
        if interest.certified {
            message.push_str(&format!("，拿到{}", interest.certificate));
        }
        self.notice = Some(match self.save_change(candidate, change) {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("下课结算保存失败，可点重试：{error}"),
        });
        cx.notify();
    }

    fn apply_study_lesson(
        &mut self,
        subject: &'static Subject,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.view.activity.is_some() {
            self.notice = Some("旅途中，先回来再上课。".to_string());
            cx.notify();
            return;
        }
        if self.view.work_activity.is_some() {
            self.notice = Some("打工中，先收工再上课。".to_string());
            cx.notify();
            return;
        }
        if self.view.interest_activity.is_some() {
            self.notice = Some("兴趣课中，先下课再上课。".to_string());
            cx.notify();
            return;
        }
        let count = self
            .view
            .lessons
            .get(subject.key)
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let stage = stage_for_next_lesson(count.min(u64::from(u32::MAX)) as u32);
        if let Some(reason) = study_block_reason(
            self.view.coins,
            stage.tuition,
            self.view.satiety,
            self.view.health,
            false,
            self.view.study_activity.is_some(),
        ) {
            self.notice = Some(if reason == "金币不足" {
                format!("{reason}：{} 需要 {}🪙", subject.label, stage.tuition)
            } else {
                reason.to_string()
            });
            cx.notify();
            return;
        }

        let now = now_ms();
        let activity = StudyActivity::start(
            subject,
            stage,
            now,
            activity_duration_seconds(stage.minutes),
        );
        let activity_value = activity.to_value();
        let coins = self.view.coins - stage.tuition;
        let change = PendingChange::StudyStart {
            coins,
            activity: activity_value.clone(),
        };
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            if let Some(owner) = save.owner.as_object_mut() {
                owner.insert("coins".to_string(), Value::from(coins));
            }
            if let Some(pig) = save.pig.as_object_mut() {
                pig.insert("activity".to_string(), activity_value);
            }
        }
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        let succeeded = result.is_ok();
        let left = format_clock(activity.seconds_left(now));
        self.notice = Some(match result {
            Ok(_) if has_save => format!(
                "开始上{}第{}节：-{}🪙 · {} 后完成（已保存）",
                subject.label,
                count + 1,
                stage.tuition,
                left
            ),
            Ok(_) => format!(
                "开始上{}第{}节：-{}🪙 · {} 后完成（未找到可写入的存档）",
                subject.label,
                count + 1,
                stage.tuition,
                left
            ),
            Err(error) => format!("上课保存失败，可点重试：{error}"),
        });
        if succeeded {
            self.start_study_timer(cx);
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    fn start_study_timer(&mut self, cx: &mut Context<Self>) {
        if self.view.study_activity.is_none() || self.retry_save.is_some() {
            return;
        }
        self.study_generation = self.study_generation.wrapping_add(1);
        let generation = self.study_generation;
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_secs(1)).await;
                let keep_going = this
                    .update(cx, |state, cx| {
                        if state.study_generation != generation {
                            return false;
                        }
                        let Some(activity) = state.view.study_activity.clone() else {
                            return false;
                        };
                        if activity.is_due(now_ms()) {
                            state.settle_study_now(cx);
                            cx.notify();
                            false
                        } else {
                            cx.notify();
                            true
                        }
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    fn ensure_study_timer(&mut self, cx: &mut Context<Self>) {
        if self.view.study_activity.is_some()
            && self.study_generation == 0
            && self.retry_save.is_none()
        {
            self.start_study_timer(cx);
        }
    }

    fn settle_study_now(&mut self, cx: &mut Context<Self>) {
        self.study_generation = self.study_generation.wrapping_add(1);
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let report = settle_due_activity(&mut candidate, now_ms());
        let Some(study) = report.study.clone() else {
            self.notice = Some("没有到期的课程。".to_string());
            cx.notify();
            return;
        };
        let change = self.offline_change_from_candidate(&candidate);
        let message = format!(
            "{}第{}节上完：{}",
            study.subject_label, study.lesson, study.gains
        );
        self.notice = Some(match self.save_change(candidate, change) {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("课程结算保存失败，可点重试：{error}"),
        });
        cx.notify();
    }

    fn render_interests(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.route = Route::App(AppKey::Study);
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });
        let counts = self.view.pig_interests.as_object();
        let total: u64 = INTERESTS
            .iter()
            .map(|interest| {
                counts
                    .and_then(|map| map.get(interest.key))
                    .and_then(Value::as_u64)
                    .unwrap_or(0)
            })
            .sum();
        let active_banner: AnyElement = if let Some(activity) = self.view.interest_activity.clone()
        {
            let interest = INTERESTS
                .iter()
                .find(|interest| interest.key == activity.interest_key);
            let label = interest.map(|interest| interest.label).unwrap_or("兴趣课");
            let left = activity.seconds_left(now_ms());
            let status = if left == 0 {
                "结算中…".to_string()
            } else {
                format!("{} 后下课", format_clock(left))
            };
            div()
                .mb(px(6.))
                .px(px(9.))
                .py(px(7.))
                .rounded(px(12.))
                .border_2()
                .border_color(rgb(theme::PRIMARY))
                .bg(rgb(theme::PRIMARY_SOFT))
                .text_size(px(10.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(format!("🎨 兴趣课中 · {label} · {status}"))
                .into_any_element()
        } else {
            div().into_any_element()
        };

        let mut list = div().flex().flex_col();
        for interest in INTERESTS {
            let times = counts
                .and_then(|map| map.get(interest.key))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            let color = match interest.trait_key {
                "intel" => TileColor::Blue,
                "charm" => TileColor::Pink,
                _ => TileColor::Orange,
            };
            let blocked = if self.view.interest_activity.is_some() {
                Some("学习中".to_string())
            } else if self.view.activity.is_some()
                || self.view.study_activity.is_some()
                || self.view.work_activity.is_some()
            {
                Some("活动中".to_string())
            } else {
                interest_block_reason(
                    self.view.coins,
                    interest.cost,
                    self.view.satiety,
                    self.view.health,
                    false,
                )
                .map(|reason| {
                    if reason == "金币不足" {
                        format!("差{}🪙", (interest.cost - self.view.coins).max(0))
                    } else {
                        reason.to_string()
                    }
                })
            };
            let control = if let Some(reason) = blocked {
                div()
                    .flex_none()
                    .max_w(px(76.))
                    .truncate()
                    .px(px(6.))
                    .py(px(3.))
                    .rounded(px(50.))
                    .bg(rgb(theme::BG_DISABLED))
                    .text_size(px(9.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT_DISABLED))
                    .child(reason)
                    .into_any_element()
            } else {
                mini_button(
                    gpui::SharedString::from(format!("interest-{}", interest.key)),
                    "开班",
                    true,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_interest_course(interest, window, cx);
                }))
                .into_any_element()
            };
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .py(px(4.))
                    .border_b(px(1.5))
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .border_dashed()
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(32.))
                            .rounded(px(10.))
                            .bg(rgb(color.hex()))
                            .shadow(vec![theme::tile_shadow(2.)])
                            .child(div().text_size(px(17.)).child(interest.emoji)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(interest.label),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(format!(
                                        "{} +{} · {} 分钟 · {}🪙",
                                        piggy_core::school::trait_label(interest.trait_key),
                                        interest.gain,
                                        interest.minutes,
                                        interest.cost
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .flex_col()
                            .items_end()
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(format!("{times}/{CERTIFICATE_AFTER}")),
                            )
                            .child(
                                div()
                                    .text_size(px(9.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(if times >= u64::from(CERTIFICATE_AFTER) {
                                        "📜 已拿证"
                                    } else {
                                        "未拿证"
                                    }),
                            ),
                    )
                    .child(control),
            );
        }

        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
            .child(app_header(
                "🎯",
                "兴趣课",
                Some(format!("{} 门 · 已学 {total} 次", INTERESTS.len()).into()),
                on_back,
            ))
            .child(active_banner)
            .child(
                div()
                    .mb(px(4.))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child("开班扣学费，下课后加属性；满 5 次拿证。"),
            )
            .child(list)
    }

    fn render_study(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.route = Route::Home;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });
        let lessons = self.view.lessons.as_object();
        let total: u64 = SUBJECTS
            .iter()
            .map(|subject| {
                lessons
                    .and_then(|map| map.get(subject.key))
                    .and_then(Value::as_u64)
                    .unwrap_or(0)
            })
            .sum();

        let active_banner: AnyElement = if let Some(activity) = self.view.study_activity.clone() {
            let subject = SUBJECTS
                .iter()
                .find(|subject| subject.key == activity.subject_key);
            let label = subject.map(|subject| subject.label).unwrap_or("课程");
            let left = activity.seconds_left(now_ms());
            let status = if left == 0 {
                "结算中…".to_string()
            } else {
                format!("{} 后下课", format_clock(left))
            };
            div()
                .mb(px(6.))
                .px(px(9.))
                .py(px(7.))
                .rounded(px(12.))
                .border_2()
                .border_color(rgb(theme::PRIMARY))
                .bg(rgb(theme::PRIMARY_SOFT))
                .text_size(px(10.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(format!("📚 上课中 · {label} · {status}"))
                .into_any_element()
        } else {
            div().into_any_element()
        };
        let mut list = div().flex().flex_col();
        for subject in SUBJECTS {
            let count = lessons
                .and_then(|map| map.get(subject.key))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            let stage = stage_for_next_lesson(count.min(u64::from(u32::MAX)) as u32);
            let color = match subject.primary_trait {
                "intel" => TileColor::Blue,
                "charm" => TileColor::Pink,
                _ => TileColor::Orange,
            };
            let gain = format!("+{} {}", stage.gain, trait_label(subject.primary_trait));
            let secondary = subject
                .secondary_trait
                .filter(|_| stage.secondary_gain > 0)
                .map(|trait_key| format!(" / +{} {}", stage.secondary_gain, trait_label(trait_key)))
                .unwrap_or_default();
            let control = if let Some(reason) = study_block_reason(
                self.view.coins,
                stage.tuition,
                self.view.satiety,
                self.view.health,
                false,
                self.view.study_activity.is_some(),
            ) {
                div()
                    .flex_none()
                    .px(px(6.))
                    .py(px(3.))
                    .rounded(px(50.))
                    .bg(rgb(theme::BG_DISABLED))
                    .text_size(px(9.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT_DISABLED))
                    .child(if reason == "金币不足" {
                        format!("差{}🪙", (stage.tuition - self.view.coins).max(0))
                    } else {
                        reason.to_string()
                    })
                    .into_any_element()
            } else {
                mini_button(
                    gpui::SharedString::from(format!("study-{}", subject.key)),
                    "上课",
                    true,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_study_lesson(subject, window, cx);
                }))
                .into_any_element()
            };

            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .py(px(5.))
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
                            .bg(rgb(color.hex()))
                            .shadow(vec![theme::tile_shadow(2.)])
                            .child(div().text_size(px(18.)).child(subject.emoji)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(subject.label),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(format!(
                                        "{}{} · {} 分钟 · {}🪙",
                                        stage.emoji, stage.label, stage.minutes, stage.tuition
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .flex_col()
                            .items_end()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(format!("{count} 节")),
                            )
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(format!("{gain}{secondary}")),
                            ),
                    )
                    .child(control),
            );
        }

        let interests_row = div()
            .flex()
            .justify_between()
            .items_center()
            .mb(px(4.))
            .child(
                div()
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child(format!("🎯 {} 门兴趣课", INTERESTS.len())),
            )
            .child(
                mini_button("study-interests", "兴趣课", false).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.notice = None;
                        this.route = Route::Interests;
                        window.resize(size(px(this.panel_width()), px(this.height_for())));
                        cx.notify();
                    },
                )),
            );
        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
            .child(app_header(
                "📚",
                "学习",
                Some(format!("{total} 节 · {}🪙", self.view.coins).into()),
                on_back,
            ))
            .child(active_banner)
            .child(interests_row)
            .child(list)
    }

    fn render_dex(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let section = self.dex_section;
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            if this.dex_detail.is_some() {
                this.dex_detail = None;
            } else if this.dex_section.is_some() {
                this.dex_section = None;
            } else {
                this.route = Route::Home;
            }
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });

        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }

        if let Some(detail) = self.dex_detail.clone() {
            let section = detail.section;
            let acquired = self.dex_acquired(section, &detail.key);
            let (label, emoji, description, source, rarity) = match section {
                DexSection::Forms | DexSection::Skins | DexSection::Fish => {
                    let entry = match section {
                        DexSection::Forms => FORMS.iter().find(|entry| entry.key == detail.key),
                        DexSection::Skins => SKINS.iter().find(|entry| entry.key == detail.key),
                        _ => FISH.iter().find(|entry| entry.key == detail.key),
                    };
                    entry
                        .map(|entry| {
                            (
                                entry.label.to_string(),
                                entry.emoji.to_string(),
                                entry.description.to_string(),
                                entry.source.to_string(),
                                entry.rarity.to_string(),
                            )
                        })
                        .unwrap_or_else(|| {
                            (
                                detail.key.clone(),
                                section.emoji().to_string(),
                                String::new(),
                                section.label().to_string(),
                                String::new(),
                            )
                        })
                }
                DexSection::Items => match item_by_key(&detail.key) {
                    Some(item) => {
                        let kind = match item.kind {
                            ItemKind::Food => "食物",
                            ItemKind::Bath => "洗浴",
                            ItemKind::Toy => "玩具",
                            ItemKind::Bait => "鱼饵",
                            ItemKind::Medicine => "药品",
                            ItemKind::Promotion => "晋升",
                        };
                        (
                            item.label.to_string(),
                            item.emoji.to_string(),
                            format!("{kind}类道具，售价 {} 金币。", item.price),
                            kind.to_string(),
                            String::new(),
                        )
                    }
                    None => (
                        detail.key.clone(),
                        "🎒".to_string(),
                        String::new(),
                        "道具".to_string(),
                        String::new(),
                    ),
                },
                DexSection::Souvenirs => {
                    let record = self
                        .view
                        .dex
                        .get("souvenirs")
                        .and_then(|dex| dex.get(&detail.key))
                        .cloned()
                        .unwrap_or(Value::Null);
                    (
                        record
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or(&detail.key)
                            .to_string(),
                        record
                            .get("emoji")
                            .and_then(Value::as_str)
                            .unwrap_or("🧳")
                            .to_string(),
                        record
                            .get("description")
                            .and_then(Value::as_str)
                            .unwrap_or("旅行带回来的纪念品。")
                            .to_string(),
                        "纪念品".to_string(),
                        String::new(),
                    )
                }
            };
            let unlocked = acquired.is_some();
            let count = acquired.unwrap_or(0);
            let title = if unlocked {
                format!("{emoji} {label}")
            } else {
                format!("🔒 未知{}", section.label())
            };
            let description_text = if unlocked {
                if description.is_empty() {
                    "还没有写下这段说明。".to_string()
                } else {
                    description
                }
            } else {
                "尚未解锁，继续玩就能收录。".to_string()
            };

            let info =
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(7.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(96.))
                            .rounded(px(22.))
                            .bg(rgb(section.color().hex()))
                            .shadow(vec![theme::tile_shadow(4.)])
                            .opacity(if unlocked { 1. } else { 0.35 })
                            .child(div().text_size(px(48.)).line_height(px(52.)).child(
                                if unlocked {
                                    emoji.clone()
                                } else {
                                    "❔".to_string()
                                },
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight(800.))
                            .text_color(rgb(theme::TEXT))
                            .child(title),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(6.))
                            .text_size(px(10.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::TEXT_2))
                            .child(if unlocked { "已收录" } else { "未解锁" })
                            .child(format!("· {source}"))
                            .child(if rarity.is_empty() {
                                "".to_string()
                            } else {
                                format!("· {}", rarity_label(&rarity))
                            }),
                    )
                    .child(
                        div()
                            .mt(px(2.))
                            .text_center()
                            .text_size(px(10.5))
                            .line_height(px(17.))
                            .text_color(rgb(theme::TEXT_BODY))
                            .child(description_text),
                    )
                    .child({
                        let mut facts = div()
                            .w_full()
                            .mt(px(6.))
                            .pt(px(8.))
                            .border_t(px(1.5))
                            .border_color(rgb(0xd4c4a8))
                            .border_dashed()
                            .child(key_value_row("分类", section.label()))
                            .child(key_value_row("获得次数", format!("{count} 次")))
                            .child(key_value_row("来源", source));
                        if !rarity.is_empty() {
                            facts = facts.child(key_value_row("稀有度", rarity_label(&rarity)));
                        }
                        facts
                    });

            let card = div()
                .relative()
                .rounded(px(20.))
                .border(px(1.5))
                .border_color(rgb(0xd4c4a8))
                .bg(rgb(0xf7f3df))
                .overflow_hidden()
                .child(card_dots())
                .child(div().relative().flex().flex_col().p(px(14.)).child(info));

            return content
                .child(app_header(
                    section.emoji(),
                    section.label(),
                    Some(if unlocked { "已收录" } else { "未解锁" }.into()),
                    on_back,
                ))
                .child(card);
        }

        let Some(section) = section else {
            let mut grid = div()
                .grid()
                .grid_cols(3)
                .gap_x(px(8.))
                .gap_y(px(10.))
                .pt(px(4.));
            for candidate in DexSection::ALL {
                let got = self.dex_got(candidate);
                let total = candidate.total(&self.view.dex);
                grid = grid.child(
                    dex_section_tile(candidate, got, total)
                        .id(gpui::SharedString::from(format!(
                            "dex-section-{}",
                            candidate.key()
                        )))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.dex_section = Some(candidate);
                            this.dex_detail = None;
                            this.notice = None;
                            window.resize(size(px(this.panel_width()), px(this.height_for())));
                            cx.notify();
                        })),
                );
            }
            return content
                .child(app_header("📖", "图鉴", None, on_back))
                .child(grid);
        };

        let got = self.dex_got(section);
        let total = self.dex_entries_len(section);
        let mut grid = div().grid().grid_cols(3).gap(px(8.)).pt(px(4.));
        let mut empty = false;

        match section {
            DexSection::Forms => {
                for entry in FORMS {
                    let key = entry.key;
                    grid = grid.child(
                        dex_entry_tile(entry, self.dex_acquired(section, entry.key), section)
                            .id(gpui::SharedString::from(format!(
                                "dex-entry-{}-{key}",
                                section.key()
                            )))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.dex_detail = Some(DexDetail {
                                    section,
                                    key: key.to_string(),
                                });
                                window.resize(size(px(this.panel_width()), px(this.height_for())));
                                cx.notify();
                            })),
                    );
                }
            }
            DexSection::Skins => {
                for entry in SKINS {
                    let key = entry.key;
                    grid = grid.child(
                        dex_entry_tile(entry, self.dex_acquired(section, entry.key), section)
                            .id(gpui::SharedString::from(format!(
                                "dex-entry-{}-{key}",
                                section.key()
                            )))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.dex_detail = Some(DexDetail {
                                    section,
                                    key: key.to_string(),
                                });
                                window.resize(size(px(this.panel_width()), px(this.height_for())));
                                cx.notify();
                            })),
                    );
                }
            }
            DexSection::Fish => {
                for entry in FISH {
                    let key = entry.key;
                    grid = grid.child(
                        dex_entry_tile(entry, self.dex_acquired(section, entry.key), section)
                            .id(gpui::SharedString::from(format!(
                                "dex-entry-{}-{key}",
                                section.key()
                            )))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.dex_detail = Some(DexDetail {
                                    section,
                                    key: key.to_string(),
                                });
                                window.resize(size(px(this.panel_width()), px(this.height_for())));
                                cx.notify();
                            })),
                    );
                }
            }
            DexSection::Items => {
                for item in ITEMS {
                    let entry = DexEntry {
                        key: item.key,
                        label: item.label,
                        emoji: item.emoji,
                        rarity: "",
                        description: "",
                        source: "",
                    };
                    let key = item.key;
                    grid = grid.child(
                        dex_entry_tile(&entry, self.dex_acquired(section, item.key), section)
                            .id(gpui::SharedString::from(format!(
                                "dex-entry-{}-{key}",
                                section.key()
                            )))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.dex_detail = Some(DexDetail {
                                    section,
                                    key: key.to_string(),
                                });
                                window.resize(size(px(this.panel_width()), px(this.height_for())));
                                cx.notify();
                            })),
                    );
                }
            }
            DexSection::Souvenirs => {
                let entries = self
                    .view
                    .dex
                    .get("souvenirs")
                    .and_then(Value::as_object)
                    .cloned()
                    .unwrap_or_default();
                empty = entries.is_empty();
                for (key, record) in entries {
                    let label = record
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or(&key)
                        .to_string();
                    let emoji = record
                        .get("emoji")
                        .and_then(Value::as_str)
                        .unwrap_or("🧳")
                        .to_string();
                    let count = record
                        .get("count")
                        .and_then(Value::as_i64)
                        .unwrap_or(1)
                        .max(1);
                    let entry_key = key.clone();
                    grid = grid.child(
                        dex_live_entry_tile(&emoji, &label, count, section)
                            .id(gpui::SharedString::from(format!(
                                "dex-entry-{}-{key}",
                                section.key()
                            )))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.dex_detail = Some(DexDetail {
                                    section,
                                    key: entry_key.clone(),
                                });
                                window.resize(size(px(this.panel_width()), px(this.height_for())));
                                cx.notify();
                            })),
                    );
                }
            }
        }

        content
            .child(app_header(
                section.emoji(),
                section.label(),
                Some(format!("{got}/{total}").into()),
                on_back,
            ))
            .child(if empty {
                empty_state("这一页还没有收录内容。").into_any_element()
            } else {
                grid.into_any_element()
            })
    }

    fn render_shop(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let shelf = self.shop_shelf;
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.shop_pick = None;
            if this.shop_shelf.is_some() {
                this.shop_shelf = None;
            } else {
                this.route = Route::Home;
            }
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });

        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }

        let Some(shelf) = shelf else {
            let mut grid = div()
                .grid()
                .grid_cols(3)
                .gap_x(px(8.))
                .gap_y(px(10.))
                .pt(px(4.));
            for candidate in ShopShelf::ALL {
                grid = grid.child(
                    tile(
                        match candidate {
                            ShopShelf::Food => "shop-shelf-food",
                            ShopShelf::Bath => "shop-shelf-bath",
                            ShopShelf::Toy => "shop-shelf-toy",
                            ShopShelf::Bait => "shop-shelf-bait",
                            ShopShelf::Medicine => "shop-shelf-medicine",
                            ShopShelf::Promotion => "shop-shelf-promotion",
                        },
                        candidate.emoji(),
                        candidate.label(),
                        candidate.color(),
                    )
                    .id(gpui::SharedString::from(format!(
                        "shop-shelf-{}",
                        candidate.label()
                    )))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.shop_shelf = Some(candidate);
                        this.shop_pick = None;
                        this.notice = None;
                        window.resize(size(px(this.panel_width()), px(this.height_for())));
                        cx.notify();
                    })),
                );
            }
            return content
                .child(app_header(
                    "🛒",
                    "商店",
                    Some(format!("🪙 {}", self.view.coins).into()),
                    on_back,
                ))
                .child(grid);
        };

        let mut pick_bar = None;
        if let Some(pick) = self.shop_pick.as_ref()
            && let Some(item) = item_by_key(&pick.key)
        {
            let quantity = pick.quantity;
            let total = item.price * i64::from(quantity);
            pick_bar = Some(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .px(px(7.))
                    .py(px(6.))
                    .mb(px(8.))
                    .rounded(px(12.))
                    .border_2()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .bg(rgb(theme::BG_CONTENT))
                    .text_size(px(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT))
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .child(format!("{} {}", item.emoji, item.label)),
                    )
                    .child(
                        mini_button("shop-qty-minus", "-", false).on_click(cx.listener(
                            |this, _, _, cx| {
                                if let Some(pick) = this.shop_pick.as_mut() {
                                    pick.quantity = pick.quantity.saturating_sub(1).max(1);
                                }
                                cx.notify();
                            },
                        )),
                    )
                    .child(div().child(quantity.to_string()))
                    .child(
                        mini_button("shop-qty-plus", "+", false).on_click(cx.listener(
                            |this, _, _, cx| {
                                if let Some(pick) = this.shop_pick.as_mut() {
                                    pick.quantity = (pick.quantity + 1).min(99);
                                }
                                cx.notify();
                            },
                        )),
                    )
                    .child(div().child(format!("{total} 🪙")))
                    .child(
                        mini_button("shop-qty-buy", "买", true).on_click(cx.listener(
                            move |this, _, window, cx| {
                                let Some(pick) = this.shop_pick.clone() else {
                                    return;
                                };
                                this.notice = Some(this.buy_item(&pick.key, pick.quantity));
                                this.shop_pick = None;
                                window.resize(size(px(this.panel_width()), px(this.height_for())));
                                cx.notify();
                            },
                        )),
                    )
                    .child(
                        mini_button("shop-qty-cancel", "算了", false).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.shop_pick = None;
                                cx.notify();
                            },
                        )),
                    ),
            );
        }

        let mut grid = div().grid().grid_cols(3).gap(px(8.)).pt(px(4.));
        let mut count = 0;
        for item in ITEMS
            .iter()
            .filter(|item| item.kind == shelf.kind() && item.price > 0)
        {
            count += 1;
            let owned = self
                .view
                .inventory
                .iter()
                .find(|(key, _)| key == item.key)
                .map(|(_, count)| *count)
                .unwrap_or(0);
            let key = item.key;
            let kind = item.kind;
            grid = grid.child(
                shop_item_tile(item, owned, shelf.color())
                    .id(gpui::SharedString::from(format!("shop-buy-{key}")))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if kind == ItemKind::Promotion && owned > 0 {
                            this.notice = Some(format!("{} 已拥有。", item.label));
                            this.shop_pick = None;
                        } else {
                            this.shop_pick = Some(ShopPick {
                                key: key.to_string(),
                                quantity: 1,
                            });
                            this.notice = None;
                        }
                        cx.notify();
                    })),
            );
        }

        content
            .child(app_header(
                shelf.emoji(),
                shelf.label(),
                Some(format!("🪙 {}", self.view.coins).into()),
                on_back,
            ))
            .child(if let Some(bar) = pick_bar { bar } else { div() })
            .child(if count == 0 {
                empty_state("这个货架还空着。").into_any_element()
            } else {
                grid.into_any_element()
            })
    }

    fn render_stats(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.route = Route::Home;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });
        let coin = self
            .save
            .as_ref()
            .map(piggy_core::stats::coin_stats)
            .unwrap_or(piggy_core::stats::CoinStats {
                coins: self.view.coins,
                income: 0,
                expense: 0,
            });
        let fish_has_history = self
            .save
            .as_ref()
            .is_some_and(piggy_core::stats::has_fish_history);
        let fish = self
            .save
            .as_ref()
            .map(|save| {
                piggy_core::stats::fishing_stats_since(
                    save,
                    stats_since_ms(self.stats_range, now_ms()),
                )
            })
            .unwrap_or_else(|| piggy_core::stats::FishingStats {
                caught: self
                    .view
                    .fish_list
                    .as_array()
                    .map(|fish| fish.len() as i64)
                    .unwrap_or(0),
                ..Default::default()
            });
        let coin_history = coin_history_buckets(&self.save, self.stats_range, now_ms());
        let range_income: i64 = coin_history.iter().map(|(_, income, _)| *income).sum();
        let range_expense: i64 = coin_history.iter().map(|(_, _, expense)| *expense).sum();
        let mut range_control = div().flex().gap(px(4.)).mb(px(4.));
        for range in [StatsRange::Day, StatsRange::Week, StatsRange::Month] {
            range_control = range_control.child(
                mini_button(
                    gpui::SharedString::from(format!("stats-range-{}", range.label())),
                    range.label(),
                    self.stats_range == range,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.stats_range = range;
                    cx.notify();
                })),
            );
        }
        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
            .child(app_header("📊", "统计", None, on_back))
            .child(key_value_row("🪙 当前金币", format!("{} 🪙", coin.coins)))
            .child(range_control)
            .child(key_value_row("📈 区间收入", format!("{} 🪙", range_income)))
            .child(key_value_row(
                "📉 区间支出",
                format!("{} 🪙", range_expense),
            ))
            .child(section_title(
                "钓鱼战绩",
                Some(if fish_has_history { "区间" } else { "全期" }.into()),
            ))
            .child(key_value_row("🐟 钓获总数", format!("{} 条", fish.caught)))
            .child(key_value_row("📏 最大尺寸", format!("{} cm", fish.max_cm)))
            .child(
                div()
                    .pt(px(6.))
                    .text_size(px(11.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child("稀有度分布"),
            )
            .child(key_value_row("普通", fish.common.to_string()))
            .child(key_value_row("少见", fish.uncommon.to_string()))
            .child(key_value_row("稀有", fish.rare.to_string()))
            .child(key_value_row("传说", fish.legend.to_string()))
            .child(
                div()
                    .mt(px(8.))
                    .child(section_title(
                        self.stats_range.title(),
                        Some("收入/支出".into()),
                    ))
                    .child(if coin_history.is_empty() {
                        empty_state("暂无按天记录")
                    } else {
                        stats_coin_chart(&coin_history)
                    }),
            )
            .child(
                div()
                    .mt(px(8.))
                    .child(section_title("鱼获尺寸分布", Some("cm".into())))
                    .child(stats_size_chart(fish.size_buckets)),
            )
    }

    fn render_settings(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.route = Route::Home;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });

        let sound = switch("setting-sound", self.view.sound_on).on_click(cx.listener(
            |this, _, window, cx| {
                this.apply_sound(!this.view.sound_on, window, cx);
            },
        ));

        let mut time_control = segmented_control();
        for scale in [1u8, 12, 30, 60] {
            time_control = time_control.child(
                segment_button(
                    gpui::SharedString::from(format!("scale-{scale}")),
                    format!("{scale}×"),
                    self.view.time_scale == scale,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_time_scale(scale, window, cx);
                })),
            );
        }

        let offline = switch("setting-offline-feed", self.view.offline_feed).on_click(cx.listener(
            |this, _, window, cx| {
                this.apply_offline_feed(!this.view.offline_feed, window, cx);
            },
        ));

        let mut panel_control = segmented_control();
        for scale in [90u8, 100, 110] {
            panel_control = panel_control.child(
                segment_button(
                    gpui::SharedString::from(format!("panel-scale-{scale}")),
                    format!("{scale}%"),
                    self.view.panel_scale == scale,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_panel_scale(scale, window, cx);
                })),
            );
        }

        let mut bubble_control = segmented_control();
        for scale in [80u8, 100, 120] {
            bubble_control = bubble_control.child(
                segment_button(
                    gpui::SharedString::from(format!("bubble-scale-{scale}")),
                    format!("{scale}%"),
                    self.view.bubble_scale == scale,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_bubble_scale(scale, window, cx);
                })),
            );
        }

        let mut scene_control = segmented_control();
        for scale in [70u8, 100, 130] {
            scene_control = scene_control.child(
                segment_button(
                    gpui::SharedString::from(format!("scene-scale-{scale}")),
                    format!("{scale}%"),
                    self.view.scene_scale == scale,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_scene_scale(scale, window, cx);
                })),
            );
        }

        if self.update_status.is_none() {
            self.start_update_check(cx);
        }
        let update_status = self.update_status.clone().unwrap_or_default();
        let check_update = mini_button("check-update", "重新检查", true).on_click(cx.listener(
            |this, _, _, cx| {
                this.start_update_check(cx);
            },
        ));
        let download = self.update_manifest.clone().filter(|manifest| {
            manifest.url.is_some()
                && manifest.sha256.is_some()
                && manifest.size.is_some()
                && manifest.signature.is_some()
        });
        let installed = self.update_installed.clone();
        let retry_active = self.retry_state.is_some();
        let retry_update = self.update_error.is_some()
            && self.update_manifest.is_some()
            && self.update_installed.is_none();
        let downloading = self.update_progress.is_some();
        let mut update_actions = div().flex().items_center().gap(px(6.)).child(check_update);
        if downloading {
            update_actions = update_actions.child(
                mini_button("cancel-update-download", "取消", false)
                    .on_click(cx.listener(|this, _, _, cx| this.cancel_update_download(cx))),
            );
        } else if retry_update {
            let manifest = self.update_manifest.clone().expect("retry manifest");
            update_actions = update_actions.child(
                mini_button("retry-update-install", "重新下载安装", true).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.start_update_download(manifest.clone(), cx);
                    },
                )),
            );
        } else if retry_active {
            update_actions = update_actions.child(
                mini_button("cancel-update-retry", "取消自动重试", false).on_click(
                    cx.listener(|this, _, window, cx| this.cancel_rollback_retry(window, cx)),
                ),
            );
        }
        if !downloading && let Some(installed) = installed {
            update_actions = update_actions.child(
                mini_button("restart-update", "重启并更新", true)
                    .on_click(cx.listener(|this, _, _, cx| this.restart_for_update(cx))),
            );
            let _ = installed;
        } else if !downloading
            && !retry_update
            && let Some(manifest) = download
        {
            update_actions =
                update_actions.child(mini_button("download-update", "下载更新", false).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.start_update_download(manifest.clone(), cx);
                    }),
                ));
        }

        let remember_window = mini_button("remember-window", "记住当前位置", false).on_click(
            cx.listener(|this, _, window, cx| {
                let origin = window.bounds().origin;
                this.apply_window_position(
                    f32::from(origin.x).round() as i32,
                    f32::from(origin.y).round() as i32,
                    window,
                    cx,
                );
            }),
        );

        let mut fish_cap_control = segmented_control();
        for cap in [20usize, 50, 100, 200] {
            fish_cap_control = fish_cap_control.child(
                segment_button(
                    gpui::SharedString::from(format!("fish-cap-{cap}")),
                    format!("{cap} 条"),
                    self.view.fish_bag_cap == cap,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_fish_bag_cap(cap, window, cx);
                })),
            );
        }

        let quiet = switch("setting-quiet", self.view.quiet).on_click(cx.listener(
            |this, _, window, cx| {
                this.apply_quiet(!this.view.quiet, window, cx);
            },
        ));

        let notify_switch = switch("setting-notify", self.view.notify_enabled).on_click(
            cx.listener(|this, _, window, cx| {
                this.apply_notify_change(
                    PendingChange::NotifyEnabled(!this.view.notify_enabled),
                    window,
                    cx,
                );
            }),
        );

        let mut notify_quiet_control = segmented_control();
        for mode in [
            notify::QuietMode::Off,
            notify::QuietMode::Night22To8,
            notify::QuietMode::Night23To7,
        ] {
            notify_quiet_control = notify_quiet_control.child(
                segment_button(
                    gpui::SharedString::from(format!("notify-quiet-{}", mode.key())),
                    mode.label(),
                    self.view.notify_quiet == mode.key(),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_notify_change(
                        PendingChange::NotifyQuiet(mode.key().to_string()),
                        window,
                        cx,
                    );
                })),
            );
        }

        let mut notify_interval_control = segmented_control();
        for seconds in [300u64, 900, 1800] {
            notify_interval_control = notify_interval_control.child(
                segment_button(
                    gpui::SharedString::from(format!("notify-interval-{seconds}")),
                    format!("{} 分", seconds / 60),
                    self.view.notify_interval_secs == seconds,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_notify_change(PendingChange::NotifyInterval(seconds), window, cx);
                })),
            );
        }

        let backup_count = self
            .store
            .as_ref()
            .and_then(|store| store.backup_files().ok())
            .map(|files| files.len())
            .unwrap_or(0);
        let save_info = match &self.store {
            Some(store) => {
                let path = store.native_path();
                let size = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
                let schema = self
                    .save
                    .as_ref()
                    .map(|save| save.schema_version)
                    .unwrap_or(0);
                format!(
                    "{} · schema v{} · {:.1} KB · {} 份备份",
                    path.display(),
                    schema,
                    size as f64 / 1024.,
                    backup_count
                )
            }
            None => "没有找到可写入的存档目录".to_string(),
        };
        let clean_backups = mini_button("prune-backups", "清理旧备份", false).on_click(
            cx.listener(|this, _, window, cx| {
                let result = match &this.store {
                    Some(store) => store.prune_backups(10).map_err(|error| error.to_string()),
                    None => Err("没有可清理的存档目录".to_string()),
                };
                this.notice = Some(match result {
                    Ok(removed) => format!("清理了 {removed} 份旧备份，保留最近 10 份"),
                    Err(error) => format!("清理失败：{error}"),
                });
                window.resize(size(px(this.panel_width()), px(this.height_for())));
                cx.notify();
            }),
        );

        let export_diagnostics = mini_button("export-diagnostics", "导出诊断", false).on_click(
            cx.listener(move |this, _, window, cx| {
                let result = match save_root() {
                    Some(root) => write_diagnostics(
                        &root,
                        this.save.as_ref(),
                        backup_count,
                        this.update_status.as_deref(),
                    )
                    .map(|path| format!("诊断已导出：{}", path.display()))
                    .map_err(|error| error.to_string()),
                    None => Err("没有可写入的存档目录".to_string()),
                };
                this.notice = Some(match result {
                    Ok(message) => message,
                    Err(error) => format!("导出失败：{error}"),
                });
                window.resize(size(px(this.panel_width()), px(this.height_for())));
                cx.notify();
            }),
        );
        let archive_actions = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(clean_backups)
            .child(export_diagnostics);

        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
            .child(app_header("⚙️", "设置", None, on_back))
            .child(setting_switch_block(
                "音效",
                "播放提示音；写入 piggy.save.json",
                sound,
            ))
            .child(setting_body_block(
                "时间倍率",
                "小猪时间流速；写入 piggy.save.json",
                time_control,
            ))
            .child(setting_switch_block(
                "离线自动照顾",
                "关闭后不自动喂食/洗澡；写入 piggy.save.json",
                offline,
            ))
            .child(setting_body_block(
                "面板尺寸",
                "宽度即时生效；写入 pig.panelScale",
                panel_control,
            ))
            .child(setting_body_block(
                "气泡大小",
                "各页气泡字号；写入 pig.bubbleScale",
                bubble_control,
            ))
            .child(setting_body_block(
                "小猪尺寸",
                "场景小猪缩放；写入 pig.sceneScale，5 秒内跟随",
                scene_control,
            ))
            .child(setting_body_block(
                "鱼篓容量",
                "鱼篓上限；写入 pig.fishBagCap",
                fish_cap_control,
            ))
            .child(setting_switch_block(
                "免打扰",
                "不主动弹气泡；写入 pig.quiet",
                quiet,
            ))
            .child(setting_notify_block(
                notify_switch,
                notify_quiet_control,
                notify_interval_control,
            ))
            .child(setting_body_block(
                "窗口位置",
                format!(
                    "记录 ({}, {})；写入 pig.windowX/Y，下次恢复",
                    self.view.window_x, self.view.window_y
                ),
                remember_window,
            ))
            .child(setting_body_block(
                "更新",
                format!("当前 v{} · {update_status}", piggy_core::VERSION),
                update_actions,
            ))
            .child(setting_body_block("存档", save_info, archive_actions).border_b(px(0.)))
    }

    fn render_card(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.card_edit = None;
            this.route = Route::Home;
            this.notice = None;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });

        let progress = level_progress(self.view.xp);
        let (title, title_emoji) = piggy_core::growth::title_for(progress.level);
        let birthday = self
            .view
            .birthday
            .map(|(month, day)| format!("{month} 月 {day} 日"))
            .unwrap_or_else(|| "—".to_string());
        let zodiac = self
            .view
            .zodiac
            .map(|zodiac| format!("{} {}", zodiac.emoji, zodiac.label))
            .unwrap_or_else(|| "—".to_string());
        let personality = self
            .view
            .personality
            .map(|personality| format!("{} {}", personality.emoji, personality.label))
            .unwrap_or_else(|| "—".to_string());
        let foot = format!(
            "养了 {} 天 · 证书 {} · 纪念品 {} · 毕业 {}",
            self.view.age_days, self.view.certificates, self.view.souvenirs, self.view.graduations
        );
        let editing = self.card_edit.as_ref().map(|edit| edit.field);

        let avatar = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(72.))
            .rounded(px(18.))
            .bg(rgb(theme::BG_INPUT))
            .border_2()
            .border_color(rgb(0xd4c4a8))
            .shadow(vec![theme::tile_shadow(3.)])
            .child(
                div()
                    .text_size(px(40.))
                    .line_height(px(42.))
                    .child(self.view.skin_emoji()),
            );

        let mut who = div().flex().flex_col().gap(px(3.)).min_w_0().flex_1();
        if editing == Some(CardField::Name) {
            who = who.child(self.render_card_editor(None, cx));
        } else {
            who = who.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(15.))
                            .font_weight(FontWeight(800.))
                            .line_height(px(20.))
                            .text_color(rgb(theme::TEXT))
                            .child(self.view.name.clone()),
                    )
                    .child(self.card_pencil(CardField::Name, cx)),
            );
        }
        who = who
            .child(
                div()
                    .truncate()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child(format!("Lv.{} {} {}", progress.level, title_emoji, title)),
            )
            .child(
                div()
                    .truncate()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child(self.view.stage_label),
            );

        let mut details = div().flex().flex_col();
        details = details
            .child(card_field("生日", birthday, false))
            .child(card_field("星座", zodiac, false))
            .child(card_field("性格", personality, false));
        if editing == Some(CardField::Catchphrase) {
            details = details.child(self.render_card_editor(Some("口头禅"), cx));
        } else {
            details = details.child(
                card_field("口头禅", self.view.catchphrase.clone(), false)
                    .child(self.card_pencil(CardField::Catchphrase, cx)),
            );
        }
        if editing == Some(CardField::Motto) {
            details = details.child(self.render_card_editor(Some("签名"), cx));
        } else {
            details = details.child(
                card_field("签名", format!("「{}」", self.view.motto), true)
                    .child(self.card_pencil(CardField::Motto, cx)),
            );
        }
        details = details.child(
            div()
                .mt(px(12.))
                .pt(px(9.))
                .border_t(px(1.5))
                .border_color(rgb(0xd4c4a8))
                .border_dashed()
                .text_center()
                .text_size(px(10.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::TEXT_2))
                .child(foot),
        );

        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
            .child(app_header("🪪", "居民卡", None, on_back))
            .child(
                div()
                    .relative()
                    .rounded(px(20.))
                    .border(px(1.5))
                    .border_color(rgb(0xd4c4a8))
                    .bg(rgb(0xf7f3df))
                    .overflow_hidden()
                    .child(card_dots())
                    .child(
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .p(px(14.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(12.))
                                    .mb(px(12.))
                                    .child(avatar)
                                    .child(who),
                            )
                            .child(details),
                    ),
            )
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

fn setting_switch_block(title: &'static str, note: &'static str, control: impl IntoElement) -> Div {
    div()
        .py(px(10.))
        .border_b(px(1.5))
        .border_color(rgb(theme::BORDER_LIGHT))
        .border_dashed()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight(700.))
                                .text_color(rgb(theme::TEXT))
                                .child(title),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .line_height(px(14.))
                                .text_color(rgb(theme::TEXT_2))
                                .child(note),
                        ),
                )
                .child(control),
        )
}

fn setting_body_block(
    title: &'static str,
    note: impl Into<gpui::SharedString>,
    body: impl IntoElement,
) -> Div {
    let note: gpui::SharedString = note.into();
    div()
        .py(px(10.))
        .border_b(px(1.5))
        .border_color(rgb(theme::BORDER_LIGHT))
        .border_dashed()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight(700.))
                        .text_color(rgb(theme::TEXT))
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .line_height(px(14.))
                        .text_color(rgb(theme::TEXT_2))
                        .child(note),
                ),
        )
        .child(body)
}

fn setting_notify_block(
    enabled: impl IntoElement,
    quiet: impl IntoElement,
    interval: impl IntoElement,
) -> Div {
    div()
        .py(px(6.))
        .border_b(px(1.5))
        .border_color(rgb(theme::BORDER_LIGHT))
        .border_dashed()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight(700.))
                        .text_color(rgb(theme::TEXT))
                        .child("系统通知"),
                )
                .child(enabled),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .mt(px(4.))
                .child(
                    div()
                        .w(px(44.))
                        .text_size(px(10.))
                        .text_color(rgb(theme::TEXT_2))
                        .child("免打扰"),
                )
                .child(quiet),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .mt(px(4.))
                .child(
                    div()
                        .w(px(44.))
                        .text_size(px(10.))
                        .text_color(rgb(theme::TEXT_2))
                        .child("间隔"),
                )
                .child(interval),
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

fn clock_text(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

fn pomodoro_option(minutes: u32, featured: bool) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .py(px(8.))
        .rounded(px(12.))
        .border_2()
        .border_color(if featured {
            rgb(theme::PRIMARY_ACTIVE)
        } else {
            rgb(theme::BORDER_LIGHT)
        })
        .bg(if featured {
            rgb(theme::PRIMARY)
        } else {
            rgb(theme::BG_INPUT)
        })
        .text_color(if featured {
            gpui::white()
        } else {
            gpui::Hsla::from(rgb(theme::TEXT))
        })
        .cursor_pointer()
        .child(
            div()
                .text_size(px(17.))
                .font_weight(FontWeight(800.))
                .child(minutes.to_string()),
        )
        .child(
            div()
                .text_size(px(9.5))
                .font_weight(FontWeight::SEMIBOLD)
                .child("分钟"),
        )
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

fn card_field(label: &'static str, value: String, bubble: bool) -> Div {
    let mut pill = div()
        .flex_1()
        .min_w_0()
        .px(px(11.))
        .py(px(5.))
        .bg(rgb(0xfaf8f2))
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(theme::TEXT_BODY));

    pill = if bubble {
        pill.rounded(px(12.)).line_height(px(17.))
    } else {
        pill.rounded(px(50.)).truncate()
    };

    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .mt(px(7.))
        .child(
            div()
                .w(px(44.))
                .flex_none()
                .text_size(px(10.5))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(label),
        )
        .child(pill.child(value))
}

/// Two-level warm dot pattern, approximated with a fixed layered grid because
/// GPUI 0.2 has no CSS gradients.
fn card_dots() -> Div {
    let mut layer = div()
        .absolute()
        .inset(px(0.))
        .flex()
        .flex_wrap()
        .overflow_hidden();
    for _ in 0..140 {
        layer = layer.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(26.6))
                .h(px(28.))
                .child(
                    div()
                        .size(px(1.5))
                        .rounded(px(1.))
                        .bg(gpui::rgba(0xc4b89e26)),
                ),
        );
    }
    layer
}

impl Render for PiggyPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.settle_offline_once(window, cx);
        self.check_status_notifications(cx);
        self.ensure_travel_timer(cx);
        self.ensure_study_timer(cx);
        self.ensure_work_timer(cx);
        self.ensure_interest_timer(cx);
        self.ensure_auto_fish_timer(cx);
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
mod tests {
    use super::*;

    #[test]
    fn home_has_two_pages_of_nine() {
        let panel = PiggyPanel::new();
        assert_eq!(panel.home_pages(), 2);
        assert_eq!(AppKey::ALL.len(), 14);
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
            r#"{"version":15,"name":"团子","coins":1234,"xp":5000,"satiety":50,"happiness":60,"cleanliness":70,"health":4,"traits":{"intel":3,"charm":2,"strong":1},"weightG":2400,"inventory":{"apple":3,"soap":1,"unknown":2},"personality":"peppy","birthday":{"month":9,"day":30},"catchphrase":"嘿嘿","motto":"今天也要元气满满！","ageMs":172800000,"lessons":{"chinese":20},"daily":{"signIn":{"index":3}}}"#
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
        assert_eq!(
            view.personality.map(|personality| personality.label),
            Some("元气")
        );
        assert_eq!(view.birthday, Some((9, 30)));
        assert_eq!(view.zodiac.map(|zodiac| zodiac.label), Some("天秤座"));
        assert_eq!(view.catchphrase, "嘿嘿");
        assert_eq!(view.motto, "今天也要元气满满！");
        assert_eq!(view.stage_label, "幼年猪");
        assert_eq!(view.age_days, 2);
        assert_eq!(view.graduations, 2);
        assert!(view.inventory.contains(&("apple".to_string(), 3)));
        assert!(view.inventory.contains(&("soap".to_string(), 1)));
        assert!(view.inventory.contains(&("unknown".to_string(), 2)));
        assert_eq!(view.lessons["chinese"], 20);
    }

    #[test]
    fn dex_sections_count_unlocked_entries() {
        let mut panel = PiggyPanel::new();
        panel.view.dex = serde_json::json!({
            "forms": {"king": {"count": 1}},
            "skins": {},
            "fish": {"fish_crucian": {"count": 3}},
            "items": {"apple": {"count": 4}},
            "souvenirs": {"shell": {"count": 1}}
        });
        assert_eq!(panel.dex_got(DexSection::Forms), 1);
        assert_eq!(panel.dex_got(DexSection::Skins), 0);
        assert_eq!(panel.dex_got(DexSection::Fish), 1);
        assert_eq!(panel.dex_got(DexSection::Items), 1);
        assert_eq!(panel.dex_got(DexSection::Souvenirs), 1);
        assert_eq!(panel.dex_entries_len(DexSection::Forms), 2);
        assert_eq!(panel.dex_entries_len(DexSection::Skins), 13);
        assert_eq!(panel.dex_entries_len(DexSection::Fish), 100);
        assert_eq!(panel.dex_entries_len(DexSection::Items), 90);
    }

    #[test]
    fn buying_deducts_coins_and_adds_inventory() {
        let mut panel = PiggyPanel::new();
        panel.save = None;
        panel.store = None;
        panel.view.coins = 100;
        panel.view.inventory = Vec::new();
        let message = panel.buy_item("apple", 1);
        assert_eq!(panel.view.coins, 94);
        assert_eq!(panel.view.inventory, vec![("apple".to_string(), 1)]);
        assert!(message.contains("未找到可写入的存档"));

        panel.view.coins = 100;
        panel.view.inventory = Vec::new();
        panel.buy_item("apple", 2);
        assert_eq!(panel.view.coins, 88);
        assert_eq!(panel.view.inventory, vec![("apple".to_string(), 2)]);

        panel.view.coins = 3;
        let message = panel.buy_item("bread", 1);
        assert_eq!(panel.view.coins, 3);
        assert!(message.contains("金币不够"));
    }

    #[test]
    fn souvenir_sale_pays_price_and_removes_one_entry() {
        let list = serde_json::json!([
            {"key": "ginkgo", "emoji": "🍃", "label": "银杏叶", "rarity": "common"},
            {"key": "shell", "emoji": "🐚", "label": "贝壳", "rarity": "common"}
        ]);
        let (coins, next, label, _, price) = sell_souvenir_change(4286, &list, 0).unwrap();
        assert_eq!(label, "银杏叶");
        assert_eq!(price, 30);
        assert_eq!(coins, 4316);
        assert_eq!(next.as_array().unwrap().len(), 1);

        let mut panel = PiggyPanel::new();
        panel.view.coins = 4286;
        panel.view.souvenir_list = next.clone();
        panel.view.souvenirs = 2;
        panel.view.dex = serde_json::json!({"souvenirs": {"ginkgo": {"count": 3}}});
        panel.apply_change(PendingChange::SellSouvenir {
            coins,
            souvenirs: next,
        });
        assert_eq!(panel.view.coins, 4316);
        assert_eq!(panel.view.souvenirs, 1);
        assert_eq!(panel.view.dex["souvenirs"]["ginkgo"]["count"], 3);
    }

    #[test]
    fn souvenir_sale_accepts_legacy_string_entries() {
        let list = serde_json::json!(["shell", {"key": "ginkgo"}]);
        let (coins, next, label, _, price) = sell_souvenir_change(100, &list, 0).unwrap();
        assert_eq!(label, "一枚海螺");
        assert_eq!(price, 320);
        assert_eq!(coins, 420);
        assert_eq!(next.as_array().unwrap().len(), 1);
    }

    #[test]
    fn souvenir_sale_rejects_missing_entry() {
        assert!(sell_souvenir_change(100, &serde_json::json!([]), 0).is_err());
        assert!(sell_souvenir_change(100, &serde_json::json!([{"key": "ginkgo"}]), 3).is_err());
        assert!(
            sell_souvenir_change(100, &serde_json::json!([{"key": "not-in-catalog"}]), 0).is_err()
        );
    }

    #[test]
    fn souvenir_sale_write_failure_keeps_a_retry_candidate() {
        use std::os::unix::fs::PermissionsExt;

        let root = std::env::temp_dir().join(format!("piggy-sale-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let store = SaveStore::new(&root);
        let mut original = NativeSave::empty();
        original.owner = serde_json::json!({
            "coins": 4286,
            "souvenirs": [{"key": "ginkgo", "emoji": "🍃", "label": "银杏叶", "rarity": "common"}],
            "stats": {"sales": 0}
        });
        store.write_native(&original).unwrap();

        let mut panel = PiggyPanel::new();
        panel.save = Some(original.clone());
        panel.store = Some(store);
        panel.view.coins = 4286;
        panel.view.souvenir_list = original.owner["souvenirs"].clone();
        panel.view.souvenirs = 1;
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o555)).unwrap();
        let mut candidate = original;
        candidate.owner["coins"] = serde_json::json!(4316);
        candidate.owner["souvenirs"] = serde_json::json!([]);
        candidate.owner["stats"]["sales"] = serde_json::json!(1);
        let result = panel.save_change(
            candidate,
            PendingChange::SellSouvenir {
                coins: 4316,
                souvenirs: serde_json::json!([]),
            },
        );
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o755)).unwrap();

        assert!(result.is_err());
        assert!(panel.retry_save.is_some());
        assert_eq!(panel.view.coins, 4286);
        assert_eq!(panel.view.souvenir_list.as_array().unwrap().len(), 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn travel_gates_check_coins_requirements_and_needs() {
        let park = TRIPS.iter().find(|trip| trip.key == "park").unwrap();
        assert_eq!(travel_block_reason(park, 100, 50, 4, false, false), None);
        assert_eq!(
            travel_block_reason(park, 10, 50, 4, false, false),
            Some("差5🪙".to_string())
        );
        assert_eq!(
            travel_block_reason(park, 100, 10, 4, false, false),
            Some("太饿了".to_string())
        );
        let space = TRIPS
            .iter()
            .find(|trip| trip.key == "spacestation")
            .unwrap();
        assert_eq!(
            travel_block_reason(space, 10000, 50, 4, false, false),
            Some("需 当过宇航员".to_string())
        );
        assert_eq!(travel_block_reason(space, 10000, 50, 4, true, false), None);
        assert_eq!(
            travel_block_reason(park, 100, 50, 4, false, true),
            Some("旅途中".to_string())
        );
    }

    #[test]
    fn travel_change_updates_stats_and_souvenir_count() {
        let mut panel = PiggyPanel::new();
        panel.apply_change(PendingChange::Travel {
            coins: 4286,
            happiness: 71,
            satiety: 46,
            souvenirs: serde_json::json!([{"key": "ginkgo", "count": 1}]),
            dex: serde_json::json!({"souvenirs": {"ginkgo": {"count": 3}}}),
            activity: None,
        });
        assert_eq!(panel.view.coins, 4286);
        assert_eq!(panel.view.happiness, 71);
        assert_eq!(panel.view.satiety, 46);
        assert_eq!(panel.view.souvenir_list.as_array().unwrap().len(), 1);
        assert_eq!(panel.view.souvenirs, 1);
        assert_eq!(panel.view.dex["souvenirs"]["ginkgo"]["count"], 3);
    }

    #[test]
    fn auto_fish_toggle_updates_view_state() {
        let mut panel = PiggyPanel::new();
        panel.apply_change(PendingChange::AutoFish {
            on: true,
            at: 5_000,
            every: 6_000,
        });
        assert!(panel.view.auto_fish);
        assert_eq!(panel.view.auto_fish_at, 5_000);
        assert_eq!(panel.view.auto_fish_every, 6_000);
        panel.apply_change(PendingChange::AutoFish {
            on: false,
            at: 0,
            every: 0,
        });
        assert!(!panel.view.auto_fish);
    }

    #[test]
    fn manual_fish_catch_updates_dex_and_bag_count() {
        let mut panel = PiggyPanel::new();
        panel.view.fish_bag = 0;
        panel.apply_change(PendingChange::FishCatch {
            dex: serde_json::json!({"fish": {"fish_crucian": {"count": 4}}}),
            fish_list: serde_json::json!([{"key": "fish_crucian"}]),
        });
        assert_eq!(panel.view.fish_bag, 1);
        assert_eq!(panel.view.dex["fish"]["fish_crucian"]["count"], 4);
    }

    #[test]
    fn bait_purchase_updates_coins_and_inventory() {
        let mut panel = PiggyPanel::new();
        panel.view.coins = 100;
        panel.view.inventory = vec![("bait_worm".to_string(), 1)];
        panel.apply_change(PendingChange::BaitBuy {
            coins: 75,
            inventory: vec![("bait_worm".to_string(), 6)],
        });
        assert_eq!(panel.view.coins, 75);
        assert_eq!(panel.view.inventory[0].1, 6);
    }

    #[test]
    fn spot_purchase_updates_view() {
        let mut panel = PiggyPanel::new();
        panel.view.coins = 2_000;
        panel.apply_change(PendingChange::Spot {
            key: "lake".to_string(),
            coins: 500,
            owned: vec!["lake".to_string(), "river".to_string()],
        });
        assert_eq!(panel.view.fishing_spot, "lake");
        assert_eq!(panel.view.coins, 500);
        assert_eq!(panel.view.owned_spots, vec!["lake", "river"]);
    }

    #[test]
    fn rod_and_bait_selection_update_view() {
        let mut panel = PiggyPanel::new();
        panel.view.coins = 1_000;
        panel.apply_change(PendingChange::Rod {
            level: 2,
            coins: 200,
            owned: vec![1, 2],
        });
        assert_eq!(panel.view.fishing_rod, 2);
        assert_eq!(panel.view.coins, 200);
        assert_eq!(panel.view.owned_rods, vec![1, 2]);
        panel.apply_change(PendingChange::BaitSelect("bait_shrimp".to_string()));
        assert_eq!(panel.view.fishing_bait, "bait_shrimp");
    }

    #[test]
    fn bait_use_updates_inventory() {
        let mut panel = PiggyPanel::new();
        panel.view.inventory = vec![("bait_worm".to_string(), 5)];
        panel.apply_change(PendingChange::BaitUsed {
            inventory: vec![("bait_worm".to_string(), 4)],
        });
        assert_eq!(panel.view.inventory[0].1, 4);
    }

    #[test]
    fn fish_action_updates_coins_stats_and_bag() {
        let mut panel = PiggyPanel::new();
        panel.view.coins = 100;
        panel.view.satiety = 20;
        panel.view.happiness = 50;
        panel.apply_change(PendingChange::FishAction {
            coins: 120,
            satiety: 30,
            happiness: 52,
            fish_list: serde_json::json!([{"key": "fish_sturgeon"}]),
        });
        assert_eq!(panel.view.coins, 120);
        assert_eq!(panel.view.satiety, 30);
        assert_eq!(panel.view.happiness, 52);
        assert_eq!(panel.view.fish_bag, 1);
        assert_eq!(panel.view.fish_list.as_array().unwrap().len(), 1);
    }

    #[test]
    fn auto_fish_catch_updates_dex_and_bag_count() {
        let mut panel = PiggyPanel::new();
        panel.view.fish_bag = 2;
        panel.apply_change(PendingChange::AutoFishCatch {
            dex: serde_json::json!({"fish": {"fish_crucian": {"count": 1}}}),
            at: 9_000,
            fish_list: serde_json::json!([{"key": "fish_crucian"}, {"key": "fish_carp"}, {"key": "fish_loach"}]),
        });
        assert_eq!(panel.view.fish_bag, 3);
        assert_eq!(panel.view.auto_fish_at, 9_000);
        assert_eq!(panel.view.dex["fish"]["fish_crucian"]["count"], 1);
    }

    #[test]
    fn offline_change_applies_stats_and_souvenirs() {
        let mut panel = PiggyPanel::new();
        panel.view.happiness = 50;
        panel.view.satiety = 50;
        panel.view.coins = 100;
        panel.view.cleanliness = 40;
        panel.apply_change(PendingChange::Offline {
            coins: 140,
            happiness: 47,
            satiety: 52,
            cleanliness: 46,
            lessons: serde_json::json!({"chinese": 21}),
            pig_interests: serde_json::json!({}),
            auto_fish: false,
            auto_fish_at: 0,
            auto_fish_every: 0,
            fish_list: serde_json::json!([]),
            intel: 4,
            charm: 2,
            strong: 1,
            souvenirs: serde_json::json!([{"key": "ginkgo"}]),
            dex: serde_json::json!({"souvenirs": {"ginkgo": {"count": 1}}}),
            activity: None,
        });
        assert_eq!(panel.view.coins, 140);
        assert_eq!(panel.view.happiness, 47);
        assert_eq!(panel.view.satiety, 52);
        assert_eq!(panel.view.cleanliness, 46);
        assert_eq!(panel.view.lessons["chinese"], 21);
        assert_eq!(panel.view.intel, 4);
        assert_eq!(panel.view.souvenirs, 1);
        assert_eq!(panel.view.dex["souvenirs"]["ginkgo"]["count"], 1);
        assert!(panel.view.activity.is_none());
    }

    #[test]
    fn travel_recall_change_returns_stats_and_keeps_souvenirs() {
        let activity = TripActivity::start(&TRIPS[0], 0, 100);
        let refund = activity.recall_refund(50_000);
        assert_eq!(refund.coins, 8);
        assert_eq!(refund.happiness, 3);
        assert_eq!(refund.satiety, 2);

        let mut panel = PiggyPanel::new();
        panel.view.coins = 1_000;
        panel.view.happiness = 50;
        panel.view.satiety = 50;
        panel.view.activity = Some(activity);
        panel.view.souvenir_list = serde_json::json!([{"key": "ginkgo"}]);
        panel.view.souvenirs = 1;
        panel.apply_change(PendingChange::Travel {
            coins: 1_008,
            happiness: 47,
            satiety: 52,
            souvenirs: panel.view.souvenir_list.clone(),
            dex: serde_json::json!({}),
            activity: None,
        });
        assert_eq!(panel.view.coins, 1_008);
        assert_eq!(panel.view.happiness, 47);
        assert_eq!(panel.view.satiety, 52);
        assert!(panel.view.activity.is_none());
        assert_eq!(panel.view.souvenirs, 1);
    }

    #[test]
    fn travel_change_applies_and_clears_the_activity() {
        let activity = TripActivity::start(&TRIPS[0], 1_000, 4);
        let mut panel = PiggyPanel::new();
        panel.apply_change(PendingChange::Travel {
            coins: 4_591,
            happiness: 76,
            satiety: 43,
            souvenirs: serde_json::json!([]),
            dex: serde_json::json!({}),
            activity: Some(activity.to_value()),
        });
        assert_eq!(
            panel.view.activity.as_ref().map(|entry| entry.key.as_str()),
            Some("park")
        );
        assert_eq!(panel.view.activity.as_ref().unwrap().seconds_left(3_000), 2);
        panel.apply_change(PendingChange::Travel {
            coins: 4_591,
            happiness: 76,
            satiety: 43,
            souvenirs: serde_json::json!([{"key": "ginkgo"}]),
            dex: serde_json::json!({"souvenirs": {"ginkgo": {"count": 1}}}),
            activity: None,
        });
        assert!(panel.view.activity.is_none());
        assert_eq!(panel.view.souvenir_list.as_array().unwrap().len(), 1);
    }

    #[test]
    fn work_gates_check_level_lessons_and_satiety() {
        let bricks = JOBS.iter().find(|job| job.key == "bricks").unwrap();
        assert_eq!(
            work_block_reason(
                bricks,
                1,
                &serde_json::json!({}),
                &serde_json::json!({}),
                50,
                4
            ),
            None
        );
        assert_eq!(
            work_block_reason(
                bricks,
                1,
                &serde_json::json!({}),
                &serde_json::json!({}),
                50,
                1
            ),
            Some("健康太弱".to_string())
        );
        let chef = JOBS.iter().find(|job| job.key == "chef").unwrap();
        assert!(
            work_block_reason(
                chef,
                6,
                &serde_json::json!({}),
                &serde_json::json!({}),
                50,
                4
            )
            .unwrap()
            .contains("Lv.12")
        );
        assert_eq!(
            work_block_reason(
                chef,
                12,
                &serde_json::json!({}),
                &serde_json::json!({}),
                10,
                4
            ),
            Some("太饿了".to_string())
        );
    }

    #[test]
    fn work_start_records_the_shift_without_paying_early() {
        let activity = WorkActivity::start(&JOBS[0], 1_000, 4);
        let mut panel = PiggyPanel::new();
        panel.view.coins = 4_607;
        panel.view.satiety = 50;
        panel.view.cleanliness = 70;
        panel.apply_change(PendingChange::WorkStart {
            activity: activity.to_value(),
        });
        assert_eq!(panel.view.coins, 4_607);
        assert_eq!(panel.view.satiety, 50);
        assert_eq!(panel.view.cleanliness, 70);
        assert_eq!(
            panel
                .view
                .work_activity
                .as_ref()
                .map(|activity| activity.job_key.as_str()),
            Some(JOBS[0].key)
        );
        assert_eq!(panel.view.work_activity.as_ref().unwrap().ends_at, 5_000);
    }

    #[test]
    fn offline_change_clears_work_activity_and_applies_pay() {
        let activity = WorkActivity::start(&JOBS[0], 1_000, 4);
        let mut panel = PiggyPanel::new();
        panel.view.work_activity = Some(activity);
        panel.apply_change(PendingChange::Offline {
            coins: 4_647,
            happiness: 79,
            satiety: 44,
            cleanliness: 66,
            lessons: serde_json::json!({}),
            pig_interests: serde_json::json!({}),
            auto_fish: false,
            auto_fish_at: 0,
            auto_fish_every: 0,
            fish_list: serde_json::json!([]),
            intel: 9,
            charm: 4,
            strong: 1,
            souvenirs: serde_json::json!([]),
            dex: serde_json::json!({}),
            activity: None,
        });
        assert!(panel.view.work_activity.is_none());
        assert_eq!(panel.view.coins, 4_647);
        assert_eq!(panel.view.satiety, 44);
        assert_eq!(panel.view.cleanliness, 66);
    }

    #[test]
    fn interest_start_applies_tuition_and_activity() {
        let activity = InterestActivity::start(&INTERESTS[0], 1_000, 4);
        let mut panel = PiggyPanel::new();
        panel.view.coins = 100;
        panel.apply_change(PendingChange::InterestStart {
            coins: 60,
            activity: activity.to_value(),
        });
        assert_eq!(panel.view.coins, 60);
        assert_eq!(
            panel
                .view
                .interest_activity
                .as_ref()
                .map(|activity| activity.interest_key.as_str()),
            Some(INTERESTS[0].key)
        );
        assert_eq!(
            panel.view.interest_activity.as_ref().unwrap().ends_at,
            5_000
        );
    }

    #[test]
    fn offline_change_applies_interest_counts_and_clears_activity() {
        let activity = InterestActivity::start(&INTERESTS[0], 1_000, 4);
        let mut panel = PiggyPanel::new();
        panel.view.interest_activity = Some(activity);
        panel.apply_change(PendingChange::Offline {
            coins: 60,
            happiness: 53,
            satiety: 46,
            cleanliness: 70,
            lessons: serde_json::json!({}),
            pig_interests: serde_json::json!({"photography": 5}),
            auto_fish: false,
            auto_fish_at: 0,
            auto_fish_every: 0,
            fish_list: serde_json::json!([]),
            intel: 9,
            charm: 6,
            strong: 1,
            souvenirs: serde_json::json!([]),
            dex: serde_json::json!({}),
            activity: None,
        });
        assert!(panel.view.interest_activity.is_none());
        assert_eq!(panel.view.pig_interests["photography"], 5);
        assert_eq!(panel.view.charm, 6);
    }

    #[test]
    fn interest_gates_cover_coins_hunger_and_active() {
        assert_eq!(interest_block_reason(100, 40, 50, 4, false), None);
        assert_eq!(
            interest_block_reason(10, 40, 50, 4, false),
            Some("金币不足")
        );
        assert_eq!(interest_block_reason(100, 40, 10, 4, false), Some("太饿了"));
        assert_eq!(interest_block_reason(100, 40, 50, 4, true), Some("学习中"));
    }

    #[test]
    fn study_gates_cover_coins_hunger_and_health() {
        assert_eq!(study_block_reason(100, 60, 50, 4, false, false), None);
        assert_eq!(
            study_block_reason(10, 60, 50, 4, false, false),
            Some("金币不足")
        );
        assert_eq!(
            study_block_reason(100, 60, 10, 4, false, false),
            Some("太饿了")
        );
        assert_eq!(
            study_block_reason(100, 60, 50, 1, false, false),
            Some("健康太弱")
        );
        assert_eq!(
            study_block_reason(100, 60, 50, 4, false, true),
            Some("上课中")
        );
    }

    #[test]
    fn study_start_applies_tuition_and_activity() {
        let activity = StudyActivity::start(&SUBJECTS[0], stage_for_next_lesson(20), 1_000, 4);
        let mut panel = PiggyPanel::new();
        panel.view.coins = 100;
        panel.apply_change(PendingChange::StudyStart {
            coins: 90,
            activity: activity.to_value(),
        });
        assert_eq!(panel.view.coins, 90);
        assert_eq!(
            panel
                .view
                .study_activity
                .as_ref()
                .map(|activity| activity.subject_key.as_str()),
            Some("chinese")
        );
        assert_eq!(panel.view.study_activity.as_ref().unwrap().ends_at, 5_000);
    }

    #[test]
    fn offline_change_clears_study_activity_and_applies_gains() {
        let activity = StudyActivity::start(&SUBJECTS[0], stage_for_next_lesson(20), 1_000, 4);
        let mut panel = PiggyPanel::new();
        panel.view.study_activity = Some(activity);
        panel.apply_change(PendingChange::Offline {
            coins: 90,
            happiness: 49,
            satiety: 45,
            cleanliness: 70,
            lessons: serde_json::json!({"chinese": 21}),
            pig_interests: serde_json::json!({}),
            auto_fish: false,
            auto_fish_at: 0,
            auto_fish_every: 0,
            fish_list: serde_json::json!([]),
            intel: 6,
            charm: 3,
            strong: 1,
            souvenirs: serde_json::json!([]),
            dex: serde_json::json!({}),
            activity: None,
        });
        assert!(panel.view.study_activity.is_none());
        assert_eq!(panel.view.lessons["chinese"], 21);
        assert_eq!(panel.view.intel, 6);
    }

    #[test]
    fn skin_selection_writes_the_native_skin() {
        let mut save = piggy_core::save::import_legacy(
            r#"{"version":15,"name":"团子","skin":"mint"}"#.as_bytes(),
        )
        .unwrap();
        set_skin_in_save(&mut save, "chef");
        assert_eq!(save.pig["skin"], "chef");

        let mut panel = PiggyPanel::new();
        panel.apply_change(PendingChange::Skin("default".to_string()));
        assert_eq!(panel.view.current_skin, "default");
        assert_eq!(panel.view.skin_emoji(), "🐖");
    }

    #[test]
    fn skin_unlock_uses_dex_and_custom_entries() {
        let mut panel = PiggyPanel::new();
        panel.view.dex = serde_json::json!({"skins": {}});
        assert!(panel.skin_unlocked("default"));
        assert!(panel.skin_unlocked("mint"));
        assert!(!panel.skin_unlocked("astronaut"));
        panel.view.dex = serde_json::json!({"skins": {"astronaut": {"count": 1}}});
        assert!(panel.skin_unlocked("astronaut"));
        panel.view.custom_skins.push(CustomSkin {
            key: "custom-test".to_string(),
            label: "测试".to_string(),
            emoji: "🧪".to_string(),
            description: String::new(),
            author: "测试".to_string(),
        });
        assert!(panel.skin_unlocked("custom-test"));
    }

    #[cfg(unix)]
    #[test]
    fn skin_write_failure_keeps_a_retry_candidate() {
        use std::os::unix::fs::PermissionsExt;

        let root = std::env::temp_dir().join(format!("piggy-skin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let store = SaveStore::new(&root);
        let mut original = NativeSave::empty();
        original.pig = serde_json::json!({"skin": "mint"});
        store.write_native(&original).unwrap();

        let mut panel = PiggyPanel::new();
        panel.save = Some(original.clone());
        panel.store = Some(store);
        panel.view.current_skin = "mint".to_string();
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o555)).unwrap();
        let mut candidate = original;
        set_skin_in_save(&mut candidate, "default");
        let result = panel.save_change(candidate, PendingChange::Skin("default".to_string()));
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o755)).unwrap();

        assert!(result.is_err());
        assert!(panel.retry_save.is_some());
        assert_eq!(panel.view.current_skin, "mint");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn pomodoro_reward_adds_coins_and_clamps_happiness() {
        assert_eq!(pomodoro_reward(100, 50), (108, 56));
        assert_eq!(pomodoro_reward(0, 98), (8, 100));
    }

    #[test]
    fn pomodoro_durations_default_and_test_override() {
        assert_eq!(pomodoro_work_seconds_with(15, None), 900);
        assert_eq!(pomodoro_work_seconds_with(25, None), 1500);
        assert_eq!(pomodoro_work_seconds_with(25, Some(90)), 90);
        assert_eq!(pomodoro_work_seconds_with(25, Some(0)), 1500);
        assert_eq!(pomodoro_break_seconds_with(None), 300);
        assert_eq!(pomodoro_break_seconds_with(Some(30)), 30);
        assert_eq!(pomodoro_break_seconds_with(Some(0)), 300);
        assert_eq!(POMODORO_BREAK_MINUTES, 5);
    }

    #[test]
    fn pomodoro_state_restores_done_and_rest_from_save() {
        let now = 1_800_000_000_000;
        let today = current_day_key(now);
        let mut save = NativeSave::empty();
        save.pig = serde_json::json!({
            "pomodoroDone": 2,
            "pomodoroDay": today,
            "pomodoroRestEndsAtMs": now + 45_000,
            "pomodoroRestRemainingSecs": 60,
        });
        let state = pomodoro_from_save(Some(&save), now);
        assert_eq!(state.done_today, 2);
        let left = state
            .break_ends_at
            .expect("rest should resume")
            .saturating_duration_since(Instant::now())
            .as_secs();
        assert!((44..=46).contains(&left), "rest left={left}");
        assert_eq!(state.break_ends_at_ms, Some(now + 45_000));
    }

    #[test]
    fn pomodoro_state_resets_done_on_new_day() {
        let now = 1_800_000_000_000;
        let mut save = NativeSave::empty();
        save.pig = serde_json::json!({
            "pomodoroDone": 3,
            "pomodoroDay": "2000-01-01",
        });
        let state = pomodoro_from_save(Some(&save), now);
        assert_eq!(state.done_today, 0);
        assert!(state.break_ends_at.is_none());
    }

    #[test]
    fn pomodoro_rest_without_end_uses_remaining_seconds() {
        let now = 1_800_000_000_000;
        let mut save = NativeSave::empty();
        save.pig = serde_json::json!({
            "pomodoroDay": current_day_key(now),
            "pomodoroRestRemainingSecs": 30,
        });
        let state = pomodoro_from_save(Some(&save), now);
        let left = state
            .break_ends_at
            .expect("rest should resume")
            .saturating_duration_since(Instant::now())
            .as_secs();
        assert!((29..=31).contains(&left), "rest left={left}");
    }

    #[test]
    fn pomodoro_finished_rest_is_not_revived() {
        let now = 1_800_000_000_000;
        let mut save = NativeSave::empty();
        save.pig = serde_json::json!({
            "pomodoroDay": current_day_key(now),
            "pomodoroRestEndsAtMs": now - 1_000,
            "pomodoroRestRemainingSecs": 60,
        });
        let state = pomodoro_from_save(Some(&save), now);
        assert!(state.break_ends_at.is_none());
    }

    #[test]
    fn pomodoro_settlement_is_idempotent() {
        let mut state = PomodoroState::default();
        assert!(state.mark_settled());
        assert!(!state.mark_settled());
        assert_eq!(state.done_today, 1);
    }

    #[cfg(unix)]
    #[test]
    fn pomodoro_write_failure_keeps_a_retry_candidate() {
        use std::os::unix::fs::PermissionsExt;

        let root = std::env::temp_dir().join(format!("piggy-pomo-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let store = SaveStore::new(&root);
        let mut original = NativeSave::empty();
        original.owner = serde_json::json!({"coins": 10});
        original.pig = serde_json::json!({"happiness": 50});
        store.write_native(&original).unwrap();

        let mut panel = PiggyPanel::new();
        panel.save = Some(original.clone());
        panel.store = Some(store);
        panel.view.coins = 10;
        panel.view.happiness = 50;

        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o555)).unwrap();
        let mut candidate = original;
        candidate.owner = serde_json::json!({"coins": 18});
        candidate.pig = serde_json::json!({"happiness": 56});
        let result = panel.save_change(
            candidate,
            PendingChange::Pomodoro {
                coins: 18,
                happiness: 56,
            },
        );
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o755)).unwrap();

        assert!(result.is_err());
        assert!(panel.retry_save.is_some());
        assert_eq!(panel.view.coins, 10);
        assert_eq!(panel.view.happiness, 50);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn pomodoro_clock_formats_minutes_and_seconds() {
        assert_eq!(clock_text(0), "00:00");
        assert_eq!(clock_text(65), "01:05");
        assert_eq!(clock_text(25 * 60), "25:00");
    }

    #[test]
    fn pending_changes_apply_to_the_view() {
        let mut panel = PiggyPanel::new();
        panel.apply_change(PendingChange::Pet(88));
        assert_eq!(panel.view.happiness, 88);
        panel.apply_change(PendingChange::TimeScale(30));
        assert_eq!(panel.view.time_scale, 30);
        panel.apply_change(PendingChange::OfflineFeed(false));
        assert!(!panel.view.offline_feed);
        panel.apply_change(PendingChange::Sound(true));
        assert!(panel.view.sound_on);
        panel.apply_change(PendingChange::PanelScale(110));
        assert_eq!(panel.view.panel_scale, 110);
        panel.apply_change(PendingChange::BubbleScale(120));
        assert_eq!(panel.view.bubble_scale, 120);
        panel.apply_change(PendingChange::SceneScale(130));
        assert_eq!(panel.view.scene_scale, 130);
        panel.apply_change(PendingChange::FishBagCap(50));
        assert_eq!(panel.view.fish_bag_cap, 50);
        panel.apply_change(PendingChange::Quiet(true));
        assert!(panel.view.quiet);
        panel.apply_change(PendingChange::Card {
            field: CardField::Name,
            text: "momo".to_string(),
        });
        assert_eq!(panel.view.name, "momo");
    }

    #[test]
    fn extension_helpers_update_save_and_removed_list() {
        let mut save = piggy_core::save::import_legacy(
            r#"{"version":15,"name":"团子","extensions":{"pomodoro":true,"fishing":true},"extensionsRemoved":[]}"#.as_bytes(),
        )
        .unwrap();
        set_extension_enabled_in_save(&mut save, "pomodoro", false);
        set_extension_installed_in_save(&mut save, "fishing", false);
        assert_eq!(save.owner["extensions"]["pomodoro"], false);
        assert_eq!(save.owner["extensionsRemoved"][0], "fishing");
        set_extension_installed_in_save(&mut save, "fishing", true);
        assert_eq!(save.owner["extensionsRemoved"].as_array().unwrap().len(), 0);
        assert_eq!(save.owner["extensions"]["fishing"], true);
    }

    #[test]
    fn extensions_pending_change_updates_the_view() {
        let mut panel = PiggyPanel::new();
        panel.apply_change(PendingChange::Extensions {
            values: serde_json::json!({"pomodoro": false, "fishing": true}),
            removed: vec!["fishing".to_string()],
        });
        assert_eq!(panel.view.extensions["pomodoro"], false);
        assert_eq!(panel.view.extensions["fishing"], true);
        assert_eq!(panel.view.extensions_removed, vec!["fishing".to_string()]);
    }

    #[test]
    fn settings_update_the_native_pig_fields() {
        let mut save = piggy_core::save::import_legacy(
            r#"{"version":15,"name":"团子","timeScale":1,"isOfflineFeedEnabled":true}"#.as_bytes(),
        )
        .unwrap();
        update_time_scale_field(&mut save, 30);
        update_offline_feed_field(&mut save, false);
        update_sound_field(&mut save, true);
        update_panel_scale_field(&mut save, 110);
        update_bubble_scale_field(&mut save, 120);
        update_scene_scale_field(&mut save, 130);
        update_fish_bag_cap_field(&mut save, 50);
        update_quiet_field(&mut save, true);
        assert_eq!(save.pig["timeScale"], 30.0);
        assert_eq!(save.pig["isOfflineFeedEnabled"], false);
        assert_eq!(save.pig["soundOn"], true);
        assert_eq!(save.pig["panelScale"], 110);
        assert_eq!(save.pig["bubbleScale"], 120);
        assert_eq!(save.pig["sceneScale"], 130);
        assert_eq!(save.pig["fishBagCap"], 50);
        assert_eq!(save.pig["quiet"], true);
    }

    #[test]
    fn card_edits_update_the_native_pig_object() {
        let mut save = piggy_core::save::import_legacy(
            r#"{"version":15,"name":"团子","catchphrase":"嘿嘿","motto":"旧签名"}"#.as_bytes(),
        )
        .unwrap();
        update_card_field(&mut save, CardField::Name, "momo");
        update_card_field(&mut save, CardField::Catchphrase, "yay");
        update_card_field(&mut save, CardField::Motto, "新签名");
        assert_eq!(save.pig["name"], "momo");
        assert_eq!(save.pig["catchphrase"], "yay");
        assert_eq!(save.pig["motto"], "新签名");
    }

    #[test]
    fn card_field_limits_match_the_old_profile() {
        assert_eq!(CardField::Name.max_chars(), 5);
        assert_eq!(CardField::Catchphrase.max_chars(), 6);
        assert_eq!(CardField::Motto.max_chars(), 24);
    }

    #[test]
    fn using_food_updates_stats_and_consumes_inventory() {
        let mut panel = PiggyPanel::new();
        panel.view.satiety = 50;
        panel.view.happiness = 10;
        panel.view.inventory = vec![("apple".to_string(), 2)];
        let message = panel.use_bag_item("apple");
        assert_eq!(panel.view.satiety, 72);
        assert_eq!(panel.view.happiness, 13);
        assert_eq!(panel.view.inventory, vec![("apple".to_string(), 1)]);
        assert!(message.contains("饱食 +22"));
        panel.use_bag_item("apple");
        assert!(panel.view.inventory.is_empty());

        panel.view.inventory = vec![("ball".to_string(), 1)];
        panel.use_bag_item("ball");
        assert_eq!(panel.view.inventory, vec![("ball".to_string(), 1)]);
    }

    #[test]
    fn bag_quantity_stepping_clamps_to_inventory() {
        let mut panel = PiggyPanel::new();
        panel.view.inventory = vec![("apple".to_string(), 5)];
        panel.bag_confirm = Some("apple".to_string());
        panel.bag_confirm_qty = 1;
        panel.adjust_bag_confirm_qty(100);
        assert_eq!(panel.bag_confirm_qty, 5);
        panel.adjust_bag_confirm_qty(-100);
        assert_eq!(panel.bag_confirm_qty, 1);
        panel.bag_confirm = None;
        panel.adjust_bag_confirm_qty(1);
        assert_eq!(panel.bag_confirm_qty, 1);
    }

    #[test]
    fn bag_batch_use_clamps_inventory_and_effects() {
        let mut panel = PiggyPanel::new();
        panel.view.inventory = vec![("apple".to_string(), 3)];
        panel.view.satiety = 10;
        panel.view.happiness = 10;
        let message = panel.use_bag_items("apple", 5);
        assert!(message.contains("×3"));
        assert_eq!(panel.view.satiety, 76);
        assert_eq!(panel.view.happiness, 19);
        assert!(panel.view.inventory.iter().all(|(key, _)| key != "apple"));
    }

    #[test]
    fn fish_undo_stack_round_trips_and_prunes_expired() {
        let dir = std::env::temp_dir().join(format!("piggy-undo-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("undo.json");
        let now = now_ms();
        let snapshot = NativeSave::empty();
        let stack = vec![
            FishSaleUndo {
                snapshot: snapshot.clone(),
                at: now - 40_000,
                count: 1,
                coins: 2,
            },
            FishSaleUndo {
                snapshot,
                at: now - 1_000,
                count: 2,
                coins: 4,
            },
        ];
        write_fish_undo_stack(&path, &stack).unwrap();
        let loaded = read_fish_undo_stack(&path, now);
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].count, 2);
        assert_eq!(loaded[0].coins, 4);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn fish_over_cap_detects_reduced_capacity() {
        assert!(fish_over_cap(30, 20));
        assert!(!fish_over_cap(20, 20));
        assert!(!fish_over_cap(10, 20));
    }

    #[test]
    fn fish_undo_window_is_30_seconds() {
        assert!(fish_undo_available(1_000, 31_000));
        assert!(!fish_undo_available(1_000, 31_001));
    }

    #[test]
    fn fishing_confirm_adds_height() {
        let mut panel = PiggyPanel::new();
        panel.route = Route::App(AppKey::Fishing);
        let normal = panel.height_for();
        panel.fish_sell_confirm = Some(vec![0, 1]);
        assert_eq!(panel.height_for(), normal + FISH_CONFIRM_HEIGHT);
    }

    #[test]
    fn bag_confirmation_adds_height() {
        let mut panel = PiggyPanel::new();
        panel.route = Route::App(AppKey::Bag);
        panel.bag_shelf = BagShelf::Food;
        let normal = panel.height_for();
        panel.bag_confirm = Some("apple".to_string());
        assert_eq!(panel.height_for(), normal + BAG_CONFIRM_HEIGHT);
    }

    #[test]
    fn bag_shelves_cover_the_four_catalog_kinds() {
        let kinds: Vec<_> = BagShelf::ALL.iter().map(|shelf| shelf.kind()).collect();
        assert_eq!(kinds.len(), 4);
        assert!(kinds.contains(&ItemKind::Food));
        assert!(kinds.contains(&ItemKind::Bath));
        assert!(kinds.contains(&ItemKind::Toy));
        assert!(kinds.contains(&ItemKind::Bait));
    }

    #[test]
    fn scene_events_follow_committed_actions() {
        let panel = PiggyPanel::new();
        assert_eq!(
            scene_event_kind(&PendingChange::Pet(80), &panel.view),
            Some("petted")
        );
        let bag = PendingChange::Bag {
            satiety: panel.view.satiety.saturating_add(1),
            happiness: panel.view.happiness,
            cleanliness: panel.view.cleanliness,
            inventory: Vec::new(),
        };
        assert_eq!(scene_event_kind(&bag, &panel.view), Some("fed"));
        let bath = PendingChange::Bag {
            satiety: panel.view.satiety,
            happiness: panel.view.happiness,
            cleanliness: panel.view.cleanliness.saturating_add(1),
            inventory: Vec::new(),
        };
        assert_eq!(scene_event_kind(&bath, &panel.view), Some("bathed"));
        assert_eq!(
            scene_event_kind(&PendingChange::Skin("sakura".to_string()), &panel.view),
            Some("dressed")
        );
    }

    #[test]
    fn panel_action_cooldown_blocks_rapid_pings() {
        assert!(action_allowed(0, 1_000, 800));
        assert!(!action_allowed(1_000, 1_500, 800));
        assert!(!action_allowed(1_000, 1_799, 800));
        assert!(action_allowed(1_000, 1_800, 800));
        assert!(!action_allowed(1_000, 900, 800));
        assert!(action_allowed(1_000, 1_100, 0));
    }

    #[test]
    fn scene_ping_sequence_is_read_from_json() {
        let root = std::env::temp_dir().join(format!(
            "piggy-ping-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("piggy.scene-ping.json");
        std::fs::write(
            &path,
            r#"{"seq":42,"kind":"feed","ts":42,"nonce":"n","sig":"abc"}"#,
        )
        .unwrap();
        assert_eq!(
            read_ping_from(&path),
            Some((
                42,
                "feed".to_string(),
                42,
                "n".to_string(),
                "abc".to_string()
            ))
        );
        std::fs::write(&path, r#"{"seq":43}"#).unwrap();
        assert_eq!(read_ping_from(&path), None);
        std::fs::write(&path, "not json").unwrap();
        assert_eq!(read_ping_from(&path), None);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn coin_history_buckets_switch_day_week_month() {
        let now = 1_700_000_000_000i64;
        let day = 86_400_000i64;
        let mut save = piggy_core::save::NativeSave::empty();
        save.owner = serde_json::json!({
            "coins": 0,
            "stats": {"coinHistory": [
                {"at": now, "delta": 100},
                {"at": now, "delta": -20},
                {"at": now - 8 * day, "delta": 200},
                {"at": now - 40 * day, "delta": 300},
                {"at": now - 100 * day, "delta": 400}
            ]}
        });
        let daily = coin_history_buckets(&Some(save.clone()), StatsRange::Day, now);
        assert_eq!(daily.len(), 7);
        assert_eq!(daily.iter().map(|(_, i, _)| i).sum::<i64>(), 100);
        assert_eq!(daily.iter().map(|(_, _, e)| e).sum::<i64>(), 20);

        let weekly = coin_history_buckets(&Some(save.clone()), StatsRange::Week, now);
        assert_eq!(weekly.len(), 8);
        assert_eq!(weekly.iter().map(|(_, i, _)| i).sum::<i64>(), 600);

        let monthly = coin_history_buckets(&Some(save.clone()), StatsRange::Month, now);
        assert_eq!(monthly.len(), 6);
        assert_eq!(monthly.iter().map(|(_, i, _)| i).sum::<i64>(), 1000);
    }

    #[test]
    fn coin_stats_record_income_and_expense() {
        let mut previous = piggy_core::save::NativeSave::empty();
        previous.owner = serde_json::json!({"coins": 100, "stats": {"coinsEarned": 50}});
        let mut spent = previous.clone();
        spent.owner["coins"] = serde_json::json!(80);
        record_coin_stats(&mut spent, &Some(previous.clone()), 100, 111);
        assert_eq!(spent.owner["stats"]["coinIncome"], 50);
        assert_eq!(spent.owner["stats"]["coinExpense"], 20);

        let mut earned = previous;
        earned.owner["coins"] = serde_json::json!(130);
        record_coin_stats(&mut earned, &Some(spent.clone()), 80, 222);
        assert_eq!(earned.owner["stats"]["coinIncome"], 100);
        assert_eq!(earned.owner["stats"]["coinExpense"], 20);
        assert_eq!(earned.owner["stats"]["coinHistory"][0]["delta"], -20);
        assert_eq!(earned.owner["stats"]["coinHistory"][1]["delta"], 50);
    }

    #[test]
    fn update_retry_state_round_trips() {
        let root = std::env::temp_dir().join(format!("piggy-retry-state-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let state = UpdateRetryState {
            failed_version: "0.1.3".to_string(),
            attempts: 2,
            next_at: 1234,
            status: "等待后台重试".to_string(),
        };
        write_update_json(&retry_state_path(&root), &state).unwrap();
        assert_eq!(read_update_retry_state(&root).unwrap(), state);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn if_range_prefers_etag_then_last_modified() {
        let mut meta = PartMeta {
            version: "0.1.1".to_string(),
            size: 10,
            etag: Some("\"abc\"".to_string()),
            last_modified: Some("Wed, 01 Jan 2026 00:00:00 GMT".to_string()),
            updated_at: 0,
        };
        assert_eq!(if_range_value(&meta), Some("\"abc\""));
        meta.etag = None;
        assert_eq!(if_range_value(&meta), Some("Wed, 01 Jan 2026 00:00:00 GMT"));
        meta.last_modified = None;
        assert_eq!(if_range_value(&meta), None);
    }

    #[test]
    fn part_validators_detect_changed_server_file() {
        let meta = PartMeta {
            version: "0.1.1".to_string(),
            size: 10,
            etag: Some("\"abc\"".to_string()),
            last_modified: Some("Wed, 01 Jan 2026 00:00:00 GMT".to_string()),
            updated_at: 0,
        };
        assert!(part_validators_match(&meta, Some("\"abc\""), None));
        assert!(!part_validators_match(&meta, Some("\"def\""), None));
        assert!(!part_validators_match(&meta, None, None));
        let mut fallback = meta.clone();
        fallback.etag = None;
        assert!(part_validators_match(
            &fallback,
            None,
            Some("Wed, 01 Jan 2026 00:00:00 GMT")
        ));
        let mut none = meta;
        none.etag = None;
        none.last_modified = None;
        assert!(!part_validators_match(&none, None, None));
    }

    #[test]
    fn download_progress_text_reports_percent_and_megabytes() {
        let text = download_progress_text("0.1.1", 20_000_000, 40_000_000);
        assert!(text.contains("50%"));
        assert!(text.contains("20.0/40.0 MB"));
        assert!(download_progress_text("0.1.1", 0, 0).contains("0%"));
    }

    #[test]
    fn update_failure_count_round_trips() {
        let root = std::env::temp_dir().join(format!("piggy-update-fail-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        write_update_failure(&root, 2, "0.1.1", "SHA-256 校验失败").unwrap();
        assert_eq!(read_update_failures(&root), Some(2));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn update_retry_backoff_grows_and_caps() {
        assert_eq!(retry_delay_ms(1_000, 0), 1_000);
        assert_eq!(retry_delay_ms(1_000, 1), 2_000);
        assert_eq!(retry_delay_ms(1_000, 4), 16_000);
        assert_eq!(retry_delay_ms(1_000, 10), 600_000);
        assert_eq!(retry_delay_ms(1_000, 100), 600_000);
        assert_eq!(retry_delay_ms(1, 0), 500);
    }

    #[test]
    fn onboarding_field_sets_marker_name_and_skin() {
        let mut save = NativeSave::empty();
        save.pig = serde_json::json!({"name": "旧", "skin": "default"});
        update_onboarding_field(&mut save, "Momo", "mint");
        assert_eq!(save.pig["name"], "Momo");
        assert_eq!(save.pig["skin"], "mint");
        assert_eq!(save.pig["onboardingDone"], true);
        assert!(save.pig.get("onboardingStep").is_none());
        let view = PanelView::from_native(&save);
        assert!(view.onboarding_done);
        assert_eq!(view.name, "Momo");
        assert_eq!(view.current_skin, "mint");
    }

    #[test]
    fn onboarding_progress_reads_step_name_and_skin() {
        let mut save = NativeSave::empty();
        save.pig = serde_json::json!({
            "name": "旧",
            "skin": "default",
            "onboardingDone": false,
            "onboardingStep": 2,
            "onboardingName": "Momo",
            "onboardingSkin": "mint"
        });
        let view = PanelView::from_native(&save);
        let (step, name, skin) = onboarding_progress(Some(&save), &view);
        assert_eq!(step, 2);
        assert_eq!(name, "Momo");
        assert_eq!(skin, "mint");
    }

    #[test]
    fn startup_save_creates_first_run_native() {
        let root = std::env::temp_dir().join(format!(
            "piggy-first-run-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let store = SaveStore::new(&root);
        let (save, notice) = load_startup_save(Some(&store), true, 1_700_000_000_000);
        let save = save.unwrap();
        assert_eq!(save.owner["coins"], 500);
        assert_eq!(save.owner["inventory"]["apple"], 3);
        assert!(notice.unwrap().contains("已创建新存档"));
        assert!(store.native_path().exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn startup_save_imports_legacy_and_preserves_source() {
        let root = std::env::temp_dir().join(format!(
            "piggy-legacy-import-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let legacy = r#"{"version":15,"name":"旧档猪猪","coins":321}"#.as_bytes();
        std::fs::write(root.join("state.json"), legacy).unwrap();
        let store = SaveStore::new(&root);
        let (save, notice) = load_startup_save(Some(&store), true, 1_700_000_000_000);
        assert!(save.is_some());
        assert!(notice.unwrap().contains("已从旧版"));
        assert_eq!(std::fs::read(root.join("state.json")).unwrap(), legacy);
        assert!(store.native_path().exists());
        let (roundtrip, notice) = load_startup_save(Some(&store), false, 1_700_000_000_001);
        assert!(roundtrip.is_some());
        assert!(notice.is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn startup_save_recovers_corrupt_native_from_backup() {
        let root = std::env::temp_dir().join(format!(
            "piggy-recover-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let store = SaveStore::new(&root);
        let mut save = NativeSave::empty();
        save.pig = serde_json::json!({"name": "备份猪", "satiety": 70});
        save.owner = serde_json::json!({"coins": 222});
        std::fs::create_dir_all(store.backup_dir()).unwrap();
        std::fs::write(
            store.backup_dir().join("piggy.save-v1-1000.json"),
            serde_json::to_vec(&save).unwrap(),
        )
        .unwrap();
        std::fs::write(store.native_path(), b"{broken").unwrap();

        let (loaded, notice) = load_startup_save(Some(&store), true, 2_000);
        let loaded = loaded.unwrap();
        assert_eq!(loaded.pig["name"], "备份猪");
        assert!(notice.unwrap().contains("已从备份恢复"));
        assert_eq!(store.read_native().unwrap().unwrap().owner["coins"], 222);
        let corrupt = std::fs::read_dir(store.backup_dir())
            .unwrap()
            .filter_map(|entry| entry.ok())
            .any(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("piggy.save-corrupt")
            });
        assert!(corrupt);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn startup_save_keeps_legacy_when_import_fails() {
        let root = std::env::temp_dir().join(format!(
            "piggy-legacy-fail-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("state.json"), b"not json").unwrap();
        let store = SaveStore::new(&root);
        let (save, notice) = load_startup_save(Some(&store), true, 1_700_000_000_000);
        assert!(save.is_none());
        assert!(notice.unwrap().contains("旧档导入失败"));
        assert!(!store.native_path().exists());
        assert_eq!(std::fs::read(root.join("state.json")).unwrap(), b"not json");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn window_position_round_trips_through_the_save() {
        let mut save = piggy_core::save::NativeSave::empty();
        save.pig = serde_json::json!({"name": "团子"});
        update_window_position_field(&mut save, 350, 180);
        let root = std::env::temp_dir().join(format!(
            "piggy-window-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("piggy.save.json");
        std::fs::write(&path, serde_json::to_vec(&save).unwrap()).unwrap();
        assert_eq!(read_window_position(&path), Some((350.0, 180.0)));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn diagnostics_report_contains_schema_and_version() {
        let root = std::env::temp_dir().join(format!(
            "piggy-diag-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let save = piggy_core::save::NativeSave::empty();
        let path = write_diagnostics(&root, Some(&save), 3, Some("已是最新")).unwrap();
        let report: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(report["version"], piggy_core::VERSION);
        assert_eq!(report["save_schema"], save.schema_version);
        assert_eq!(report["backups"], 3);
        assert_eq!(report["update_status"], "已是最新");
        assert!(report.get("pig").is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn status_hints_follow_thresholds() {
        let mut panel = PiggyPanel::new();
        panel.view.satiety = 20;
        panel.view.happiness = 10;
        panel.view.cleanliness = 40;
        panel.view.health = 5;
        panel.view.max_health = 5;
        assert_eq!(panel.status_hints().len(), 2);
        panel.view.satiety = 80;
        panel.view.happiness = 80;
        assert!(panel.status_hints().is_empty());
    }

    #[test]
    fn status_history_samples_are_throttled_and_bucketed() {
        let mut save = piggy_core::save::NativeSave::empty();
        save.pig = serde_json::json!({"satiety": 60, "happiness": 70, "cleanliness": 80});
        record_status_sample(&mut save, 1_000_000);
        record_status_sample(&mut save, 1_000_000 + 60_000);
        assert_eq!(
            save.owner["stats"]["statusHistory"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        save.pig["satiety"] = serde_json::json!(40);
        record_status_sample(&mut save, 1_000_000 + 2 * 60_000);
        assert_eq!(
            save.owner["stats"]["statusHistory"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        let history = status_history_hourly(&Some(save), 1_000_000 + 2 * 60_000).unwrap();
        assert_eq!(history.len(), 24);
        assert_eq!(history[23], [40, 70, 80]);
    }

    #[test]
    fn offline_decay_text_summarizes_elapsed_and_loss() {
        let report = OfflineReport {
            elapsed_ms: 90 * 60_000,
            satiety_lost: 7,
            happiness_lost: 3,
            ..Default::default()
        };
        let text = offline_decay_text(&report).unwrap();
        assert!(text.contains("1h30m"));
        assert!(text.contains("饱食 -7"));
    }

    #[test]
    fn status_height_grows_only_when_a_notice_is_shown() {
        let mut panel = PiggyPanel::new();
        panel.route = Route::App(AppKey::Status);
        assert_eq!(panel.height_for(), STATUS_HEIGHT + 70.);
        panel.view.quiet = true;
        assert_eq!(panel.height_for(), STATUS_HEIGHT);
        panel.notice = Some("x".to_string());
        assert_eq!(panel.height_for(), STATUS_HEIGHT + NOTICE_HEIGHT);
    }
}
