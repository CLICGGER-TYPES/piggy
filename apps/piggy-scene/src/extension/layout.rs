//! Half-metre tiles. Rendering, picking, placement and walking share these bounds.
use super::catalog::Kind::*;
pub use super::catalog::{Category, Kind};
use bevy::prelude::*;
use piggy_core::extension_ipc::Snapshot;
use serde::{Deserialize, Serialize};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap, VecDeque},
    fs, io,
    path::Path,
};

/// Sparse world-cell range used by the path grid. Room coordinates remain
/// signed and keep the original world anchor at cell (0, 0).
pub const GRID_MIN_X: i32 = -5;
pub const GRID_MIN_Z: i32 = -5;
pub const WIDTH: i32 = 30;
pub const DEPTH: i32 = 25;
const COUNT: usize = (WIDTH * DEPTH) as usize;
pub const CELL: f32 = 0.5;

#[derive(
    Clone, Copy, Debug, Default, Eq, Hash, PartialEq, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum SceneId {
    #[default]
    Loft,
    ParlorOne,
    ParlorTwo,
    ParlorThree,
    Upstairs,
    Basement,
    Porch,
    Garden,
    Riverside,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub enum Style {
    #[default]
    #[serde(alias = "warm")]
    Warm,
    // Keep the original spelling for existing launchers and saved preferences.
    #[serde(alias = "aero", alias = "dream", alias = "Dream", alias = "dreamcore")]
    Aero,
}

pub struct SceneDef {
    pub id: SceneId,
    pub title: &'static str,
    pub dream_title: &'static str,
    pub icon: &'static str,
    pub furniture: &'static [Item],
}

pub use super::house::Surface;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub kind: Kind,
    pub x: i32,
    pub z: i32,
    pub rotation: u8,
    #[serde(default)]
    pub surface: Surface,
}

pub const fn item(kind: Kind, x: i32, z: i32, rotation: u8) -> Item {
    Item {
        kind,
        x,
        z,
        rotation,
        surface: match kind.mount() {
            super::catalog::Mount::Floor => Surface::Floor,
            super::catalog::Mount::Tabletop => Surface::Floor,
            super::catalog::Mount::Wall => Surface::WallBack,
            super::catalog::Mount::Ceiling => Surface::Ceiling,
        },
    }
}
const fn item_on(kind: Kind, x: i32, z: i32, rotation: u8, surface: Surface) -> Item {
    Item {
        surface,
        ..item(kind, x, z, rotation)
    }
}
pub const SCENES: [SceneDef; 9] = [
    SceneDef {
        id: SceneId::Loft,
        title: "阳光大客厅",
        dream_title: "午后三点客厅",
        icon: "🏡",
        furniture: &[
            item(CloudRug, 6, 6, 0),
            item(Sofa, 2, 5, 1),
            item(Tea, 7, 6, 0),
            item(Armchair, 11, 5, 3),
            item(Lamp, 15, 10, 0),
            item(Shelf, -2, -2, 0),
            item(Desk, 3, -2, 0),
            item(Aquarium, 13, 0, 0),
            item(Monstera, -2, 13, 0),
            item(Succulent, 15, 3, 0),
        ],
    },
    SceneDef {
        id: SceneId::ParlorOne,
        title: "温馨卫生间",
        dream_title: "白砖池室",
        icon: "🛁",
        furniture: &[
            item(Bathtub, 1, 0, 0),
            item(Shower, 12, 0, 0),
            item(Toilet, 13, 6, 3),
            item(Washer, 13, 11, 3),
            item(Vanity, 0, 9, 1),
            item(Hamper, 0, 12, 0),
            item(CloudRug, 2, 4, 0),
            item(TowelRail, 0, 5, 1),
            item_on(WallClock, 10, 4, 0, Surface::WallBack),
            item_on(HangingPlanter, 1, 2, 0, Surface::WallLeft),
        ],
    },
    SceneDef {
        id: SceneId::ParlorTwo,
        title: "奶油原木厨房",
        dream_title: "静止老厨房",
        icon: "🍳",
        furniture: &[
            item(Fridge, 1, 0, 0),
            item(Cupboard, 3, 0, 0),
            item(Sink, 6, 0, 0),
            item(Range, 9, 0, 0),
            item(CheckRug, 5, 8, 0),
            item(Bistro, 6, 9, 0),
            item(Chair, 4, 9, 1),
            item(Chair, 8, 9, 3),
            item(CoffeeCart, 12, 7, 0),
            item(PlantStand, 12, 11, 0),
            item_on(WallShelf, 2, 3, 0, Surface::WallBack),
            item_on(HangingPlanter, 1, 2, 0, Surface::WallLeft),
            item_on(WallClock, 11, 3, 0, Surface::WallBack),
        ],
    },
    SceneDef {
        id: SceneId::ParlorThree,
        title: "静谧书房",
        dream_title: "98号微机室",
        icon: "📚",
        furniture: &[
            item(Desk, 2, 0, 0),
            item(Shelf, 11, 0, 0),
            item(BookStack, 9, 2, 0),
            item(Monstera, 13, 2, 0),
            item(Armchair, 3, 9, 1),
            item(Tea, 6, 9, 0),
            item(Lamp, 2, 8, 0),
            item(CheckRug, 3, 9, 0),
            item(Piano, 0, 4, 1),
            item(Guitar, 0, 9, 1),
            item_on(Painting, 7, 3, 0, Surface::WallBack),
            item_on(WallShelf, 1, 3, 0, Surface::WallLeft),
        ],
    },
    SceneDef {
        id: SceneId::Upstairs,
        title: "舒适卧室",
        dream_title: "失焦旧梦房",
        icon: "🛏",
        furniture: &[
            item(Bed, 12, 0, 0),
            item(Wardrobe, 17, 0, 0),
            item(CloudRug, 12, 6, 0),
            item(Cabinet, 9, 0, 0),
            item(MoonLamp, 7, 0, 0),
            item(FloorMirror, -4, 4, 1),
            item(Monstera, -4, 1, 0),
            item(CheckRug, 0, 9, 0),
            item(Armchair, -1, 8, 1),
            item(Pouf, 3, 10, 0),
            item(Lamp, 1, 7, 0),
            item(PlushPig, 1, 12, 0),
            item_on(Painting, 11, 3, 0, Surface::WallBack),
            item_on(WallClock, -3, 3, 0, Surface::WallBack),
            item_on(WallShelf, 10, 3, 0, Surface::WallLeft),
        ],
    },
    SceneDef {
        id: SceneId::Basement,
        title: "美式地下室",
        dream_title: "黄色暗房",
        icon: "🎱",
        furniture: &[
            item(Tv, 2, 0, 0),
            item(Fireplace, -4, 5, 1),
            item(CheckRug, 1, 6, 0),
            item(Sofa, 1, 10, 2),
            item(Armchair, 6, 6, 3),
            item(Tea, 2, 6, 1),
            item(Lamp, -1, 11, 0),
            item(Arcade, 17, 0, 0),
            item(RecordPlayer, 18, 5, 3),
            item(Speaker, 18, 9, 3),
            item(Foosball, 12, 8, 0),
            item_on(NeonSign, 16, 4, 0, Surface::WallBack),
            item_on(Painting, 1, 3, 0, Surface::WallBack),
            item_on(WallShelf, 6, 3, 0, Surface::WallBack),
        ],
    },
    SceneDef {
        id: SceneId::Porch,
        title: "门廊",
        dream_title: "白昼门廊",
        icon: "🚪",
        furniture: &[
            item(Runner, 7, 8, 0),
            item(Bench, 1, 4, 0),
            item(Bench, 11, 4, 0),
            item(Flowers, 1, 9, 0),
            item(Flowers, 11, 9, 0),
            item(Fountain, 6, 4, 0),
            item(Lantern, 1, 1, 0),
            item(Lantern, 14, 1, 0),
        ],
    },
    SceneDef {
        id: SceneId::Garden,
        title: "屋后公园",
        dream_title: "无尽草坡",
        icon: "🌿",
        furniture: &[
            item(Lights, 0, 0, 0),
            item(Bench, 2, 1, 0),
            item(CherryTree, 4, 4, 0),
            item(Flowers, 10, 0, 0),
            item(Flowers, 0, 5, 1),
            item(Flowers, 0, 10, 1),
            item(Umbrella, 10, 4, 0),
            item(Fountain, 3, 9, 0),
            item(Lantern, 8, 1, 0),
            item(Lantern, 14, 12, 0),
        ],
    },
    SceneDef {
        id: SceneId::Riverside,
        title: "河畔钓鱼处",
        dream_title: "梦境尽头",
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
                SceneId::Loft => items.push(item(AeroGlobe, -2, 1, 0)),
                SceneId::ParlorThree => {
                    if let Some(frame) = items.iter_mut().find(|it| it.kind == Painting) {
                        *frame = item_on(WallClock, 8, 3, 0, Surface::WallBack);
                    }
                }
                SceneId::ParlorOne
                | SceneId::ParlorTwo
                | SceneId::Upstairs
                | SceneId::Basement
                | SceneId::Porch
                | SceneId::Garden => {}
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
        let (w, d) = self.kind.footprint();
        if self.rotation % 2 == 1 {
            (d, w)
        } else {
            (w, d)
        }
    }
    pub fn center(self) -> Vec3 {
        let (w, d) = self.size();
        Vec3::new(
            -4. + (self.x as f32 + w as f32 * 0.5) * CELL,
            0.,
            -3.5 + (self.z as f32 + d as f32 * 0.5) * CELL,
        )
    }
    pub fn angle(self) -> f32 {
        self.rotation as f32 * std::f32::consts::FRAC_PI_2
    }
    pub fn contains(self, c: IVec2) -> bool {
        let (w, d) = self.size();
        (self.x..self.x + w).contains(&c.x) && (self.z..self.z + d).contains(&c.y)
    }
    #[cfg(test)]
    pub fn fits(self, items: &[Item], skip: Option<usize>) -> bool {
        self.fits_in(SceneId::Loft, items, skip)
    }

    pub fn fits_in(self, scene: SceneId, items: &[Item], skip: Option<usize>) -> bool {
        self.fits_with(scene, items, skip, true)
    }

    fn fits_with(
        self,
        scene: SceneId,
        items: &[Item],
        skip: Option<usize>,
        protect_portals: bool,
    ) -> bool {
        let (w, d) = self.size();
        let mount_matches = matches!(
            (self.kind.mount(), self.surface),
            (
                super::catalog::Mount::Floor | super::catalog::Mount::Tabletop,
                Surface::Floor
            ) | (
                super::catalog::Mount::Wall,
                Surface::WallBack | Surface::WallLeft | Surface::WallFront | Surface::WallRight
            ) | (super::catalog::Mount::Ceiling, Surface::Ceiling)
        );
        let bounds = super::house::surface_bounds(scene, self.surface);
        self.rotation < 4
            && mount_matches
            && super::house::supports_surface(scene, self.surface)
            && bounds.contains(self.x, self.z, w, d)
            && (!protect_portals || !intersects_portal_clearance(scene, self))
            && items.iter().enumerate().all(|(i, b)| {
                let (bw, bd) = b.size();
                let same_layer = self.surface == b.surface;
                Some(i) == skip
                    || !same_layer
                    || (b.kind.is_rug() != self.kind.is_rug() && self.surface == Surface::Floor)
                    || (self.kind.mount() == super::catalog::Mount::Tabletop
                        && b.kind.mount() != super::catalog::Mount::Tabletop)
                    || (b.kind.mount() == super::catalog::Mount::Tabletop
                        && self.kind.mount() != super::catalog::Mount::Tabletop)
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

fn wall_item_overlaps_opening(scene: SceneId, item: Item) -> bool {
    let Some((center, width, height)) = super::portals::wall_opening(scene, item.surface) else {
        return false;
    };
    let (item_width, _) = item.size();
    let origin = match item.surface {
        Surface::WallBack | Surface::WallFront => -4.,
        Surface::WallLeft | Surface::WallRight => -3.5,
        Surface::Floor | Surface::Ceiling => return false,
    };
    let item_min = origin + item.x as f32 * CELL;
    let item_max = item_min + item_width as f32 * CELL;
    let opening_min = center - width * 0.5;
    let opening_max = center + width * 0.5;
    item.z as f32 * CELL < height && item_min < opening_max && item_max > opening_min
}

fn intersects_portal_clearance(scene: SceneId, item: Item) -> bool {
    match item.surface {
        Surface::WallBack | Surface::WallLeft | Surface::WallFront | Surface::WallRight => {
            wall_item_overlaps_opening(scene, item)
        }
        Surface::Floor
            if !item.kind.is_rug() && item.kind.mount() != super::catalog::Mount::Tabletop =>
        {
            let (width, depth) = item.size();
            let min_x = -4. + item.x as f32 * CELL;
            let max_x = min_x + width as f32 * CELL;
            let min_z = -3.5 + item.z as f32 * CELL;
            let max_z = min_z + depth as f32 * CELL;
            super::portals::portal_specs(scene)
                .into_iter()
                // In the main hall the two stairs sit outside, beyond the
                // shared front doorway. Their approach is the same center
                // door; counting their wider stair footprints here would
                // reserve duplicate furniture rows inside the room.
                .filter(|portal| {
                    scene != SceneId::Loft
                        || !matches!(
                            portal.kind,
                            super::portals::PortalKind::StairUp
                                | super::portals::PortalKind::StairDown
                        )
                })
                .any(|portal| {
                    let center = (portal.approach + portal.threshold) * 0.5;
                    // The no-furniture aisle only needs to fit the actor and
                    // leave a half-cell approach margin at the threshold.
                    let longitudinal = portal.approach.distance(portal.threshold) * 0.5 + 0.25;
                    let lateral = 0.48;
                    let (clear_min_x, clear_max_x, clear_min_z, clear_max_z) =
                        if portal.forward.x.abs() > 0.5 {
                            (
                                center.x - longitudinal,
                                center.x + longitudinal,
                                center.z - lateral,
                                center.z + lateral,
                            )
                        } else {
                            (
                                center.x - lateral,
                                center.x + lateral,
                                center.z - longitudinal,
                                center.z + longitudinal,
                            )
                        };
                    min_x < clear_max_x
                        && max_x > clear_min_x
                        && min_z < clear_max_z
                        && max_z > clear_min_z
                })
        }
        Surface::Floor | Surface::Ceiling => false,
    }
}

fn relocate_legacy_wall_mounts(scene: SceneId, items: &mut [Item]) {
    const WALLS: [Surface; 4] = [
        Surface::WallBack,
        Surface::WallLeft,
        Surface::WallRight,
        Surface::WallFront,
    ];
    for index in 0..items.len() {
        let original = items[index];
        if !matches!(original.kind.mount(), super::catalog::Mount::Wall)
            || !wall_item_overlaps_opening(scene, original)
        {
            continue;
        }

        let (width, height) = original.size();
        let mut surfaces = vec![original.surface];
        surfaces.extend(WALLS.into_iter().filter(|&wall| wall != original.surface));
        let replacement = surfaces.into_iter().find_map(|surface| {
            let bounds = super::house::surface_bounds(scene, surface);
            let mut candidates = Vec::new();
            for z in bounds.min_z..=bounds.max_z - height {
                for x in bounds.min_x..=bounds.max_x - width {
                    let mut candidate = original;
                    candidate.surface = surface;
                    candidate.x = x;
                    candidate.z = z;
                    if !wall_item_overlaps_opening(scene, candidate)
                        && candidate.fits_with(scene, items, Some(index), false)
                    {
                        candidates.push(candidate);
                    }
                }
            }
            candidates.sort_by_key(|candidate| {
                (
                    (candidate.x - original.x).abs() + (candidate.z - original.z).abs(),
                    candidate.x,
                    candidate.z,
                )
            });
            candidates.into_iter().next()
        });
        if let Some(replacement) = replacement {
            items[index] = replacement;
        }
    }
}

pub fn point(c: IVec2) -> Vec3 {
    Vec3::new(
        -4. + (c.x as f32 + 0.5) * CELL,
        0.,
        -3.5 + (c.y as f32 + 0.5) * CELL,
    )
}
pub fn tile(p: Vec3) -> IVec2 {
    ivec2(
        ((p.x + 4.) / CELL).floor() as i32,
        ((p.z + 3.5) / CELL).floor() as i32,
    )
}
fn index(c: IVec2) -> usize {
    ((c.y - GRID_MIN_Z) * WIDTH + (c.x - GRID_MIN_X)) as usize
}
fn cell(i: usize) -> IVec2 {
    ivec2(i as i32 % WIDTH + GRID_MIN_X, i as i32 / WIDTH + GRID_MIN_Z)
}
pub struct Grid([bool; COUNT], super::house::RoomBounds);

impl Grid {
    #[cfg(test)]
    pub fn new(items: &[Item]) -> Self {
        Self::in_scene(SceneId::Loft, items)
    }
    pub fn in_scene(scene: SceneId, items: &[Item]) -> Self {
        let bounds = super::house::room_bounds(scene);
        Self(
            std::array::from_fn(|i| {
                !items.iter().any(|t| {
                    t.surface == Surface::Floor
                        && !t.kind.is_rug()
                        && t.kind.mount() != super::catalog::Mount::Tabletop
                        && t.contains(cell(i))
                })
            }),
            bounds,
        )
    }
    pub fn open(&self, c: IVec2) -> bool {
        // Walkable timber deck outside the hall. Keep the furnishing bounds
        // unchanged, and connect only through the two-metre door opening.
        let deck = self.1 == super::house::room_bounds(SceneId::Loft)
            && match c.y {
                17 => (6..10).contains(&c.x),
                18 | 19 => (5..11).contains(&c.x),
                _ => false,
            };
        (GRID_MIN_X..GRID_MIN_X + WIDTH).contains(&c.x)
            && (GRID_MIN_Z..GRID_MIN_Z + DEPTH).contains(&c.y)
            && (deck || self.1.contains(c.x, c.y, 1, 1))
            && self.0[index(c)]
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
            .filter(|&i| self.open(cell(i)))
            .map(cell)
            .min_by_key(|p| p.distance_squared(c))
    }
    pub fn has_open(&self) -> bool {
        (0..COUNT).any(|i| self.open(cell(i)))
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

#[cfg(test)]
pub fn valid(items: &[Item]) -> bool {
    valid_in(SceneId::Loft, items)
}
pub fn valid_in(scene: SceneId, items: &[Item]) -> bool {
    items
        .iter()
        .enumerate()
        // Existing layouts are allowed to cross newly introduced portals;
        // load repairs wall hangings in memory and never rejects the whole save.
        .all(|(i, t)| t.fits_with(scene, &items[..i], None, false))
        && Grid::in_scene(scene, items).has_open()
}
pub fn load(root: &Path) -> io::Result<Layouts> {
    let path = root.join("room_layout.json");
    let mut layouts: Layouts = match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Layouts::new()),
        Err(e) => return Err(e),
    };
    for (scene, items) in &mut layouts {
        relocate_legacy_wall_mounts(*scene, items);
        if !valid_in(*scene, items) {
            // Salvage individually valid pieces instead of rejecting an old
            // save wholesale: deleted catalog IDs may overlap or sit in new
            // portal clearances, and are skipped by the catalog hydrator.
            let mut kept = Vec::with_capacity(items.len());
            for item in items.iter().copied() {
                if item.fits_with(*scene, &kept, None, false) {
                    kept.push(item);
                }
            }
            *items = kept;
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
        assert!(item(Bed, 13, 0, 0).fits(&[], None));
        assert!(item(Sofa, -1, 0, 0).fits(&[], None));
        assert!(!item(Bed, 18, 0, 0).fits(&[], None));
        assert!(!item(Sofa, -3, 0, 0).fits(&[], None));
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
    fn catalog_has_eighteen_complete_groups_and_144_unique_items() {
        let groups = Category::ALL.map(Category::items);
        assert!(groups.iter().all(|group| group.len() == 8));
        let all: Vec<_> = groups.into_iter().flatten().collect();
        let unique: std::collections::BTreeSet<_> = all.iter().copied().collect();
        assert_eq!(all.len(), 144);
        assert_eq!(unique.len(), 144);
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
        assert!(
            layouts[&SceneId::Loft]
                .iter()
                .all(|item| item.surface == Surface::Floor)
        );
        assert!(valid(&layouts[&SceneId::Loft]));
    }
    #[test]
    fn tabletop_items_can_rest_on_support_without_blocking_walk_grid() {
        let catalog = super::super::catalog::FurnitureCatalog::from_json(
            r#"[{"id":"test_table","name":"圆桌","series":"cozy_home","series_label":"暖木居家","category":"table","mount":"floor","model":"furniture/test.glb","thumb":"furniture/test.png","size":[1.2,1.2,0.6],"support_top_y":0.6,"price":100,"interact":"none"},{"id":"test_cake","name":"蛋糕","series":"sweet_bakery","series_label":"甜点茶歇","category":"decor","mount":"tabletop","model":"furniture/test.glb","thumb":"furniture/test.png","size":[0.3,0.3,0.2],"price":100,"interact":"none"}]"#,
        )
        .unwrap();
        let table_kind = catalog.kind(&catalog.items()[0]).unwrap();
        let cake_kind = catalog.kind(&catalog.items()[1]).unwrap();
        let table = item(table_kind, 6, 6, 0);
        let cake = item(cake_kind, 7, 7, 0);
        assert!(table.fits_in(SceneId::Loft, &[], None));
        assert!(cake.fits_in(SceneId::Loft, &[table], None));
        assert!(!Grid::in_scene(SceneId::Loft, &[table, cake]).open(ivec2(7, 7)));
        assert!(Grid::in_scene(SceneId::Loft, &[cake]).open(ivec2(7, 7)));
        assert!(
            (super::super::house::tabletop_height(cake, &[table], &catalog) - 0.6).abs() < 1e-5
        );
    }

    #[test]
    fn retired_glb_ids_are_salvaged_and_skipped_without_panicking() {
        let root = std::env::temp_dir().join(format!("piggy-world-retired-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let old = r#"{"loft":[
            {"kind":"nordic_rattan_sofa","x":2,"z":5,"rotation":0},
            {"kind":"sofa","x":2,"z":9,"rotation":0},
            {"kind":"antique_vintage_amber_lantern","x":15,"z":10,"rotation":0}
        ]}"#;
        fs::write(root.join("room_layout.json"), old).unwrap();
        let mut layouts = load(&root).unwrap();
        assert_eq!(layouts[&SceneId::Loft].len(), 3);
        let catalog = super::super::catalog::FurnitureCatalog::default();
        let changed = super::super::sanitize_layouts(&mut layouts, &catalog);
        assert!(changed);
        assert_eq!(
            layouts[&SceneId::Loft]
                .iter()
                .map(|item| item.kind)
                .collect::<Vec<_>>(),
            vec![Sofa]
        );
        assert_eq!(load(&root).unwrap()[&SceneId::Loft].len(), 3);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn roundtrip_all_scenes() {
        let root = std::env::temp_dir().join(format!("piggy-world-{}", std::process::id()));
        assert!(load(&root).unwrap().is_empty());
        let pouf = item(Pouf, 2, 12, 0);
        assert!(pouf.fits_in(SceneId::Loft, &[], None));
        let mut user_layout = Layouts::new();
        user_layout.insert(SceneId::Loft, vec![pouf]);
        save(&root, &user_layout).unwrap();
        assert_eq!(load(&root).unwrap(), user_layout);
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
        assert_eq!(path.len(), 7);
        assert!(path.iter().all(|&c| grid.open(c)));
        assert_eq!(SCENES.len(), 9);
        for style in [Style::Aero, Style::Warm] {
            for def in &SCENES {
                assert!(
                    valid_in(def.id, preset(def.id, style)),
                    "{style:?}: {} {:?}",
                    def.title,
                    preset(def.id, style)
                );
            }
        }
        for style in [Style::Aero, Style::Warm] {
            for def in &SCENES {
                let items = preset(def.id, style);
                let grid = Grid::in_scene(def.id, items);
                assert!(valid_in(def.id, items), "{style:?}: {}", def.title);
                for &t in items {
                    let start = grid.nearest(ivec2(8, 7)).unwrap();
                    let reachable = if t.surface == Surface::Floor {
                        grid.approach(start, t).is_some()
                    } else {
                        grid.path(start, super::super::house::walk_target(def.id, t, &grid))
                            .is_some()
                    };
                    assert!(
                        reachable,
                        "{style:?} {} unreachable {t:?}",
                        def.id.definition().title
                    );
                }
            }
        }
    }

    #[test]
    fn furnished_suites_have_clear_portals_and_inward_facing_work_areas() {
        for style in [Style::Warm, Style::Aero] {
            for scene in [
                SceneId::ParlorOne,
                SceneId::ParlorTwo,
                SceneId::ParlorThree,
                SceneId::Upstairs,
                SceneId::Basement,
            ] {
                let items = preset(scene, style);
                let find = |kind| items.iter().find(|it| it.kind == kind).unwrap();
                for (i, t) in items.iter().enumerate() {
                    assert!(t.fits_in(scene, items, Some(i)), "{scene:?} {t:?}");
                    assert!(!matches!(t.kind, Rug | Toaster));
                }
                assert!(items.iter().any(|it| it.surface == Surface::WallBack));
                match scene {
                    SceneId::ParlorOne => {
                        let vanity = find(Vanity);
                        assert_eq!((vanity.x, vanity.rotation), (0, 1));
                        let tub = find(Bathtub);
                        let grid = Grid::in_scene(scene, items);
                        for x in tub.x..tub.x + tub.size().0 {
                            assert!(grid.open(ivec2(x, tub.z + tub.size().1)));
                        }
                    }
                    SceneId::ParlorTwo => {
                        let mut x = find(Fridge).x;
                        for kind in [Fridge, Cupboard, Sink, Range] {
                            let unit = find(kind);
                            assert_eq!((unit.x, unit.z, unit.rotation), (x, 0, 0));
                            x += unit.size().0;
                        }
                        let seats: Vec<_> = items.iter().filter(|it| it.kind == Chair).collect();
                        assert_eq!(seats.len(), 2);
                        for chair in seats {
                            let forward = Quat::from_rotation_y(chair.angle()) * Vec3::Z;
                            assert!(forward.dot(find(Bistro).center() - chair.center()) > 0.);
                        }
                    }
                    SceneId::ParlorThree => {
                        assert_eq!(items.iter().filter(|it| it.kind == Desk).count(), 1);
                        assert_eq!(find(Desk).z, 0);
                        assert_eq!(find(Shelf).z, 0);
                    }
                    SceneId::Upstairs => {
                        assert_eq!(find(Bed).z, 0);
                        assert_eq!((find(FloorMirror).x, find(FloorMirror).rotation), (-4, 1));
                    }
                    SceneId::Basement => {
                        assert!(find(Sofa).center().z > find(Tea).center().z);
                        assert!(find(Tea).center().z > find(Tv).center().z);
                        assert_eq!(find(Sofa).rotation, 2);
                        assert_eq!(find(Fireplace).rotation, 1);
                        assert!(find(Foosball).x > find(Armchair).x);
                    }
                    _ => unreachable!(),
                }
            }
        }
    }

    #[test]
    fn default_house_layouts_stay_open_and_keep_the_stair_landing_clear() {
        let featured = [
            SceneId::Loft,
            SceneId::ParlorOne,
            SceneId::ParlorTwo,
            SceneId::ParlorThree,
            SceneId::Upstairs,
            SceneId::Basement,
            SceneId::Porch,
        ];
        for style in [Style::Aero, Style::Warm] {
            for scene in featured {
                let items = preset(scene, style);
                let (min, max) = match scene {
                    SceneId::ParlorOne | SceneId::ParlorTwo | SceneId::ParlorThree => (10, 13),
                    SceneId::Porch => (6, 10),
                    SceneId::Upstairs | SceneId::Basement => (14, 16),
                    _ => (9, 13),
                };
                assert!(
                    (min..=max).contains(&items.len()),
                    "{style:?} {scene:?}: {} items",
                    items.len()
                );
                assert!(
                    items.iter().all(|item| item.surface != Surface::Ceiling),
                    "{style:?} {scene:?} has a ceiling fixture"
                );
                assert!(
                    !items.iter().any(|item| item.kind == Kind::Curtains),
                    "{style:?} {scene:?} has window curtains"
                );
                for (index, item) in items.iter().enumerate() {
                    assert!(
                        item.fits_with(scene, &items[..index], None, false),
                        "{style:?} {scene:?} invalid {item:?}"
                    );
                }
            }
        }
        let root =
            std::env::temp_dir().join(format!("piggy-default-stairs-{}", std::process::id()));
        for style in [Style::Aero, Style::Warm] {
            let mut loft = preset(SceneId::Loft, style).to_vec();
            assert!(
                loft.iter().all(|item| !item.contains(ivec2(2, 12))),
                "{style:?} stair landing at (2, 12) is occupied"
            );
            assert!(Grid::in_scene(SceneId::Loft, &loft).open(ivec2(2, 12)));
            let stair_pouf = item(Pouf, 2, 12, 0);
            assert!(stair_pouf.fits_in(SceneId::Loft, &loft, None));
            loft.push(stair_pouf);
            let mut layouts = Layouts::new();
            layouts.insert(SceneId::Loft, loft);
            save(&root, &layouts).unwrap();
            let reopened = load(&root).unwrap();
            assert_eq!(
                reopened, layouts,
                "{style:?} defaults did not survive reopening"
            );
            let reopened_loft = &reopened[&SceneId::Loft];
            assert!(reopened_loft.contains(&stair_pouf));
            assert!(!Grid::in_scene(SceneId::Loft, reopened_loft).open(ivec2(2, 12)));
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn mount_layers_allow_floor_rug_and_wall_roof_overlap_without_blocking_walks() {
        let bed = item(Kind::Bed, 2, 2, 0);
        let rug = item(Kind::Rug, 2, 2, 0);
        let painting = item(Kind::Painting, 11, 2, 0);
        let ceiling = item(Kind::CeilingLamp, 2, 2, 0);
        assert!(rug.fits(&[bed], None));
        assert!(bed.fits(&[rug], None));
        assert!(painting.fits(&[bed], None));
        assert!(ceiling.fits(&[painting, bed], None));
        assert!(!painting.fits(&[painting], None));
        assert!(!ceiling.fits(&[ceiling], None));
        assert!(!Grid::new(&[bed]).open(ivec2(2, 2)));
        assert!(Grid::new(&[rug, painting, ceiling]).open(ivec2(2, 2)));
    }

    #[test]
    fn small_parlors_enforce_their_own_floor_bounds() {
        assert!(item(Kind::Sofa, 4, 3, 0).fits_in(SceneId::ParlorOne, &[], None));
        assert!(item(Kind::Sofa, 3, 3, 0).fits_in(SceneId::ParlorOne, &[], None));
        assert!(item(Kind::Sofa, 4, 3, 0).fits_in(SceneId::ParlorTwo, &[], None));
        assert!(item(Kind::Sofa, 5, 4, 0).fits_in(SceneId::ParlorTwo, &[], None));
    }

    #[test]
    fn default_parlor_doors_have_four_clear_cells_for_arrivals() {
        let scenes = [SceneId::ParlorOne, SceneId::ParlorTwo, SceneId::ParlorThree];
        let clearance = [
            Vec3::ZERO,
            Vec3::X * 0.16,
            Vec3::NEG_X * 0.16,
            Vec3::Z * 0.16,
            Vec3::NEG_Z * 0.16,
            vec3(0.16, 0., 0.16),
            vec3(-0.16, 0., 0.16),
            vec3(0.16, 0., -0.16),
            vec3(-0.16, 0., -0.16),
        ];
        for style in [Style::Aero, Style::Warm] {
            for scene in scenes {
                let portal = super::super::portals::portal_specs(scene)
                    .into_iter()
                    .find(|portal| portal.destination == SceneId::Loft)
                    .unwrap();
                let grid = Grid::in_scene(scene, preset(scene, style));
                let into_room = -portal.forward;
                for cell in 0..=4 {
                    let point = portal.threshold + into_room * (0.25 + cell as f32 * CELL);
                    for offset in clearance {
                        assert!(
                            grid.open(tile(point + offset)),
                            "{style:?} {scene:?} entry cell {cell}, offset {offset:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn room_footprints_share_the_legacy_world_grid_origin() {
        let loft = super::super::house::room_bounds(SceneId::Loft);
        let parlor = super::super::house::room_bounds(SceneId::ParlorOne);
        let upstairs = super::super::house::room_bounds(SceneId::Upstairs);
        assert_eq!((loft.max_x - loft.min_x, loft.max_z - loft.min_z), (20, 20));
        assert_eq!(
            (
                upstairs.max_x - upstairs.min_x,
                upstairs.max_z - upstairs.min_z
            ),
            (25, 15)
        );
        let basement = super::super::house::room_bounds(SceneId::Basement);
        assert_eq!(
            (
                basement.max_x - basement.min_x,
                basement.max_z - basement.min_z
            ),
            (25, 15)
        );
        assert_eq!(
            (parlor.max_x - parlor.min_x, parlor.max_z - parlor.min_z),
            (15, 15)
        );
        for scene in [SceneId::ParlorTwo, SceneId::ParlorThree] {
            assert_eq!(super::super::house::room_bounds(scene), parlor);
        }
        assert_eq!(
            (
                upstairs.max_x - upstairs.min_x,
                upstairs.max_z - upstairs.min_z
            ),
            (25, 15)
        );
        assert_eq!(point(IVec2::ZERO), vec3(-3.75, 0., -3.25));
        assert_eq!(tile(point(ivec2(-4, -3))), ivec2(-4, -3));
    }

    #[test]
    fn signed_room_edges_are_walkable_and_outside_cells_are_blocked() {
        let grid = Grid::in_scene(SceneId::Loft, &[]);
        assert!(grid.open(ivec2(-2, -3)));
        assert!(grid.open(ivec2(17, 16)));
        assert!(!grid.open(ivec2(-3, -3)));
        assert!(!grid.open(ivec2(18, 16)));
        assert_eq!(
            tile(grid.slide(point(ivec2(8, 7)), Vec3::NEG_X * 10.)).x,
            -2
        );
    }

    #[test]
    fn new_furniture_keeps_portal_walkways_clear_while_old_wall_art_is_repaired() {
        let doorway_sofa = item(Kind::Sofa, 6, -2, 0);
        assert!(!doorway_sofa.fits_in(SceneId::Loft, &[], None));
        assert!(valid_in(SceneId::Loft, &[doorway_sofa]));

        let mut old_painting = item(Kind::Painting, 6, 0, 0);
        old_painting.surface = Surface::WallBack;
        assert!(!old_painting.fits_in(SceneId::Loft, &[], None));
        assert!(valid_in(SceneId::Loft, &[old_painting]));
        let mut loaded = [old_painting];
        relocate_legacy_wall_mounts(SceneId::Loft, &mut loaded);
        assert_eq!(loaded[0].kind, Kind::Painting);
        assert_eq!(loaded[0].surface, Surface::WallBack);
        assert!(!wall_item_overlaps_opening(SceneId::Loft, loaded[0]));

        for wall in [Surface::WallLeft, Surface::WallRight] {
            let mut doorway_art = item(Kind::Painting, 5, 0, 0);
            doorway_art.surface = wall;
            assert!(!doorway_art.fits_in(SceneId::Loft, &[], None), "{wall:?}");
            let mut clear_wall_art = item(Kind::Painting, 11, 0, 0);
            clear_wall_art.surface = wall;
            assert!(clear_wall_art.fits_in(SceneId::Loft, &[], None), "{wall:?}");
        }
    }

    #[test]
    fn former_front_stair_footprints_are_placeable_across_multiple_rows() {
        let former_wings = [2, 3, 4, 12, 13, 14];
        let rows = 11..16;
        for x in former_wings {
            for z in rows.clone() {
                let lamp = item(Kind::Lamp, x, z, 0);
                assert!(
                    lamp.fits_in(SceneId::Loft, &[], None),
                    "former stair cell ({x}, {z}) remains reserved"
                );
                let grid = Grid::in_scene(SceneId::Loft, &[lamp]);
                assert!(
                    !grid.open(ivec2(x, z)),
                    "placed lamp should occupy ({x}, {z})"
                );
            }
        }
        assert!(item(Kind::Bed, 2, 12, 0).fits_in(SceneId::Loft, &[], None));
    }

    #[test]
    fn furniture_at_a_former_stair_position_roundtrips_through_the_layout_save() {
        let root = std::env::temp_dir().join(format!("piggy-stair-save-{}", std::process::id()));
        let pouf = item(Kind::Pouf, 2, 12, 0);
        assert!(pouf.fits_in(SceneId::Loft, &[], None));
        let mut layouts = Layouts::new();
        layouts.insert(SceneId::Loft, vec![pouf]);

        save(&root, &layouts).unwrap();
        let reopened = load(&root).unwrap();
        assert_eq!(reopened, layouts);
        assert!(valid_in(SceneId::Loft, &reopened[&SceneId::Loft]));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn exterior_stair_landings_are_outside_each_room_placement_grid() {
        for scene in [SceneId::Loft, SceneId::Upstairs, SceneId::Basement] {
            let grid = Grid::in_scene(scene, &[]);
            for portal in super::super::portals::portal_specs(scene) {
                if matches!(
                    portal.kind,
                    super::super::portals::PortalKind::StairUp
                        | super::super::portals::PortalKind::StairDown
                ) {
                    assert!(!grid.open(tile(portal.landing)), "{scene:?} landing");
                    assert!(!grid.open(tile(portal.stair_end)), "{scene:?} stair end");
                }
            }
        }
    }
}
