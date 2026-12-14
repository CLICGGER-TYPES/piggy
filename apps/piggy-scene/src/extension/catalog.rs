//! Furniture types and their catalog groups.
use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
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
}
use Kind::*;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Category {
    #[default]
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
}

impl Category {
    pub const ALL: [Self; 15] = [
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
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Living => "起居",
            Self::Study => "书房",
            Self::Kitchen => "餐厨",
            Self::Play => "娱乐",
            Self::Garden => "庭院",
            Self::Plants => "花木",
            Self::Soft => "软装",
            Self::Bath => "卫浴",
            Self::WallDecor => "墙饰",
            Self::Ceiling => "顶饰",
            Self::Decor => "摆件",
            Self::Music => "乐器",
            Self::Toys => "玩具",
            Self::Appliances => "家电",
            Self::Leisure => "休闲",
        }
    }

    pub fn items(self) -> [Kind; 6] {
        match self {
            Self::Living => [Sofa, Bed, Tea, Chair, Armchair, Pouf],
            Self::Study => [Desk, Shelf, AeroGlobe, Cabinet, Easel, FloorMirror],
            Self::Kitchen => [Bistro, Fridge, Range, Sink, Cupboard, CoffeeCart],
            Self::Play => [Aquarium, BubbleMachine, Piano, Tv, RecordPlayer, Arcade],
            Self::Garden => [Umbrella, Bench, Fountain, Pier, Lights, Lantern],
            Self::Plants => [Monstera, Succulent, Citrus, Flowers, PlantStand, Cactus],
            Self::Soft => [Rug, Runner, CheckRug, CloudRug, Lamp, MoonLamp],
            Self::Bath => [Shower, Bathtub, Toilet, Vanity, TowelRail, Hamper],
            Self::WallDecor => [
                Painting,
                PigPortrait,
                WallClock,
                Curtains,
                HangingPlanter,
                WindChime,
            ],
            Self::Ceiling => [
                CeilingLamp,
                Chandelier,
                PendantLamp,
                CeilingFan,
                PaperLantern,
                StarProjector,
            ],
            Self::Decor => [Vase, PhotoFrame, Sculpture, BookStack, WallShelf, Terrarium],
            Self::Music => [Guitar, DrumKit, Speaker, Radio, Projector, Microphone],
            Self::Toys => [TrainSet, BuildingBlocks, ToyBox, PlushPig, Kite, Pinwheel],
            Self::Appliances => [
                Washer,
                AirConditioner,
                Heater,
                Humidifier,
                VacuumRobot,
                Toaster,
            ],
            Self::Leisure => [
                Hammock,
                Telescope,
                ExerciseBike,
                PicnicBasket,
                Beanbag,
                Swing,
            ],
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mount {
    #[default]
    Floor,
    Wall,
    Ceiling,
}

impl Kind {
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
            Painting => ("风景画", "🖼", 3, 1),
            PigPortrait => ("小猪肖像", "🐷", 2, 1),
            WallClock => ("挂钟", "🕰", 1, 1),
            Curtains => ("窗帘", "🪟", 4, 1),
            HangingPlanter => ("吊盆", "🪴", 2, 1),
            WindChime => ("风铃", "🎐", 1, 1),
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
            WallShelf => ("壁架", "🪴", 3, 1),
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
            AirConditioner => ("空调", "❄", 3, 1),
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
        }
    }

    pub const fn mount(self) -> Mount {
        use Mount::*;
        match self {
            Painting | PigPortrait | WallClock | Curtains | HangingPlanter | WindChime
            | WallShelf | AirConditioner => Wall,
            CeilingLamp | Chandelier | PendantLamp | CeilingFan | PaperLantern | StarProjector => {
                Ceiling
            }
            _ => Floor,
        }
    }

    pub fn is_rug(self) -> bool {
        matches!(self, Rug | Runner | CheckRug | CloudRug)
    }
}

#[cfg(test)]
mod tests {
    use super::{Category, Kind, Mount};

    #[test]
    fn catalog_has_fifteen_groups_of_six_unique_items() {
        let mut all = Vec::new();
        for category in Category::ALL {
            let items = category.items();
            assert_eq!(items.len(), 6);
            for kind in items {
                assert!(!all.contains(&kind), "duplicate catalog item: {kind:?}");
                all.push(kind);
            }
        }
        assert_eq!(all.len(), 90);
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
        ] {
            assert_eq!(kind.mount(), Mount::Ceiling, "{kind:?}");
        }
        assert_eq!(Kind::FloorMirror.mount(), Mount::Floor);
        assert_eq!(Kind::Shower.mount(), Mount::Floor);
    }

    #[test]
    fn legacy_kind_wire_names_remain_stable() {
        assert_eq!(
            serde_json::to_string(&Kind::AeroGlobe).unwrap(),
            "\"aero_globe\""
        );
        assert_eq!(
            serde_json::to_string(&Kind::FloorMirror).unwrap(),
            "\"floor_mirror\""
        );
        assert_eq!(
            serde_json::to_string(&Kind::MoonLamp).unwrap(),
            "\"moon_lamp\""
        );
    }
}
