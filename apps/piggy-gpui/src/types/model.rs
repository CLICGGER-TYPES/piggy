use crate::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum BagShelf {
    Overview,
    Food,
    Bath,
    Toy,
    Bait,
    Medicine,
    Promotion,
    Diary,
    Souvenir,
    Fish,
    Wallet,
}

impl BagShelf {
    pub(crate) const ALL: [Self; 9] = [
        Self::Food,
        Self::Bath,
        Self::Toy,
        Self::Bait,
        Self::Medicine,
        Self::Promotion,
        Self::Diary,
        Self::Souvenir,
        Self::Fish,
    ];

    pub(crate) fn shop_shelf(self) -> Option<ShopShelf> {
        match self {
            Self::Food => Some(ShopShelf::Food),
            Self::Bath => Some(ShopShelf::Bath),
            Self::Toy => Some(ShopShelf::Toy),
            Self::Bait => Some(ShopShelf::Bait),
            Self::Medicine => Some(ShopShelf::Medicine),
            Self::Promotion => Some(ShopShelf::Promotion),
            _ => None,
        }
    }

    pub(crate) fn kind(self) -> Option<ItemKind> {
        self.shop_shelf().map(ShopShelf::kind)
    }

    pub(crate) fn contains(self, kind: ItemKind) -> bool {
        self.kind() == Some(piggy_core::items::shelf_of(kind))
    }

    pub(crate) fn shows_stats(self) -> bool {
        matches!(self, Self::Food | Self::Bath | Self::Toy | Self::Medicine)
    }

    fn presentation(self) -> (&'static str, &'static str, TileColor) {
        match self {
            Self::Overview => ("🎒", "背包", TileColor::Teal),
            Self::Diary => ("📔", "日记", TileColor::Brown),
            Self::Souvenir => ("🎁", "纪念品", TileColor::Blue),
            Self::Fish => ("🐟", "鱼篓", TileColor::Teal),
            Self::Wallet => ("👛", "钱包", TileColor::Yellow),
            _ => {
                let shelf = self.shop_shelf().expect("consumable");
                (shelf.emoji(), shelf.label(), shelf.color())
            }
        }
    }

    pub(crate) fn emoji(self) -> &'static str {
        self.presentation().0
    }
    pub(crate) fn label(self) -> &'static str {
        self.presentation().1
    }
    pub(crate) fn color(self) -> TileColor {
        self.presentation().2
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CardField {
    Name,
    Catchphrase,
    Motto,
}

impl CardField {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Name => "名字",
            Self::Catchphrase => "口头禅",
            Self::Motto => "签名",
        }
    }

    pub(crate) fn max_chars(self) -> usize {
        match self {
            Self::Name => 5,
            Self::Catchphrase => 6,
            Self::Motto => 24,
        }
    }

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Catchphrase => "catchphrase",
            Self::Motto => "motto",
        }
    }
}

pub(crate) struct CardEdit {
    pub(crate) field: CardField,
    pub(crate) input: Entity<TextField>,
}

#[allow(clippy::large_enum_variant)]
pub(crate) enum PendingChange {
    Card {
        field: CardField,
        text: String,
    },
    TimeScale(u8),
    Extension {
        key: &'static str,
        on: bool,
        view: PanelView,
    },
    DevLifecycle {
        view: PanelView,
        reset_resident: bool,
        offline: Option<OfflineReport>,
    },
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
    Avatar {
        kind: String,
        value: String,
    },
    Bag {
        item: &'static piggy_core::items::Item,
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
    #[allow(dead_code)]
    Extensions {
        values: Value,
        removed: Vec<String>,
    },
    Pomodoro {
        coins: i64,
        happiness: u8,
    },
    PomodoroClock,
    Skin(String),
    View(PanelView),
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
        food: Option<String>,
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

pub(crate) struct PendingSave {
    pub(crate) candidate: NativeSave,
    pub(crate) change: PendingChange,
}

pub(crate) struct PomodoroState {
    pub(crate) active: bool,
    pub(crate) minutes: u32,
    pub(crate) ends_at: Option<Instant>,
    pub(crate) ends_at_ms: Option<i64>,
    pub(crate) paused: Option<Duration>,
    pub(crate) work_expired: bool,
    pub(crate) done_today: u32,
    pub(crate) generation: u64,
    pub(crate) settled: bool,
    pub(crate) break_ends_at: Option<Instant>,
    pub(crate) break_ends_at_ms: Option<i64>,
    pub(crate) day: String,
}

impl Default for PomodoroState {
    fn default() -> Self {
        Self {
            active: false,
            minutes: 25,
            ends_at: None,
            ends_at_ms: None,
            paused: None,
            work_expired: false,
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
    pub(crate) fn seconds_left(&self) -> u64 {
        self.paused
            .or_else(|| {
                self.ends_at
                    .map(|end| end.saturating_duration_since(Instant::now()))
            })
            .unwrap_or_default()
            .as_millis()
            .div_ceil(1000) as u64
    }

    /// Count a finished pomodoro exactly once. Returns false on repeat calls.
    pub(crate) fn mark_settled(&mut self) -> bool {
        if self.settled {
            return false;
        }
        self.settled = true;
        self.done_today += 1;
        true
    }
}

pub(crate) struct FrameBench {
    pub(crate) path: std::path::PathBuf,
    pub(crate) started: Instant,
    pub(crate) last: Instant,
    pub(crate) warmup_secs: f64,
    pub(crate) run_secs: f64,
    /// Benchmark-only pacing cap (0 = uncapped). Matches the scene's
    /// PIGGY_FRAME_TARGET_HZ so 60Hz frame intervals can be measured on a
    /// high-refresh display without changing runtime behaviour.
    pub(crate) target_hz: f64,
    pub(crate) values: Vec<f64>,
}

impl FrameBench {
    pub(crate) fn from_env() -> Option<Self> {
        let path = std::env::var("PIGGY_FRAME_LOG").ok()?;
        let run_secs = std::env::var("PIGGY_FRAME_SECONDS")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(60.0);
        let warmup_secs = std::env::var("PIGGY_FRAME_WARMUP_SECS")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(2.0);
        let target_hz = std::env::var("PIGGY_FRAME_TARGET_HZ")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(0.0);
        let now = Instant::now();
        Some(Self {
            path: path.into(),
            started: now,
            last: now,
            warmup_secs,
            run_secs,
            target_hz,
            values: Vec::new(),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ShopShelf {
    Food,
    Bath,
    Toy,
    Bait,
    Medicine,
    Promotion,
}

impl ShopShelf {
    pub(crate) const ALL: [Self; 6] = [
        Self::Food,
        Self::Bath,
        Self::Toy,
        Self::Bait,
        Self::Medicine,
        Self::Promotion,
    ];

    pub(crate) fn contains(self, kind: ItemKind) -> bool {
        piggy_core::items::shelf_of(kind) == self.kind()
    }

    pub(crate) fn kind(self) -> ItemKind {
        match self {
            Self::Food => ItemKind::Food,
            Self::Bath => ItemKind::Bath,
            Self::Toy => ItemKind::Toy,
            Self::Bait => ItemKind::Bait,
            Self::Medicine => ItemKind::Medicine,
            Self::Promotion => ItemKind::Promotion,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Food => "食物",
            Self::Bath => "洗浴",
            Self::Toy => "玩具",
            Self::Bait => "鱼饵",
            Self::Medicine => "药品",
            Self::Promotion => "晋升",
        }
    }

    pub(crate) fn emoji(self) -> &'static str {
        match self {
            Self::Food => "🍎",
            Self::Bath => "🧼",
            Self::Toy => "🪀",
            Self::Bait => "🎣",
            Self::Medicine => "💊",
            Self::Promotion => "✨",
        }
    }

    pub(crate) fn color(self) -> TileColor {
        match self {
            Self::Food => TileColor::Red,
            Self::Bath => TileColor::Teal,
            Self::Toy => TileColor::Yellow,
            Self::Bait => TileColor::Blue,
            Self::Medicine => TileColor::Green,
            Self::Promotion => TileColor::Blue,
        }
    }
}

#[derive(Clone)]
pub(crate) struct ShopPick {
    pub(crate) key: String,
    pub(crate) quantity: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum DexSection {
    Achievements,
    Forms,
    Skins,
    Fish,
    Items,
    Souvenirs,
}

impl DexSection {
    pub(crate) const ALL: [Self; 6] = [
        Self::Achievements,
        Self::Forms,
        Self::Skins,
        Self::Fish,
        Self::Items,
        Self::Souvenirs,
    ];

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Achievements => "achievements",
            Self::Forms => "forms",
            Self::Skins => "skins",
            Self::Fish => "fish",
            Self::Items => "items",
            Self::Souvenirs => "souvenirs",
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Achievements => "成就",
            Self::Forms => "形态",
            Self::Skins => "皮肤",
            Self::Fish => "鱼类",
            Self::Items => "道具",
            Self::Souvenirs => "纪念品",
        }
    }

    pub(crate) fn emoji(self) -> &'static str {
        match self {
            Self::Achievements => "🏆",
            Self::Forms => "🐷",
            Self::Skins => "🎨",
            Self::Fish => "🐟",
            Self::Items => "🎒",
            Self::Souvenirs => "🧳",
        }
    }

    pub(crate) fn color(self) -> TileColor {
        match self {
            Self::Achievements => TileColor::Teal,
            Self::Forms => TileColor::Pink,
            Self::Skins => TileColor::Purple,
            Self::Fish => TileColor::Blue,
            Self::Items => TileColor::Orange,
            Self::Souvenirs => TileColor::Teal,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum SwitchTarget {
    Study(&'static Subject),
    Travel(&'static Trip),
    Interest(&'static Interest),
    Fishing,
    AutoFishing(i64),
    Work(&'static Job, bool),
}

#[derive(Clone)]
pub(crate) struct DexDetail {
    pub(crate) section: DexSection,
    pub(crate) key: String,
}

#[derive(Debug, Clone)]
pub(crate) struct CustomSkin {
    pub(crate) key: String,
    pub(crate) label: String,
    pub(crate) emoji: String,
    pub(crate) description: String,
    pub(crate) author: String,
    pub(crate) scenes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Route {
    Home,
    Onboarding,
    App(AppKey),
    Interests,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AppKey {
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
    Online,
    Settings,
    Dev,
}

impl AppKey {
    /// Old home order; settings stays last.
    pub(crate) const ALL: [Self; 14] = [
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
        Self::Online,
        Self::Settings,
    ];

    pub(crate) fn key(self) -> &'static str {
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
            Self::Online => "online",
            Self::Settings => "settings",
            Self::Dev => "dev",
        }
    }

    pub(crate) fn label(self) -> &'static str {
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
            Self::Online => "联机",
            Self::Settings => "设置",
            Self::Dev => "调试",
        }
    }

    pub(crate) fn emoji(self) -> &'static str {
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
            Self::Online => "🌐",
            Self::Settings => "⚙️",
            Self::Dev => "🔧",
        }
    }

    pub(crate) fn color(self) -> TileColor {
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
            Self::Online => TileColor::Green,
            Self::Settings => TileColor::Peach,
            Self::Dev => TileColor::Teal,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StatsRange {
    Day,
    Week,
    Month,
}

impl StatsRange {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Day => "日",
            Self::Week => "周",
            Self::Month => "月",
        }
    }

    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Day => "近 7 天金币",
            Self::Week => "近 8 周金币",
            Self::Month => "近 6 月金币",
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum SettingsSection {
    SoundMotion,
    Appearance,
    Notifications,
    SaveSync,
    SystemNet,
    Updates,
}
