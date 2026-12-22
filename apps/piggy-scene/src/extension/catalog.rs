//! Furniture types and their catalog groups.
use bevy::prelude::Resource;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Visitor};
use std::{collections::HashSet, fmt};

/// Stable asset-facing ID. Existing room saves continue to serialize `Kind`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FurnitureId(pub String);

impl FurnitureId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for FurnitureId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Inline storage keeps layout items `Copy` while allowing catalog IDs beyond
/// the built-in enum. IDs longer than 64 UTF-8 bytes are rejected at the edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FurnitureKey {
    bytes: [u8; 64],
    len: u8,
    /// Half-metre cells occupied by the asset on the floor grid. These are
    /// kept with the key so layout items remain `Copy` and save files still
    /// contain only the stable catalog ID.
    width: u8,
    depth: u8,
    mount: u8,
    interact: u8,
    mattress_mm: u16,
}

impl FurnitureKey {
    pub fn new(id: &str) -> Option<Self> {
        if id.is_empty() || id.len() > 64 {
            return None;
        }
        let mut bytes = [0; 64];
        bytes[..id.len()].copy_from_slice(id.as_bytes());
        Some(Self {
            bytes,
            len: id.len() as u8,
            width: 1,
            depth: 1,
            mount: 0,
            interact: 0,
            mattress_mm: 0,
        })
    }
    pub fn with_layout(id: &str, width: u8, depth: u8, mount: Mount) -> Option<Self> {
        let mut key = Self::new(id)?;
        key.width = width.max(1);
        key.depth = depth.max(1);
        key.mount = match mount {
            Mount::Floor => 0,
            Mount::Wall => 1,
            Mount::Ceiling => 2,
            Mount::Tabletop => 3,
        };
        Some(key)
    }
    pub const fn footprint(self) -> (i32, i32) {
        (self.width as i32, self.depth as i32)
    }
    pub const fn interaction_code(self) -> u8 {
        self.interact
    }
    pub fn mattress_y(self) -> f32 {
        f32::from(self.mattress_mm) / 1000.
    }
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..usize::from(self.len)]).expect("validated UTF-8 ID")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FurnitureInteract {
    None,
    Sit,
    Lie,
    ToggleLight,
    ToggleFan,
    ToggleWater,
    Play,
    PlayGame,
    PlayMusic,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FurnitureEntry {
    pub id: FurnitureId,
    pub name: String,
    pub series: String,
    pub series_label: String,
    pub category: String,
    pub mount: String,
    pub model: String,
    pub thumb: String,
    pub size: [f32; 3],
    #[serde(default)]
    pub support_top_y: Option<f32>,
    pub price: u32,
    pub interact: FurnitureInteract,
}

#[derive(Debug, Clone, Default, PartialEq, Resource)]
pub struct FurnitureCatalog {
    items: Vec<FurnitureEntry>,
}

pub const PACK_SERIES: [(&str, &str); 11] = [
    ("cozy_home", "暖木居家"),
    ("pastel_living", "奶油客厅"),
    ("bistro_kitchen", "小馆厨房"),
    ("sweet_bakery", "甜点茶歇"),
    ("garden_flora", "花园绿植"),
    ("autumn_lantern", "暖灯秋日"),
    ("winter_festival", "冬日庆典"),
    ("cozy_market", "萌系市集"),
    ("storybook_study", "魔法书房"),
    ("spa_bath", "暖汤卫浴"),
    ("retro_den", "复古娱乐"),
];

pub fn series_short_label(key: &str) -> &'static str {
    match key {
        "classic" => "经典",
        "cozy_home" => "居家",
        "pastel_living" => "客厅",
        "bistro_kitchen" => "厨房",
        "sweet_bakery" => "甜点",
        "garden_flora" => "花园",
        "autumn_lantern" => "暖灯",
        "winter_festival" => "冬庆",
        "cozy_market" => "市集",
        "storybook_study" => "书房",
        "spa_bath" => "卫浴",
        "retro_den" => "娱乐",
        _ => "全部",
    }
}

impl FurnitureCatalog {
    pub fn from_json(json: &str) -> Result<Self, String> {
        let items: Vec<FurnitureEntry> =
            serde_json::from_str(json).map_err(|err| err.to_string())?;
        let catalog = Self { items };
        catalog.validate()?;
        Ok(catalog)
    }

    pub fn items(&self) -> &[FurnitureEntry] {
        &self.items
    }
    /// Match pack categories to the eight tabs exposed by the furniture HUD.
    ///
    /// Pack data uses a handful of broad and legacy labels. Those aliases are
    /// explicit here so an unknown label cannot silently leak into "小物".
    /// Match the seven cleaned catalog categories to the eight HUD tabs.
    pub fn category_matches(entry: &FurnitureEntry, category: Category) -> bool {
        if category == Category::All {
            return true;
        }
        let raw = entry.category.trim().to_ascii_lowercase();
        match category {
            Category::Living => raw == "seating",
            Category::Kitchen => raw == "table",
            Category::Bedroom => raw == "storage",
            Category::Ceiling => raw == "lighting",
            Category::Plants => raw == "plants",
            Category::WallDecor => raw == "wall",
            Category::Decor => raw == "decor",
            _ => raw == category.key(),
        }
    }
    pub fn kind(&self, entry: &FurnitureEntry) -> Option<Kind> {
        let width = (entry.size[0] / 0.5).ceil() as u8;
        let depth = (entry.size[1] / 0.5).ceil() as u8;
        let mount = match entry.mount.as_str() {
            "wall" => Mount::Wall,
            "ceiling" => Mount::Ceiling,
            "tabletop" => Mount::Tabletop,
            _ => Mount::Floor,
        };
        let interact = match entry.interact {
            FurnitureInteract::Sit => 1,
            FurnitureInteract::Lie => 2,
            FurnitureInteract::ToggleLight => 3,
            FurnitureInteract::Play => 4,
            _ => 0,
        };
        FurnitureKey::with_layout(&entry.id.0, width, depth, mount).map(|mut key| {
            key.interact = interact;
            if entry.interact == FurnitureInteract::Lie {
                // GLB top faces at the centre of the blanket (+Z, towards
                // the foot). The overall bounds include posts and pillows.
                key.mattress_mm = match entry.id.as_str() {
                    "cozy_home_bed_double_a"
                    | "cozy_home_bed_double_b"
                    | "cozy_home_bed_single_a"
                    | "cozy_home_bed_single_b" => 300,
                    "pastel_living_bed_single" | "pastel_living_bed_double" => 500,
                    "pastel_living_bed_bunk" => 1540, // sleep on the open upper bunk
                    "storybook_study_bed_decorated" => 420,
                    _ => (entry.size[2] * 0.5 * 1000.).round() as u16,
                };
            }
            Kind::Glb(key)
        })
    }
    pub fn validate(&self) -> Result<(), String> {
        let mut ids = HashSet::with_capacity(self.items.len());
        for item in &self.items {
            if item.id.0.trim().is_empty() || !ids.insert(item.id.as_str()) {
                return Err(format!("empty or duplicate furniture id: {}", item.id));
            }
            if item.category.trim().is_empty() {
                return Err(format!("empty furniture category: {}", item.id));
            }
            if !matches!(
                item.mount.as_str(),
                "floor" | "tabletop" | "wall" | "ceiling"
            ) {
                return Err(format!("unknown furniture mount: {}", item.mount));
            }
            if !item.model.starts_with("furniture/") || !item.thumb.starts_with("furniture/") {
                return Err(format!(
                    "furniture paths must start with furniture/: {}",
                    item.id
                ));
            }
            if item
                .size
                .iter()
                .any(|value| !value.is_finite() || *value <= 0.0)
                || item.support_top_y.is_some_and(|value| !value.is_finite())
            {
                return Err(format!("invalid furniture dimensions: {}", item.id));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Aquarium,
    AeroGlobe,
    BubbleMachine,
    Sofa,
    Bed,
    Tea,
    Desk,
    Shelf,
    Lamp,
    Monstera,
    Rug,
    Umbrella,
    Flowers,
    Bench,
    Lantern,
    Succulent,
    Fountain,
    Bistro,
    Chair,
    Citrus,
    Pier,
    Lights,
    Armchair,
    Pouf,
    Cabinet,
    Easel,
    FloorMirror,
    Fridge,
    Range,
    Sink,
    Cupboard,
    CoffeeCart,
    Piano,
    Tv,
    RecordPlayer,
    Arcade,
    PlantStand,
    Cactus,
    Runner,
    CheckRug,
    CloudRug,
    MoonLamp,
    Shower,
    Bathtub,
    Toilet,
    Vanity,
    TowelRail,
    Hamper,
    Painting,
    PigPortrait,
    WallClock,
    Curtains,
    HangingPlanter,
    WindChime,
    CeilingLamp,
    Chandelier,
    PendantLamp,
    CeilingFan,
    PaperLantern,
    StarProjector,
    Vase,
    PhotoFrame,
    Sculpture,
    BookStack,
    WallShelf,
    Terrarium,
    Guitar,
    DrumKit,
    Speaker,
    Radio,
    Projector,
    Microphone,
    TrainSet,
    BuildingBlocks,
    ToyBox,
    PlushPig,
    Kite,
    Pinwheel,
    Washer,
    AirConditioner,
    Heater,
    Humidifier,
    VacuumRobot,
    Toaster,
    Hammock,
    Telescope,
    ExerciseBike,
    PicnicBasket,
    Beanbag,
    Swing,
    PigBed,
    AutoFeeder,
    WaterFountain,
    SnackTower,
    MudSpa,
    PigSlide,
    ScratchPost,
    TrophyCase,
    CanopyBed,
    Nightstand,
    Wardrobe,
    Dresser,
    ChestDrawers,
    FoldingScreen,
    CoatRack,
    BedBench,
    CornerSofa,
    Fireplace,
    DrawingTable,
    GamingDesk,
    KitchenIsland,
    MicrowaveRack,
    ClawMachine,
    Foosball,
    Gazebo,
    BbqGrill,
    Bonsai,
    CherryTree,
    StarRug,
    NeonSign,
    SaunaBench,
    BathCabinet,
    Tapestry,
    BulletinBoard,
    SkyMobile,
    DiscoBall,
    SnowGlobe,
    ShipModel,
    Harp,
    Synthesizer,
    RockingHorse,
    Dollhouse,
    WaterDispenser,
    AirPurifier,
    Tent,
    YogaMat,
    DiningTable,
    BarCounter,
    BarStool,
    DessertCase,
    EspressoMachine,
    BakeryOven,
    TeaCart,
    MenuBoard,
    Glb(FurnitureKey),
}

impl Serialize for Kind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.furniture_id().0)
    }
}

impl<'de> Deserialize<'de> for Kind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct KindVisitor;
        impl Visitor<'_> for KindVisitor {
            type Value = Kind;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a built-in furniture ID or a non-empty ID up to 64 UTF-8 bytes")
            }
            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Kind, E> {
                Kind::legacy_from_id(value)
                    .or_else(|| FurnitureKey::new(value).map(Kind::Glb))
                    .ok_or_else(|| E::custom("invalid furniture ID"))
            }
            fn visit_string<E: serde::de::Error>(self, value: String) -> Result<Kind, E> {
                self.visit_str(&value)
            }
        }
        deserializer.deserialize_str(KindVisitor)
    }
}
use Kind::*;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Category {
    #[default]
    All,
    Living,
    Study,
    Kitchen,
    Play,
    Garden,
    Plants,
    Soft,
    Bath,
    WallDecor,
    Ceiling,
    Decor,
    Music,
    Toys,
    Appliances,
    Leisure,
    Pet,
    Bedroom,
    Cafe,
}

impl Category {
    pub const fn key(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Living => "living",
            Self::Study => "study",
            Self::Kitchen => "kitchen",
            Self::Play => "play",
            Self::Garden => "garden",
            Self::Plants => "plants",
            Self::Soft => "soft",
            Self::Bath => "bath",
            Self::WallDecor => "wall_decor",
            Self::Ceiling => "ceiling",
            Self::Decor => "decor",
            Self::Music => "music",
            Self::Toys => "toys",
            Self::Appliances => "appliances",
            Self::Leisure => "leisure",
            Self::Pet => "pet",
            Self::Bedroom => "bedroom",
            Self::Cafe => "cafe",
        }
    }
    pub const ALL: [Self; 18] = [
        Self::Living,
        Self::Study,
        Self::Kitchen,
        Self::Play,
        Self::Garden,
        Self::Plants,
        Self::Soft,
        Self::Bath,
        Self::WallDecor,
        Self::Ceiling,
        Self::Decor,
        Self::Music,
        Self::Toys,
        Self::Appliances,
        Self::Leisure,
        Self::Pet,
        Self::Bedroom,
        Self::Cafe,
    ];

    pub fn items(self) -> [Kind; 8] {
        match self {
            Self::All => [Sofa, Bed, Tea, Chair, Armchair, Pouf, CornerSofa, Fireplace],
            Self::Living => [Sofa, Bed, Tea, Chair, Armchair, Pouf, CornerSofa, Fireplace],
            Self::Study => [
                Desk,
                Shelf,
                AeroGlobe,
                Cabinet,
                Easel,
                FloorMirror,
                DrawingTable,
                GamingDesk,
            ],
            Self::Kitchen => [
                Bistro,
                Fridge,
                Range,
                Sink,
                Cupboard,
                CoffeeCart,
                KitchenIsland,
                MicrowaveRack,
            ],
            Self::Play => [
                Aquarium,
                BubbleMachine,
                Piano,
                Tv,
                RecordPlayer,
                Arcade,
                ClawMachine,
                Foosball,
            ],
            Self::Garden => [
                Umbrella, Bench, Fountain, Pier, Lights, Lantern, Gazebo, BbqGrill,
            ],
            Self::Plants => [
                Monstera, Succulent, Citrus, Flowers, PlantStand, Cactus, Bonsai, CherryTree,
            ],
            Self::Soft => [
                Rug, Runner, CheckRug, CloudRug, Lamp, MoonLamp, StarRug, NeonSign,
            ],
            Self::Bath => [
                Shower,
                Bathtub,
                Toilet,
                Vanity,
                TowelRail,
                Hamper,
                SaunaBench,
                BathCabinet,
            ],
            Self::WallDecor => [
                Painting,
                PigPortrait,
                WallClock,
                Curtains,
                HangingPlanter,
                WindChime,
                Tapestry,
                BulletinBoard,
            ],
            Self::Ceiling => [
                CeilingLamp,
                Chandelier,
                PendantLamp,
                CeilingFan,
                PaperLantern,
                StarProjector,
                SkyMobile,
                DiscoBall,
            ],
            Self::Decor => [
                Vase, PhotoFrame, Sculpture, BookStack, WallShelf, Terrarium, SnowGlobe, ShipModel,
            ],
            Self::Music => [
                Guitar,
                DrumKit,
                Speaker,
                Radio,
                Projector,
                Microphone,
                Harp,
                Synthesizer,
            ],
            Self::Toys => [
                TrainSet,
                BuildingBlocks,
                ToyBox,
                PlushPig,
                Kite,
                Pinwheel,
                RockingHorse,
                Dollhouse,
            ],
            Self::Appliances => [
                Washer,
                AirConditioner,
                Heater,
                Humidifier,
                VacuumRobot,
                Toaster,
                WaterDispenser,
                AirPurifier,
            ],
            Self::Leisure => [
                Hammock,
                Telescope,
                ExerciseBike,
                PicnicBasket,
                Beanbag,
                Swing,
                Tent,
                YogaMat,
            ],
            Self::Pet => [
                PigBed,
                AutoFeeder,
                WaterFountain,
                SnackTower,
                MudSpa,
                PigSlide,
                ScratchPost,
                TrophyCase,
            ],
            Self::Bedroom => [
                CanopyBed,
                Nightstand,
                Wardrobe,
                Dresser,
                ChestDrawers,
                FoldingScreen,
                CoatRack,
                BedBench,
            ],
            Self::Cafe => [
                DiningTable,
                BarCounter,
                BarStool,
                DessertCase,
                EspressoMachine,
                BakeryOven,
                TeaCart,
                MenuBoard,
            ],
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mount {
    #[default]
    Floor,
    Tabletop,
    Wall,
    Ceiling,
}

impl Kind {
    /// Resolve a stable catalog ID while preserving the legacy enum wire format.
    #[allow(dead_code)]
    pub fn from_id(id: &FurnitureId) -> Option<Self> {
        Self::legacy_from_id(&id.0).or_else(|| FurnitureKey::new(&id.0).map(Self::Glb))
    }

    pub fn glb_id(&self) -> Option<&str> {
        match self {
            Self::Glb(key) => Some(key.as_str()),
            _ => None,
        }
    }

    fn legacy_from_id(id: &str) -> Option<Self> {
        for category in Category::ALL {
            for kind in category.items() {
                if kind.legacy_id() == id || (kind == Self::AeroGlobe && id == "AeroGlobe") {
                    return Some(kind);
                }
            }
        }
        None
    }

    fn legacy_id(self) -> String {
        match self {
            Self::Glb(_) => String::new(),
            _ => format!("{:?}", self).chars().enumerate().fold(
                String::new(),
                |mut out, (index, ch)| {
                    if ch.is_ascii_uppercase() && index > 0 {
                        out.push('_');
                    }
                    out.push(ch.to_ascii_lowercase());
                    out
                },
            ),
        }
    }

    pub fn furniture_id(self) -> FurnitureId {
        if let Self::Glb(key) = self {
            return FurnitureId(key.as_str().to_owned());
        }
        FurnitureId(self.legacy_id())
    }

    pub fn footprint(self) -> (i32, i32) {
        match self {
            Self::Glb(key) => key.footprint(),
            _ => {
                let (_, _, width, depth) = self.info();
                (width, depth)
            }
        }
    }

    pub fn info(self) -> (&'static str, &'static str, i32, i32) {
        match self {
            Aquarium => ("生态鱼缸", "🐠", 5, 2),
            AeroGlobe => ("全息地球", "🌐", 3, 3),
            BubbleMachine => ("气泡喷泉", "🫧", 2, 2),
            Sofa => ("沙发", "🛋", 5, 2),
            Bed => ("木床", "🛏", 4, 5),
            Tea => ("茶几", "☕", 2, 3),
            Desk => ("书桌", "💻", 4, 2),
            Shelf => ("书架", "📚", 4, 2),
            Lamp => ("落地灯", "💡", 1, 1),
            Monstera => ("绿植", "🪴", 2, 2),
            Rug => ("圆地毯", "🧶", 7, 7),
            Umbrella => ("庭院伞桌", "⛱", 4, 4),
            Flowers => ("花坛", "🌷", 4, 2),
            Bench => ("长椅", "🪑", 4, 2),
            Lantern => ("路灯", "🏮", 1, 1),
            Succulent => ("多肉", "🌵", 1, 1),
            Fountain => ("喷泉", "⛲", 4, 4),
            Bistro => ("咖啡桌", "🍰", 2, 2),
            Chair => ("餐椅", "🪑", 2, 2),
            Citrus => ("柑橘树", "🍊", 2, 2),
            Pier => ("钓鱼台", "🎣", 2, 2),
            Lights => ("串灯", "💡", 8, 1),
            Armchair => ("单人沙发", "🛋", 3, 3),
            Pouf => ("圆坐墩", "🪑", 2, 2),
            Cabinet => ("抽屉柜", "📚", 3, 2),
            Easel => ("画架", "🎨", 2, 2),
            FloorMirror => ("穿衣镜", "🪞", 2, 1),
            Fridge => ("冰箱", "🧊", 2, 2),
            Range => ("灶台", "🍳", 3, 2),
            Sink => ("水槽", "🚰", 3, 2),
            Cupboard => ("餐边柜", "🗄", 3, 2),
            CoffeeCart => ("咖啡车", "☕", 3, 2),
            Piano => ("钢琴", "🎹", 4, 2),
            Tv => ("电视柜", "📺", 4, 2),
            RecordPlayer => ("唱片机", "🎵", 2, 2),
            Arcade => ("街机", "🕹", 2, 2),
            PlantStand => ("花架", "🪴", 3, 2),
            Cactus => ("仙人掌", "🌵", 2, 2),
            Runner => ("流苏长毯", "🧶", 3, 6),
            CheckRug => ("格纹毯", "🧶", 5, 4),
            CloudRug => ("云朵毯", "☁", 4, 3),
            MoonLamp => ("月亮灯", "🌙", 2, 2),
            Shower => ("淋浴间", "🚿", 3, 3),
            Bathtub => ("浴缸", "🛁", 4, 3),
            Toilet => ("马桶", "🚽", 2, 2),
            Vanity => ("洗漱台", "🪞", 3, 2),
            TowelRail => ("毛巾架", "🧺", 2, 1),
            Hamper => ("脏衣篮", "🧺", 2, 2),
            Painting => ("风景画", "🖼", 4, 3),
            PigPortrait => ("小猪肖像", "🐷", 3, 3),
            WallClock => ("挂钟", "🕰", 2, 2),
            Curtains => ("窗帘", "🪟", 5, 4),
            HangingPlanter => ("吊盆", "🪴", 4, 4),
            WindChime => ("风铃", "🎐", 2, 3),
            CeilingLamp => ("顶灯", "💡", 3, 3),
            Chandelier => ("枝形灯", "✨", 4, 3),
            PendantLamp => ("吊灯", "💡", 2, 2),
            CeilingFan => ("吊扇灯", "🌀", 4, 4),
            PaperLantern => ("纸灯笼", "🏮", 2, 2),
            StarProjector => ("星空灯", "🌌", 2, 2),
            Vase => ("花瓶", "🏺", 1, 1),
            PhotoFrame => ("相框", "🖼", 2, 2),
            Sculpture => ("摆件雕塑", "🗿", 2, 2),
            BookStack => ("书堆", "📚", 2, 2),
            WallShelf => ("壁架", "🪴", 3, 3),
            Terrarium => ("玻璃生态缸", "🌿", 2, 2),
            Guitar => ("吉他", "🎸", 2, 2),
            DrumKit => ("架子鼓", "🥁", 3, 3),
            Speaker => ("音箱", "🔊", 2, 2),
            Radio => ("收音机", "📻", 2, 1),
            Projector => ("投影仪", "📽", 2, 2),
            Microphone => ("麦克风", "🎤", 1, 1),
            TrainSet => ("玩具火车", "🚂", 3, 3),
            BuildingBlocks => ("积木", "🧱", 2, 2),
            ToyBox => ("玩具箱", "🧸", 2, 2),
            PlushPig => ("小猪玩偶", "🐷", 2, 2),
            Kite => ("风筝", "🪁", 2, 2),
            Pinwheel => ("风车玩具", "🎏", 1, 1),
            Washer => ("洗衣机", "🧺", 2, 2),
            AirConditioner => ("空调", "❄", 3, 2),
            Heater => ("暖风机", "♨", 2, 2),
            Humidifier => ("加湿器", "💧", 1, 1),
            VacuumRobot => ("扫地机器人", "🤖", 2, 2),
            Toaster => ("烤面包机", "🍞", 2, 2),
            Hammock => ("吊床", "🛏", 4, 2),
            Telescope => ("望远镜", "🔭", 2, 2),
            ExerciseBike => ("健身车", "🚲", 2, 3),
            PicnicBasket => ("野餐篮", "🧺", 2, 2),
            Beanbag => ("懒人沙发", "🪑", 3, 3),
            Swing => ("秋千", "🎠", 4, 3),
            PigBed => ("猪猪窝垫", "🐷", 3, 2),
            AutoFeeder => ("自动喂食机", "🥣", 2, 2),
            WaterFountain => ("宠物饮水机", "💧", 2, 2),
            SnackTower => ("零食架", "🍪", 2, 2),
            MudSpa => ("泡泡澡桶", "🛁", 3, 3),
            PigSlide => ("小猪滑梯", "🛝", 4, 2),
            ScratchPost => ("蹭背柱", "🪵", 2, 2),
            TrophyCase => ("奖杯柜", "🏆", 3, 2),
            CanopyBed => ("纱幔大床", "🛏", 5, 5),
            Nightstand => ("床头柜", "🛏", 2, 2),
            Wardrobe => ("双门衣柜", "🚪", 4, 2),
            Dresser => ("梳妆台", "🪞", 4, 2),
            ChestDrawers => ("五斗柜", "🗄", 3, 2),
            FoldingScreen => ("折扇屏风", "🪭", 4, 1),
            CoatRack => ("衣帽架", "🧥", 2, 2),
            BedBench => ("床尾凳", "🪑", 4, 2),
            CornerSofa => ("转角沙发", "🛋", 5, 4),
            Fireplace => ("壁炉", "🔥", 4, 2),
            DrawingTable => ("绘图桌", "🎨", 4, 2),
            GamingDesk => ("双屏电脑桌", "🖥", 4, 2),
            KitchenIsland => ("中岛台", "🍽", 4, 3),
            MicrowaveRack => ("微波炉架", "🍲", 2, 2),
            ClawMachine => ("娃娃机", "🕹", 3, 3),
            Foosball => ("桌上足球", "⚽", 4, 3),
            Gazebo => ("庭院凉亭", "⛺", 5, 5),
            BbqGrill => ("烧烤炉", "🍖", 3, 2),
            Bonsai => ("盆景松", "🌲", 2, 2),
            CherryTree => ("樱花盆树", "🌸", 3, 3),
            StarRug => ("星月地毯", "🌟", 5, 5),
            NeonSign => ("霓虹挂灯", "💡", 3, 2),
            SaunaBench => ("桑拿木凳", "🪵", 3, 2),
            BathCabinet => ("浴室镜柜", "🪞", 3, 2),
            Tapestry => ("编织挂毯", "🧶", 3, 3),
            BulletinBoard => ("软木照片板", "📌", 4, 3),
            SkyMobile => ("云朵挂饰", "☁", 3, 3),
            DiscoBall => ("迪斯科球", "🪩", 2, 2),
            SnowGlobe => ("水晶球", "❄", 2, 2),
            ShipModel => ("帆船模型", "⛵", 3, 2),
            Harp => ("竖琴", "🎼", 2, 2),
            Synthesizer => ("合成器", "🎹", 4, 2),
            RockingHorse => ("木马摇椅", "🐴", 3, 2),
            Dollhouse => ("迷你屋", "🏠", 3, 2),
            WaterDispenser => ("饮水机", "🚰", 2, 2),
            AirPurifier => ("空气净化器", "🌬", 2, 2),
            Tent => ("小帐篷", "⛺", 4, 4),
            YogaMat => ("瑜伽垫", "🧘", 2, 4),
            DiningTable => ("家庭餐桌", "🍽", 5, 3),
            BarCounter => ("吧台柜", "🍸", 5, 2),
            BarStool => ("高脚吧凳", "🪑", 2, 2),
            DessertCase => ("甜品柜", "🍰", 4, 2),
            EspressoMachine => ("咖啡机", "☕", 2, 2),
            BakeryOven => ("烘焙烤箱", "🥐", 3, 2),
            TeaCart => ("下午茶车", "🫖", 3, 2),
            MenuBoard => ("招牌黑板", "📋", 2, 2),
            Glb(_) => ("家具", "🪑", 2, 2),
        }
    }

    pub const fn mount(self) -> Mount {
        use Mount::*;
        match self {
            Painting | PigPortrait | WallClock | Curtains | HangingPlanter | WindChime
            | WallShelf | AirConditioner | NeonSign | BathCabinet | Tapestry | BulletinBoard => {
                Wall
            }
            CeilingLamp | Chandelier | PendantLamp | CeilingFan | PaperLantern | StarProjector
            | SkyMobile | DiscoBall => Ceiling,
            Glb(key) => match key.mount {
                1 => Wall,
                2 => Ceiling,
                3 => Tabletop,
                _ => Floor,
            },
            _ => Floor,
        }
    }

    pub fn is_rug(self) -> bool {
        matches!(self, Rug | Runner | CheckRug | CloudRug | StarRug | YogaMat)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Category, FurnitureCatalog, FurnitureEntry, FurnitureInteract, Kind, Mount, PACK_SERIES,
        series_short_label,
    };

    #[test]
    fn classic_series_keeps_its_chinese_short_label() {
        assert_eq!(series_short_label("classic"), "经典");
        assert_eq!(series_short_label("cozy_home"), "居家");
        assert_eq!(series_short_label("unknown"), "全部");
    }

    #[test]
    fn furniture_catalog_accepts_external_categories_and_rejects_unknown_values() {
        let valid = r#"[{"id":"old_sofa","name":"Sofa","series":"warm","series_label":"Warm","category":"living","mount":"floor","model":"furniture/sofa.glb","thumb":"furniture/sofa.png","size":[2.0,1.0,1.0],"price":100,"interact":"sit"}]"#;
        let catalog = FurnitureCatalog::from_json(valid).unwrap();
        assert_eq!(catalog.items().len(), 1);
        assert_eq!(catalog.items()[0].category, "living");
        let external = FurnitureCatalog::from_json(&valid.replace("living", "unknown")).unwrap();
        assert!(!FurnitureCatalog::category_matches(
            &external.items()[0],
            Category::Decor
        ));
        assert!(FurnitureCatalog::category_matches(
            &external.items()[0],
            Category::All
        ));
        assert!(FurnitureCatalog::from_json(&valid.replace("living", "")).is_err());
        assert!(FurnitureCatalog::from_json(&valid.replace("floor", "roof")).is_err());
        assert!(
            FurnitureCatalog::from_json(&valid.replace("furniture/sofa.glb", "sofa.glb")).is_err()
        );
    }

    #[test]
    fn category_matching_keeps_semantic_tabs_strict() {
        let entry = |name: &str, category: &str, mount: &str| FurnitureEntry {
            id: super::FurnitureId(name.to_owned()),
            name: name.to_owned(),
            series: "test".into(),
            series_label: "测试".into(),
            category: category.into(),
            mount: mount.into(),
            model: "furniture/test.glb".into(),
            thumb: "furniture/test.png".into(),
            size: [1.0, 1.0, 1.0],
            support_top_y: None,
            price: 0,
            interact: FurnitureInteract::None,
        };
        let sofa = entry("奶油沙发", "seating", "floor");
        let table = entry("原木圆桌", "table", "floor");
        let bed = entry("双人木床", "storage", "floor");
        let lamp = entry("落地灯", "lighting", "floor");
        let plant = entry("小花盆栽", "plants", "tabletop");
        let wall = entry("暖阳画框", "wall", "wall");
        let decor = entry("一摞书", "decor", "tabletop");
        assert!(FurnitureCatalog::category_matches(&sofa, Category::Living));
        assert!(!FurnitureCatalog::category_matches(&lamp, Category::Living));
        assert!(!FurnitureCatalog::category_matches(
            &table,
            Category::Living
        ));
        assert!(FurnitureCatalog::category_matches(
            &table,
            Category::Kitchen
        ));
        assert!(FurnitureCatalog::category_matches(&bed, Category::Bedroom));
        assert!(FurnitureCatalog::category_matches(&lamp, Category::Ceiling));
        assert!(FurnitureCatalog::category_matches(&plant, Category::Plants));
        assert!(FurnitureCatalog::category_matches(
            &wall,
            Category::WallDecor
        ));
        assert!(FurnitureCatalog::category_matches(&decor, Category::Decor));
    }

    #[test]
    fn bundled_catalog_parses_all_pack_groups() {
        let catalog =
            FurnitureCatalog::from_json(include_str!("../../assets/furniture/catalog.json"))
                .expect("bundled furniture catalog must remain loadable");
        assert_eq!(catalog.items().len(), 402);
        let expected = [
            ("cozy_home", 53),
            ("pastel_living", 66),
            ("bistro_kitchen", 54),
            ("sweet_bakery", 40),
            ("garden_flora", 22),
            ("autumn_lantern", 15),
            ("winter_festival", 43),
            ("cozy_market", 41),
            ("storybook_study", 47),
            ("spa_bath", 11),
            ("retro_den", 10),
        ];
        for (series, count) in expected {
            assert_eq!(
                catalog
                    .items()
                    .iter()
                    .filter(|entry| entry.series == series)
                    .count(),
                count,
                "{series}"
            );
        }
        let allowed_categories = [
            "seating", "table", "storage", "lighting", "plants", "wall", "decor",
        ];
        for entry in catalog.items() {
            assert!(PACK_SERIES.iter().any(|(key, _)| *key == entry.series));
            assert!(allowed_categories.contains(&entry.category.as_str()));
            assert!(!entry.id.as_str().contains("bench_decorated"));
            let length = entry.name.chars().count();
            assert!((2..=5).contains(&length), "{} {}", entry.id, entry.name);
            assert!(
                entry
                    .name
                    .chars()
                    .all(|ch| ('\u{4e00}'..='\u{9fff}').contains(&ch)),
                "non-Chinese catalog name: {}",
                entry.name
            );
        }
        assert_eq!(PACK_SERIES.len(), 11);
    }

    #[test]
    fn stable_furniture_ids_round_trip_legacy_kinds() {
        for category in Category::ALL {
            for kind in category.items() {
                let id = kind.furniture_id();
                assert_eq!(Kind::from_id(&id), Some(kind));
                assert_eq!(serde_json::to_string(&kind).unwrap(), format!("\"{}\"", id));
            }
        }
        assert_eq!(
            Kind::from_id(&super::FurnitureId("AeroGlobe".into())),
            Some(Kind::AeroGlobe)
        );
        assert!(matches!(
            Kind::from_id(&super::FurnitureId("unknown".into())),
            Some(Kind::Glb(_))
        ));
    }

    #[test]
    fn catalog_has_eighteen_groups_of_eight_unique_items() {
        let mut all = Vec::new();
        for category in Category::ALL {
            let items = category.items();
            assert_eq!(items.len(), 8);
            for kind in items {
                assert!(!all.contains(&kind), "duplicate catalog item: {kind:?}");
                all.push(kind);
            }
        }
        assert_eq!(all.len(), 144);
    }

    #[test]
    fn legacy_kind_wire_names_remain_stable() {
        use Kind::*;
        let kinds = [
            Aquarium,
            AeroGlobe,
            BubbleMachine,
            Sofa,
            Bed,
            Tea,
            Desk,
            Shelf,
            Lamp,
            Monstera,
            Rug,
            Umbrella,
            Flowers,
            Bench,
            Lantern,
            Succulent,
            Fountain,
            Bistro,
            Chair,
            Citrus,
            Pier,
            Lights,
            Armchair,
            Pouf,
            Cabinet,
            Easel,
            FloorMirror,
            Fridge,
            Range,
            Sink,
            Cupboard,
            CoffeeCart,
            Piano,
            Tv,
            RecordPlayer,
            Arcade,
            PlantStand,
            Cactus,
            Runner,
            CheckRug,
            CloudRug,
            MoonLamp,
            Shower,
            Bathtub,
            Toilet,
            Vanity,
            TowelRail,
            Hamper,
            Painting,
            PigPortrait,
            WallClock,
            Curtains,
            HangingPlanter,
            WindChime,
            CeilingLamp,
            Chandelier,
            PendantLamp,
            CeilingFan,
            PaperLantern,
            StarProjector,
            Vase,
            PhotoFrame,
            Sculpture,
            BookStack,
            WallShelf,
            Terrarium,
            Guitar,
            DrumKit,
            Speaker,
            Radio,
            Projector,
            Microphone,
            TrainSet,
            BuildingBlocks,
            ToyBox,
            PlushPig,
            Kite,
            Pinwheel,
            Washer,
            AirConditioner,
            Heater,
            Humidifier,
            VacuumRobot,
            Toaster,
            Hammock,
            Telescope,
            ExerciseBike,
            PicnicBasket,
            Beanbag,
            Swing,
        ];
        let wire_names = [
            "aquarium",
            "aero_globe",
            "bubble_machine",
            "sofa",
            "bed",
            "tea",
            "desk",
            "shelf",
            "lamp",
            "monstera",
            "rug",
            "umbrella",
            "flowers",
            "bench",
            "lantern",
            "succulent",
            "fountain",
            "bistro",
            "chair",
            "citrus",
            "pier",
            "lights",
            "armchair",
            "pouf",
            "cabinet",
            "easel",
            "floor_mirror",
            "fridge",
            "range",
            "sink",
            "cupboard",
            "coffee_cart",
            "piano",
            "tv",
            "record_player",
            "arcade",
            "plant_stand",
            "cactus",
            "runner",
            "check_rug",
            "cloud_rug",
            "moon_lamp",
            "shower",
            "bathtub",
            "toilet",
            "vanity",
            "towel_rail",
            "hamper",
            "painting",
            "pig_portrait",
            "wall_clock",
            "curtains",
            "hanging_planter",
            "wind_chime",
            "ceiling_lamp",
            "chandelier",
            "pendant_lamp",
            "ceiling_fan",
            "paper_lantern",
            "star_projector",
            "vase",
            "photo_frame",
            "sculpture",
            "book_stack",
            "wall_shelf",
            "terrarium",
            "guitar",
            "drum_kit",
            "speaker",
            "radio",
            "projector",
            "microphone",
            "train_set",
            "building_blocks",
            "toy_box",
            "plush_pig",
            "kite",
            "pinwheel",
            "washer",
            "air_conditioner",
            "heater",
            "humidifier",
            "vacuum_robot",
            "toaster",
            "hammock",
            "telescope",
            "exercise_bike",
            "picnic_basket",
            "beanbag",
            "swing",
        ];
        assert_eq!(kinds.len(), wire_names.len());
        for (kind, expected) in kinds.into_iter().zip(wire_names) {
            assert_eq!(
                serde_json::to_string(&kind).unwrap(),
                format!("\"{expected}\"")
            );
        }
    }

    #[test]
    fn wall_and_ceiling_fixtures_use_their_mount_layers() {
        for kind in [
            Kind::Painting,
            Kind::PigPortrait,
            Kind::WallClock,
            Kind::Curtains,
            Kind::HangingPlanter,
            Kind::WindChime,
            Kind::WallShelf,
            Kind::AirConditioner,
            Kind::NeonSign,
            Kind::BathCabinet,
            Kind::Tapestry,
            Kind::BulletinBoard,
        ] {
            assert_eq!(kind.mount(), Mount::Wall, "{kind:?}");
        }
        for kind in [
            Kind::CeilingLamp,
            Kind::Chandelier,
            Kind::PendantLamp,
            Kind::CeilingFan,
            Kind::PaperLantern,
            Kind::StarProjector,
            Kind::SkyMobile,
            Kind::DiscoBall,
        ] {
            assert_eq!(kind.mount(), Mount::Ceiling, "{kind:?}");
        }
        assert_eq!(Kind::FloorMirror.mount(), Mount::Floor);
        assert_eq!(Kind::Shower.mount(), Mount::Floor);
        assert_eq!(Kind::MenuBoard.mount(), Mount::Floor);
    }
}
