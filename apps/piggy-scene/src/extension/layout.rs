//! Half-metre tiles. Rendering, picking, placement and walking share these bounds.
use bevy::prelude::*;
use piggy_core::extension_ipc::Snapshot;
use serde::{Deserialize, Serialize};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap, VecDeque},
    fs, io,
    path::Path,
};

pub const WIDTH: i32 = 16;
pub const DEPTH: i32 = 14;
const COUNT: usize = (WIDTH * DEPTH) as usize;
pub const CELL: f32 = 0.5;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SceneId {
    #[default]
    Loft,
    Garden,
    Riverside,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Aero,
    Warm,
}

pub struct SceneDef {
    pub id: SceneId,
    pub title: &'static str,
    pub aero_title: &'static str,
    pub icon: &'static str,
    pub furniture: &'static [Item],
}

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

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub kind: Kind,
    pub x: i32,
    pub z: i32,
    pub rotation: u8,
}

pub const fn item(kind: Kind, x: i32, z: i32, rotation: u8) -> Item {
    Item {
        kind,
        x,
        z,
        rotation,
    }
}
pub const SCENES: [SceneDef; 3] = [
    SceneDef {
        id: SceneId::Loft,
        title: "阳光小屋",
        aero_title: "阳光玻璃屋",
        icon: "🏡",
        furniture: &[
            item(Rug, 2, 5, 0),
            item(Shelf, 0, 0, 0),
            item(Desk, 5, 0, 0),
            item(Bed, 11, 0, 0),
            item(Sofa, 0, 5, 1),
            item(Tea, 4, 6, 0),
            item(Lamp, 1, 3, 0),
            item(Monstera, 0, 11, 0),
            item(Succulent, 15, 5, 0),
        ],
    },
    SceneDef {
        id: SceneId::Garden,
        title: "屋后小院",
        aero_title: "晴空生态院",
        icon: "🌿",
        furniture: &[
            item(Lights, 0, 0, 0),
            item(Bench, 2, 1, 0),
            item(Flowers, 10, 0, 0),
            item(Flowers, 0, 5, 1),
            item(Flowers, 0, 10, 1),
            item(Umbrella, 10, 4, 0),
            item(Fountain, 4, 9, 0),
            item(Lantern, 8, 1, 0),
            item(Lantern, 14, 12, 0),
        ],
    },
    SceneDef {
        id: SceneId::Riverside,
        title: "河畔露台",
        aero_title: "碧水浮台",
        icon: "🏖",
        furniture: &[
            item(Lights, 0, 0, 0),
            item(Citrus, 0, 1, 0),
            item(Citrus, 8, 0, 0),
            item(Bistro, 4, 3, 0),
            item(Chair, 2, 3, 1),
            item(Chair, 6, 3, 3),
            item(Bistro, 3, 9, 0),
            item(Chair, 1, 9, 1),
            item(Chair, 5, 9, 3),
            item(Bench, 11, 1, 0),
            item(Pier, 14, 11, 0),
            item(Lantern, 0, 13, 0),
            item(Lantern, 15, 3, 0),
        ],
    },
];

impl SceneId {
    pub fn definition(self) -> &'static SceneDef {
        SCENES.iter().find(|s| s.id == self).unwrap()
    }
}

pub type Layouts = BTreeMap<SceneId, Vec<Item>>;
// Only edited rooms are stored. An untouched room follows the chosen theme.
fn presets(style: Style) -> Layouts {
    let mut rooms = Layouts::new();
    for def in &SCENES {
        let mut items = def.furniture.to_vec();
        if style == Style::Aero {
            match def.id {
                SceneId::Loft => {
                    items[1] = item(Aquarium, 0, 0, 0);
                    items[2] = item(Desk, 6, 0, 0);
                    items.push(item(AeroGlobe, 13, 7, 0));
                    items.push(item(BubbleMachine, 5, 12, 0));
                }
                SceneId::Garden => items.push(item(BubbleMachine, 12, 10, 0)),
                SceneId::Riverside => items.push(item(AeroGlobe, 12, 6, 0)),
            }
        }
        rooms.insert(def.id, items);
    }
    rooms
}
pub fn preset(scene: SceneId, style: Style) -> &'static [Item] {
    use std::sync::LazyLock;
    static AERO: LazyLock<Layouts> = LazyLock::new(|| presets(Style::Aero));
    match style {
        Style::Aero => &AERO[&scene],
        Style::Warm => scene.definition().furniture,
    }
}

impl Item {
    pub fn size(self) -> (i32, i32) {
        let (_, _, w, d) = self.kind.info();
        if self.rotation % 2 == 1 {
            (d, w)
        } else {
            (w, d)
        }
    }
    pub fn center(self) -> Vec3 {
        let (w, d) = self.size();
        Vec3::new(
            (self.x as f32 + (w - WIDTH) as f32 * 0.5) * CELL,
            0.,
            (self.z as f32 + (d - DEPTH) as f32 * 0.5) * CELL,
        )
    }
    pub fn angle(self) -> f32 {
        self.rotation as f32 * std::f32::consts::FRAC_PI_2
    }
    pub fn contains(self, c: IVec2) -> bool {
        let (w, d) = self.size();
        (self.x..self.x + w).contains(&c.x) && (self.z..self.z + d).contains(&c.y)
    }
    pub fn fits(self, items: &[Item], skip: Option<usize>) -> bool {
        let (w, d) = self.size();
        self.rotation < 4
            && (0..=WIDTH - w).contains(&self.x)
            && (0..=DEPTH - d).contains(&self.z)
            && items.iter().enumerate().all(|(i, b)| {
                let (bw, bd) = b.size();
                Some(i) == skip
                    || b.kind.is_rug() != self.kind.is_rug()
                    || b.x >= self.x + w
                    || self.x >= b.x + bw
                    || b.z >= self.z + d
                    || self.z >= b.z + bd
            })
    }
    pub fn front(self) -> IVec2 {
        let (w, d) = self.size();
        match self.rotation {
            0 => ivec2(self.x + w / 2, self.z + d),
            1 => ivec2(self.x + w, self.z + d / 2),
            2 => ivec2(self.x + w / 2, self.z - 1),
            _ => ivec2(self.x - 1, self.z + d / 2),
        }
    }
}

pub fn point(c: IVec2) -> Vec3 {
    Vec3::new(
        (c.x as f32 + 0.5 - WIDTH as f32 * 0.5) * CELL,
        0.,
        (c.y as f32 + 0.5 - DEPTH as f32 * 0.5) * CELL,
    )
}
pub fn tile(p: Vec3) -> IVec2 {
    (p.xz() / CELL + vec2(WIDTH as f32, DEPTH as f32) * 0.5)
        .floor()
        .as_ivec2()
}
fn index(c: IVec2) -> usize {
    (c.y * WIDTH + c.x) as usize
}
fn cell(i: usize) -> IVec2 {
    ivec2(i as i32 % WIDTH, i as i32 / WIDTH)
}
pub struct Grid([bool; COUNT]);

impl Grid {
    pub fn new(items: &[Item]) -> Self {
        Self(std::array::from_fn(|i| {
            !items
                .iter()
                .any(|t| !t.kind.is_rug() && t.contains(cell(i)))
        }))
    }
    pub fn open(&self, c: IVec2) -> bool {
        (0..WIDTH).contains(&c.x) && (0..DEPTH).contains(&c.y) && self.0[index(c)]
    }
    // The pig needs a little clearance on both sides of a half-metre tile.
    // Sweep short axis-aligned steps so diagonal input slides along obstacles
    // and a slow frame cannot skip through a corner or a one-cell wall.
    pub fn slide(&self, mut p: Vec3, delta: Vec3) -> Vec3 {
        const R: f32 = 0.17;
        let steps = (delta.length() / (CELL * 0.25)).ceil().max(1.) as usize;
        let step = delta / steps as f32;
        for _ in 0..steps {
            for axis in [Vec3::X, Vec3::Z] {
                let next = p + axis * step;
                if [-R, R].into_iter().all(|x| {
                    [-R, R]
                        .into_iter()
                        .all(|z| self.open(tile(next + vec3(x, 0., z))))
                }) {
                    p = next;
                }
            }
        }
        p
    }
    pub fn nearest(&self, c: IVec2) -> Option<IVec2> {
        (0..COUNT)
            .filter(|&i| self.0[i])
            .map(cell)
            .min_by_key(|p| p.distance_squared(c))
    }
    pub fn approach(&self, start: IVec2, t: Item) -> Option<VecDeque<IVec2>> {
        let front = t.front();
        if let Some(path) = self.path(start, front) {
            return Some(path);
        }
        // The front can be against a wall. Only accept another adjacent tile.
        let mut neighbors: Vec<_> = (0..COUNT)
            .map(cell)
            .filter(|&p| {
                self.open(p)
                    && IVec2::AXES
                        .iter()
                        .any(|&a| t.contains(p + a) || t.contains(p - a))
            })
            .collect();
        neighbors.sort_by_key(|p| p.distance_squared(front));
        neighbors.into_iter().find_map(|p| self.path(start, p))
    }
    pub fn path(&self, start: IVec2, goal: IVec2) -> Option<VecDeque<IVec2>> {
        if !self.open(start) || !self.open(goal) {
            return None;
        }
        let mut prev = [0; COUNT];
        let mut cost = [i32::MAX; COUNT];
        let mut queue = BinaryHeap::new();
        cost[index(start)] = 0;
        queue.push(Reverse((0, index(start))));
        while let Some(Reverse((_, mut i))) = queue.pop() {
            if i == index(goal) {
                let mut path = VecDeque::new();
                while i != index(start) {
                    path.push_front(cell(i));
                    i = prev[i];
                }
                return Some(path);
            }
            for step in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
                let next = cell(i) + step;
                if !self.open(next) {
                    continue;
                }
                let j = index(next);
                if cost[j] > cost[i] + 1 {
                    cost[j] = cost[i] + 1;
                    prev[j] = i;
                    queue.push(Reverse((cost[j] + (goal - next).abs().element_sum(), j)));
                }
            }
        }
        None
    }
}

pub fn valid(items: &[Item]) -> bool {
    items
        .iter()
        .enumerate()
        .all(|(i, t)| t.fits(&items[..i], None))
        && Grid::new(items).0.contains(&true)
}
pub fn load(root: &Path) -> io::Result<Layouts> {
    let path = root.join("room_layout.json");
    let layouts: Layouts = match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Layouts::new()),
        Err(e) => return Err(e),
    };
    for items in layouts.values() {
        if !valid(items) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid furniture layout",
            ));
        }
    }
    Ok(layouts)
}
pub fn save(root: &Path, layouts: &Layouts) -> io::Result<()> {
    use io::Write;
    fs::create_dir_all(root)?;
    let tmp = root.join(format!(".room_layout.{}.tmp", std::process::id()));
    let mut file = fs::File::create(&tmp)?;
    file.write_all(&serde_json::to_vec_pretty(layouts)?)?;
    file.sync_all()?;
    drop(file);
    fs::rename(tmp, root.join("room_layout.json"))
}

#[derive(Default)]
pub struct Editor {
    pub active: bool,
    pub locked: bool,
    pub selection: Option<(Option<usize>, Item)>,
}
impl Editor {
    pub fn sync(&mut self, s: &Snapshot) {
        self.locked = s.has_visitors || !s.visitors.is_empty();
        if self.locked {
            self.close()
        }
    }
    pub fn toggle(&mut self) {
        if self.active || self.locked {
            self.close()
        } else {
            self.active = true
        }
    }
    pub fn close(&mut self) {
        self.active = false;
        self.selection = None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rotation_footprint_and_anchor() {
        let mut sofa = item(Sofa, 1, 1, 0);
        assert_eq!(sofa.size(), (5, 2));
        assert_eq!(sofa.front(), ivec2(3, 3));
        sofa.rotation = 1;
        assert_eq!(sofa.size(), (2, 5));
        assert_eq!(sofa.front(), ivec2(3, 3));
        assert_eq!(item(Sofa, 1, 1, 3).front(), ivec2(0, 3));
    }
    #[test]
    fn collision_and_walkable_rug() {
        let bed = item(Bed, 1, 1, 0);
        assert!(!item(Lamp, 4, 5, 0).fits(&[bed], None));
        assert!(!item(Bed, 13, 0, 0).fits(&[], None));
        assert!(!item(Sofa, -1, 0, 0).fits(&[], None));
        assert!(bed.fits(&[bed], Some(0)));
        assert!(item(Rug, 0, 0, 0).fits(&[bed], None));
        assert!(!Grid::new(&[bed]).open(ivec2(4, 5)));
        assert!(Grid::new(&[item(Rug, 0, 0, 0)]).open(ivec2(1, 1)));
        let rug = item(Rug, 0, 0, 0);
        let runner = item(Runner, 0, 0, 0);
        assert!(runner.fits(&[bed], None));
        assert!(bed.fits(&[runner], None));
        assert!(!rug.fits(&[runner], None));
        assert!(!runner.fits(&[rug], None));
        let grid = Grid::new(&[bed, runner]);
        assert!(!grid.open(ivec2(1, 1)));
        assert!(grid.open(ivec2(0, 1)));
    }

    #[test]
    fn catalog_has_seven_complete_groups_and_42_unique_items() {
        let groups = Category::ALL.map(Category::items);
        assert!(groups.iter().all(|group| group.len() == 6));
        let all: Vec<_> = groups.into_iter().flatten().collect();
        let unique: std::collections::BTreeSet<_> = all.iter().copied().collect();
        assert_eq!(all.len(), 42);
        assert_eq!(unique.len(), 42);
        for kind in all {
            let item = item(kind, 0, 0, 0);
            assert!(
                item.fits(&[], None),
                "catalog footprint does not fit: {kind:?}"
            );
        }
        for kind in Category::Soft
            .items()
            .into_iter()
            .filter(|kind| kind.is_rug())
        {
            assert!(kind.is_rug());
        }
    }

    #[test]
    fn previous_layout_kind_names_still_load() {
        let old = r#"{"loft":[{"kind":"rug","x":2,"z":5,"rotation":0},{"kind":"shelf","x":0,"z":0,"rotation":0}] }"#;
        let layouts: Layouts = serde_json::from_str(old).unwrap();
        assert_eq!(layouts[&SceneId::Loft][0].kind, Rug);
        assert_eq!(layouts[&SceneId::Loft][1].kind, Shelf);
        assert!(valid(&layouts[&SceneId::Loft]));
    }
    #[test]
    fn roundtrip_all_scenes() {
        let root = std::env::temp_dir().join(format!("piggy-world-{}", std::process::id()));
        let mut layouts = presets(Style::Warm);
        layouts.get_mut(&SceneId::Garden).unwrap().pop();
        save(&root, &layouts).unwrap();
        assert_eq!(load(&root).unwrap(), layouts);
        save(&root, &presets(Style::Warm)).unwrap();
        assert_eq!(load(&root).unwrap(), presets(Style::Warm));
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn visitors_cancel_pickup_and_block_entry_until_departure() {
        let mut editor = Editor::default();
        editor.toggle();
        editor.selection = Some((Some(0), item(Tea, 3, 3, 0)));
        editor.sync(&Snapshot {
            has_visitors: true,
            ..default()
        });
        assert!(editor.locked && !editor.active && editor.selection.is_none());
        editor.toggle();
        assert!(!editor.active);
        editor.sync(&Snapshot {
            visitors: vec![
                serde_json::from_str(
                    r#"{"player_id":"1","name":"J","skin":"mint","action":"idle"}"#,
                )
                .unwrap(),
            ],
            ..default()
        });
        assert!(editor.locked);
        editor.sync(&Snapshot::default());
        assert!(!editor.active);
        editor.toggle();
        assert!(editor.active);
    }
    #[test]
    fn shortest_path_and_default_anchors() {
        let grid = Grid::new(&[item(Bed, 1, 0, 0)]);
        let path = grid.path(ivec2(0, 0), ivec2(5, 0)).unwrap();
        assert_eq!(path.len(), 15);
        assert!(path.iter().all(|&c| grid.open(c)));
        for def in &SCENES {
            assert!(valid(def.furniture));
            let grid = Grid::new(def.furniture);
            for &t in def.furniture {
                assert!(grid.approach(ivec2(8, 7), t).is_some(), "{t:?}");
            }
        }
    }
}
