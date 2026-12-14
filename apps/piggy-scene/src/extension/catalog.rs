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
}

impl Category {
    pub const ALL: [Self; 7] = [
        Self::Living,
        Self::Study,
        Self::Kitchen,
        Self::Play,
        Self::Garden,
        Self::Plants,
        Self::Soft,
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
        }
    }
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
        }
    }

    pub fn is_rug(self) -> bool {
        matches!(self, Rug | Runner | CheckRug | CloudRug)
    }
}
