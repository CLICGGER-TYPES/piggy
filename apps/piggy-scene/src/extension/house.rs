//! Room to room travel and room specific placement surfaces.
//!
//! A doorway has one source of truth for both its visible model and its ray
//! hit volume.  The hit volume is deliberately broad enough to click the door
//! itself rather than a small floor tile below it.
use super::{
    layout::*,
    model::{Finish, Model, WallMotion, WallSurface},
    surface::Pattern,
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Surface {
    #[default]
    Floor,
    WallBack,
    WallLeft,
    WallFront,
    WallRight,
    Ceiling,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PlacementPoint {
    pub surface: Surface,
    pub x: i32,
    pub z: i32,
    pub rotation: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RoomBounds {
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
}

impl RoomBounds {
    pub const fn contains(self, x: i32, z: i32, width: i32, depth: i32) -> bool {
        x >= self.min_x && z >= self.min_z && x + width <= self.max_x && z + depth <= self.max_z
    }

    pub(super) fn world_edges(self) -> (f32, f32, f32, f32) {
        (
            -4. + self.min_x as f32 * CELL,
            -4. + self.max_x as f32 * CELL,
            -3.5 + self.min_z as f32 * CELL,
            -3.5 + self.max_z as f32 * CELL,
        )
    }
}

const FULL_ROOM: RoomBounds = RoomBounds {
    min_x: 0,
    max_x: 16,
    min_z: 0,
    max_z: 14,
};

/// Click bounds, furniture placement, pathfinding, and rendering share this
/// room footprint, expressed in the legacy signed half-metre grid.
pub fn room_bounds(scene: SceneId) -> RoomBounds {
    match scene {
        SceneId::Loft => RoomBounds {
            min_x: -2,
            max_x: 18,
            min_z: -3,
            max_z: 17,
        },
        SceneId::ParlorOne | SceneId::ParlorTwo | SceneId::ParlorThree => RoomBounds {
            min_x: 0,
            max_x: 15,
            min_z: 0,
            max_z: 15,
        },
        SceneId::Upstairs | SceneId::Basement => RoomBounds {
            min_x: -4,
            max_x: 21,
            min_z: 0,
            max_z: 15,
        },
        _ => FULL_ROOM,
    }
}

pub fn surface_bounds(scene: SceneId, surface: Surface) -> RoomBounds {
    let room = room_bounds(scene);
    match surface {
        Surface::Floor | Surface::Ceiling => room,
        Surface::WallBack | Surface::WallFront => RoomBounds {
            min_x: room.min_x,
            max_x: room.max_x,
            min_z: 0,
            max_z: 6,
        },
        Surface::WallLeft | Surface::WallRight => RoomBounds {
            min_x: room.min_z,
            max_x: room.max_z,
            min_z: 0,
            max_z: 6,
        },
    }
}

fn wall_surfaces(scene: SceneId) -> &'static [Surface] {
    const INTERIOR: &[Surface] = &[
        Surface::WallBack,
        Surface::WallLeft,
        Surface::WallFront,
        Surface::WallRight,
    ];
    match scene {
        SceneId::Loft
        | SceneId::ParlorOne
        | SceneId::ParlorTwo
        | SceneId::ParlorThree
        | SceneId::Upstairs
        | SceneId::Basement => INTERIOR,
        SceneId::Porch | SceneId::Garden | SceneId::Riverside => &[],
    }
}

pub fn supports_surface(scene: SceneId, surface: Surface) -> bool {
    match surface {
        Surface::Floor => true,
        Surface::Ceiling => matches!(
            scene,
            SceneId::Loft
                | SceneId::ParlorOne
                | SceneId::ParlorTwo
                | SceneId::ParlorThree
                | SceneId::Upstairs
                | SceneId::Basement
                | SceneId::Porch
        ),
        wall => wall_surfaces(scene).contains(&wall),
    }
}

fn surface_wall_hit(ray: Ray3d, scene: SceneId, surface: Surface) -> Option<(f32, Vec3)> {
    let (left, right, back, front) = room_bounds(scene).world_edges();
    let (point, normal) = match surface {
        Surface::WallBack => (vec3(0., 0., back), Vec3::Z),
        Surface::WallLeft => (vec3(left, 0., 0.), Vec3::X),
        Surface::WallFront => (vec3(0., 0., front), Vec3::NEG_Z),
        Surface::WallRight => (vec3(right, 0., 0.), Vec3::NEG_X),
        _ => return None,
    };
    // A cutaway wall must never intercept a decoration intended for the far side.
    if ray.direction.dot(normal) >= 0. {
        return None;
    }
    let distance = ray.intersect_plane(point, InfinitePlane3d::new(normal))?;
    let hit = ray.get_point(distance);
    (distance >= 0.
        && (0.0..=3.1).contains(&hit.y)
        && (left - 0.001..=right + 0.001).contains(&hit.x)
        && (back - 0.001..=front + 0.001).contains(&hit.z))
    .then_some((distance, hit))
}

const CEILING_PLANE: f32 = 3.08;

/// Keep the same grab point when picking up an existing item. A ray through
/// the top of a tall mesh can land several tiles beyond its base. Recenter
/// that ray on the original mounting plane before snapping to the grid.
pub fn grab_offset(
    item: Item,
    ray: Ray3d,
    items: &[Item],
    catalog: &super::catalog::FurnitureCatalog,
) -> Vec3 {
    use super::catalog::Mount;
    let y = match item.kind.mount() {
        Mount::Floor => 0.,
        Mount::Tabletop => tabletop_height(item, items, catalog),
        Mount::Ceiling => CEILING_PLANE,
        Mount::Wall => return Vec3::ZERO,
    };
    let (w, d) = item.size();
    let anchor = point(ivec2(item.x + w / 2, item.z + d / 2)) + Vec3::Y * y;
    ray.intersect_plane(anchor, InfinitePlane3d::new(Vec3::Y))
        .map_or(Vec3::ZERO, |distance| anchor - ray.get_point(distance))
}

/// Resolve the furniture's mount type against the room surfaces. The hit
/// point is quantized to the same half metre grid used by placement and save.
pub fn placement_surface(scene: SceneId, kind: Kind, ray: Ray3d) -> Option<PlacementPoint> {
    match kind.mount() {
        super::catalog::Mount::Floor => {
            let distance = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))?;
            if distance < 0. {
                return None;
            }
            let hit = ray.get_point(distance);
            let cell = tile(hit);
            Some(PlacementPoint {
                surface: Surface::Floor,
                x: cell.x,
                z: cell.y,
                rotation: 0,
            })
        }
        super::catalog::Mount::Tabletop => None,
        super::catalog::Mount::Wall => wall_surfaces(scene)
            .iter()
            .filter_map(|&surface| {
                surface_wall_hit(ray, scene, surface).map(|(d, p)| (d, surface, p))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, surface, hit)| {
                let x = match surface {
                    Surface::WallBack | Surface::WallFront => ((hit.x + 4.) / CELL).floor() as i32,
                    Surface::WallLeft | Surface::WallRight => ((hit.z + 3.5) / CELL).floor() as i32,
                    _ => unreachable!(),
                };
                let z = (hit.y / CELL).floor() as i32;
                PlacementPoint {
                    surface,
                    x,
                    z,
                    rotation: 0,
                }
            }),
        super::catalog::Mount::Ceiling => {
            if !supports_surface(scene, Surface::Ceiling) {
                return None;
            }
            let distance =
                ray.intersect_plane(Vec3::Y * CEILING_PLANE, InfinitePlane3d::new(Vec3::Y))?;
            if distance < 0. {
                return None;
            }
            let cell = tile(ray.get_point(distance));
            Some(PlacementPoint {
                surface: Surface::Ceiling,
                x: cell.x,
                z: cell.y,
                rotation: 0,
            })
        }
    }
}

/// Resolve a tabletop asset to the top of the floor furniture under the ray.
/// The returned cell is the support centre, which lets the caller centre the
/// new asset on a desk, table, cabinet, or other catalog-declared support.
pub fn tabletop_placement(
    scene: SceneId,
    kind: Kind,
    ray: Ray3d,
    items: &[Item],
    catalog: &super::catalog::FurnitureCatalog,
) -> Option<PlacementPoint> {
    if kind.mount() != super::catalog::Mount::Tabletop {
        return placement_surface(scene, kind, ray);
    }
    let mut best = None;
    for support in items.iter().copied().filter(|item| {
        item.surface == Surface::Floor
            && item.kind.mount() == super::catalog::Mount::Floor
            && !item.kind.is_rug()
    }) {
        let Some(top) = support_top_y(support.kind, catalog) else {
            continue;
        };
        let Some(distance) = ray.intersect_plane(vec3(0., top, 0.), InfinitePlane3d::new(Vec3::Y))
        else {
            continue;
        };
        if distance < 0. {
            continue;
        }
        let hit = ray.get_point(distance);
        if !support.contains(tile(hit)) {
            continue;
        }
        let center = support.center();
        if best.as_ref().is_none_or(|(old, _)| distance < *old) {
            best = Some((
                distance,
                PlacementPoint {
                    surface: Surface::Floor,
                    x: tile(center).x,
                    z: tile(center).y,
                    rotation: 0,
                },
            ));
        }
    }
    best.map(|(_, point)| point).or_else(|| {
        // A tabletop asset may still be placed on the floor when no support
        // is under the cursor. It remains a valid floor item at y = 0.
        let distance = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))?;
        (distance >= 0.).then(|| PlacementPoint {
            surface: Surface::Floor,
            x: tile(ray.get_point(distance)).x,
            z: tile(ray.get_point(distance)).y,
            rotation: 0,
        })
    })
}

/// Height of a catalog or legacy floor item that can support tabletop assets.
pub fn support_top_y(kind: Kind, catalog: &super::catalog::FurnitureCatalog) -> Option<f32> {
    if let Some(id) = kind.glb_id() {
        return catalog
            .items()
            .iter()
            .find(|entry| entry.id.as_str() == id)
            .and_then(|entry| entry.support_top_y);
    }
    Some(match kind {
        Kind::Tea => 0.42,
        Kind::Desk | Kind::DrawingTable | Kind::GamingDesk => 0.83,
        Kind::Bistro | Kind::DiningTable => 0.77,
        Kind::BarCounter | Kind::KitchenIsland => 0.90,
        Kind::CoffeeCart | Kind::TeaCart => 0.75,
        Kind::Cabinet | Kind::Nightstand => 0.55,
        _ => return None,
    })
}

pub fn tabletop_height(
    item: Item,
    items: &[Item],
    catalog: &super::catalog::FurnitureCatalog,
) -> f32 {
    let center = tile(item.center());
    items
        .iter()
        .copied()
        .filter(|support| {
            support.surface == Surface::Floor
                && support.kind.mount() == super::catalog::Mount::Floor
                && !support.kind.is_rug()
                && support.contains(center)
        })
        .find_map(|support| support_top_y(support.kind, catalog))
        .unwrap_or(0.)
}

/// Local Y bounds for the hand-built wall models. The Item z coordinate
/// describes the bottom edge of its reserved wall cells; offset the model's
/// origin so its visible bounds stay inside the room's 3m wall.
fn wall_model_bounds_y(kind: Kind) -> (f32, f32) {
    match kind {
        Kind::Painting => (1.24, 2.40),
        Kind::PigPortrait => (1.145, 2.455),
        Kind::WallClock => (1.325, 2.26),
        Kind::Curtains => (0.85, 2.595),
        Kind::HangingPlanter => (0.825, 2.35),
        Kind::WindChime => (1.325, 2.5),
        Kind::WallShelf => (1.02, 2.38),
        Kind::AirConditioner => (1.78, 2.435),
        Kind::NeonSign => (0.54, 1.26),
        _ => (0., 0.),
    }
}

fn wall_model_center_y(kind: Kind) -> f32 {
    let (min_y, max_y) = wall_model_bounds_y(kind);
    (min_y + max_y) * 0.5
}

/// Transform for all placed props, derived from the same room bounds as the
/// placement ray and validity checks.
pub fn item_pose(scene: SceneId, item: Item) -> Transform {
    let (width, height) = item.size();
    let (left, right, back, front) = room_bounds(scene).world_edges();
    let (position, wall_yaw) = match item.surface {
        Surface::Floor => (item.center(), 0.),
        Surface::Ceiling => (item.center() + Vec3::Y * 3.02, 0.),
        Surface::WallBack => (
            vec3(
                item.center().x,
                (item.z as f32 + height as f32 * 0.5) * CELL - wall_model_center_y(item.kind),
                back + 0.08,
            ),
            0.,
        ),
        Surface::WallLeft => (
            vec3(
                left + 0.08,
                (item.z as f32 + height as f32 * 0.5) * CELL - wall_model_center_y(item.kind),
                -3.5 + (item.x as f32 + width as f32 * 0.5) * CELL,
            ),
            std::f32::consts::FRAC_PI_2,
        ),
        Surface::WallFront => (
            vec3(
                item.center().x,
                (item.z as f32 + height as f32 * 0.5) * CELL - wall_model_center_y(item.kind),
                front - 0.08,
            ),
            std::f32::consts::PI,
        ),
        Surface::WallRight => (
            vec3(
                right - 0.08,
                (item.z as f32 + height as f32 * 0.5) * CELL - wall_model_center_y(item.kind),
                -3.5 + (item.x as f32 + width as f32 * 0.5) * CELL,
            ),
            -std::f32::consts::FRAC_PI_2,
        ),
    };
    let mut pose = Transform::from_translation(position)
        .with_rotation(Quat::from_rotation_y(wall_yaw + item.angle()));
    if scene == SceneId::ParlorTwo {
        // The freestanding cupboard and sink have different native heights.
        // Align their worktops with the range at 1.025 m.
        pose.scale.y = match item.kind {
            Kind::Cupboard => 1.025 / 1.375,
            Kind::Sink => 1.025 / 0.905,
            _ => 1.,
        };
    }
    // The larger suites have space for an area rug under the whole group.
    match (scene, item.kind) {
        (SceneId::Upstairs, Kind::CloudRug) => pose.scale = vec3(1.6, 1., 1.5),
        (SceneId::Basement, Kind::CheckRug) => pose.scale = vec3(1.54, 1., 1.64),
        _ => {}
    }
    pose
}

/// GLB wall pivots are authored at their top edge. Keep their visible bottom
/// aligned with the same half-metre wall cells used by legacy furniture.
pub fn furniture_pose(
    scene: SceneId,
    item: Item,
    items: &[Item],
    catalog: &super::catalog::FurnitureCatalog,
) -> Transform {
    let mut pose = item_pose(scene, item);
    if item.kind.mount() == super::catalog::Mount::Wall
        && let Some(id) = item.kind.glb_id()
        && let Some(entry) = catalog.items().iter().find(|entry| entry.id.as_str() == id)
    {
        pose.translation.y = item.z as f32 * CELL + entry.size[2];
    } else if item.kind.mount() == super::catalog::Mount::Tabletop {
        pose.translation.y = tabletop_height(item, items, catalog);
    }
    pose
}

/// A rebuilt GLB can be visible before its mesh children acquire Prop IDs.
/// Test its authored local bounds with the very same pivot as the renderer.
pub fn catalog_hit(
    scene: SceneId,
    ray: Ray3d,
    items: &[Item],
    catalog: &super::catalog::FurnitureCatalog,
) -> Option<(usize, f32)> {
    use super::catalog::Mount;
    use bevy::{picking::mesh_picking::ray_cast::ray_aabb_intersection_3d, shape::Aabb3d};
    items
        .iter()
        .copied()
        .enumerate()
        .filter_map(|(i, item)| {
            let id = item.kind.glb_id()?;
            let entry = catalog
                .items()
                .iter()
                .find(|entry| entry.id.as_str() == id)?;
            let [width, depth, height] = entry.size;
            let half = vec3(width, height, depth) * 0.5;
            let center = match item.kind.mount() {
                Mount::Floor | Mount::Tabletop => Vec3::Y * half.y,
                Mount::Ceiling => -Vec3::Y * half.y,
                Mount::Wall => vec3(0., -half.y, half.z),
            };
            let pose = furniture_pose(scene, item, items, catalog);
            ray_aabb_intersection_3d(ray, &Aabb3d::new(center, half), &pose.compute_affine())
                .map(|distance| (i, distance))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

pub fn walk_target(scene: SceneId, item: Item, grid: &Grid) -> IVec2 {
    let bounds = room_bounds(scene);
    let (width, depth) = item.size();
    let (target, inward) = match item.surface {
        Surface::Floor | Surface::Ceiling => return ivec2(item.x + width / 2, item.z + depth / 2),
        Surface::WallBack => (ivec2(item.x + width / 2, bounds.min_z + 1), IVec2::Y),
        Surface::WallFront => (ivec2(item.x + width / 2, bounds.max_z - 2), IVec2::NEG_Y),
        Surface::WallLeft => (ivec2(bounds.min_x + 1, item.x + width / 2), IVec2::X),
        Surface::WallRight => (ivec2(bounds.max_x - 2, item.x + width / 2), IVec2::NEG_X),
    };
    // A wall fixture can hang over a desk, bath or headboard. Stand just
    // in front of the furniture, never inside its footprint.
    (0..=4)
        .map(|n| target + inward * n)
        .find(|&c| grid.open(c))
        .unwrap_or(target)
}

#[allow(clippy::too_many_arguments)]
fn draw_room_wall(
    model: &mut Model,
    axis_x: bool,
    edge: f32,
    along_min: f32,
    along_max: f32,
    opening: Option<(f32, f32, f32)>,
    color: u32,
    surface: WallSurface,
) {
    let mark = model.mark();
    const WALL_THICKNESS: f32 = 0.16;
    const WALL_HEIGHT: f32 = 3.1;
    let span = along_max - along_min;
    let build = |start: f32, length: f32, y: f32, height: f32, finish: u32, model: &mut Model| {
        if length <= 0.02 || height <= 0.02 {
            return;
        }
        let along_center = start + length * 0.5;
        let p = if axis_x {
            vec3(along_center, y, edge)
        } else {
            vec3(edge, y, along_center)
        };
        let size = if axis_x {
            vec3(length, height, WALL_THICKNESS)
        } else {
            vec3(WALL_THICKNESS, height, length)
        };
        let finish = if model.aero && model.basement {
            Finish::Map(
                0xffffff,
                Pattern::Wallpaper((length / 0.32).round().max(1.) as u8),
            )
        } else {
            Finish::Matte(finish)
        };
        model.block_no_shadow(p, size, 0.045, finish);
    };
    let Some((opening_center, opening_width, opening_height)) = opening else {
        build(
            along_min,
            span,
            WALL_HEIGHT * 0.5,
            WALL_HEIGHT,
            color,
            model,
        );
        model.wall_since(mark, WallMotion::Shell(surface));
        return;
    };
    {
        let start = opening_center - opening_width * 0.5;
        for (segment_start, segment_end) in wall_segments(
            along_min,
            along_max,
            Some((opening_center, opening_width, opening_height)),
        ) {
            build(
                segment_start,
                segment_end - segment_start,
                WALL_HEIGHT * 0.5,
                WALL_HEIGHT,
                color,
                model,
            );
        }
        model.wall_since(mark, WallMotion::Shell(surface));
        let header = model.mark();
        build(
            start,
            opening_width,
            (opening_height + WALL_HEIGHT) * 0.5,
            WALL_HEIGHT - opening_height,
            color,
            model,
        );
        model.wall_since(header, WallMotion::Detail(surface));
    }
}

fn wall_segments(
    along_min: f32,
    along_max: f32,
    opening: Option<(f32, f32, f32)>,
) -> Vec<(f32, f32)> {
    let Some((center, width, _)) = opening else {
        return vec![(along_min, along_max)];
    };
    let cut_start = (center - width * 0.5).clamp(along_min, along_max);
    let cut_end = (center + width * 0.5).clamp(along_min, along_max);
    [(along_min, cut_start), (cut_end, along_max)]
        .into_iter()
        .filter(|(start, end)| *end - *start > 0.02)
        .collect()
}

fn draw_wall_baseboard(
    model: &mut Model,
    axis_x: bool,
    edge: f32,
    along_min: f32,
    along_max: f32,
    opening: Option<(f32, f32, f32)>,
    trim: u32,
) {
    for (start, end) in wall_segments(along_min, along_max, opening) {
        let center = (start + end) * 0.5;
        let (position, size) = if axis_x {
            (
                vec3(center, 0.12, edge + 0.1),
                vec3(end - start, 0.24, 0.12),
            )
        } else {
            let side = if edge < 0.0 { 1.0 } else { -1.0 };
            (
                vec3(edge + side * 0.1, 0.12, center),
                vec3(0.12, 0.24, end - start),
            )
        };
        model.block_no_shadow(position, size, 0.025, trim);
    }
}

fn draw_room_shell(model: &mut Model, scene: SceneId, wall: u32, trim: u32, floor: u32) {
    let bounds = room_bounds(scene);
    let (left, right, back, front) = bounds.world_edges();
    let width = right - left;
    let depth = front - back;
    let center_x = (left + right) * 0.5;
    let center_z = (back + front) * 0.5;
    model.block(
        vec3(center_x, -0.075, center_z),
        vec3(width, 0.15, depth),
        0.045,
        floor,
    );
    if model.aero {
        // One shared face per floor keeps the grout flush with rugs and avoids
        // hundreds of individual tile meshes, including slivers at the edges.
        model.block(
            vec3(center_x, 0.012, center_z),
            vec3(width, 0.024, depth),
            0.008,
            Finish::Map(0xffffff, Pattern::RoomFloor(scene)),
        );
    } else {
        let plank_shades = if scene == SceneId::Basement {
            [0x463129, 0x52392f, 0x3e2c26, 0x594033]
        } else {
            [0xdca66f, 0xe6b77f, 0xd49a63, 0xe3b77f]
        };
        for (row, (row_z, row_depth)) in floor_plank_rows(back, front).enumerate() {
            let mut plank_x = left + 0.01;
            let mut segment = 0;
            while plank_x < right - 0.01 {
                let length = (if row % 2 == 0 { 1.46_f32 } else { 1.11_f32 }).min(right - plank_x);
                let shade = plank_shades[(row + segment) % plank_shades.len()];
                model.block(
                    vec3(plank_x + length * 0.5, 0.012, row_z),
                    vec3(
                        (length - 0.006).max(0.02),
                        0.024,
                        (row_depth - 0.006).max(0.02),
                    ),
                    0.008,
                    shade,
                );
                plank_x += length;
                segment += 1;
            }
        }
    }
    let opening = |surface| super::portals::wall_opening(scene, surface);
    draw_room_wall(
        model,
        true,
        back,
        left,
        right,
        opening(Surface::WallBack),
        wall,
        WallSurface::Back,
    );
    draw_room_wall(
        model,
        false,
        left,
        back,
        front,
        opening(Surface::WallLeft),
        wall,
        WallSurface::Left,
    );
    draw_room_wall(
        model,
        false,
        right,
        back,
        front,
        opening(Surface::WallRight),
        wall,
        WallSurface::Right,
    );
    draw_room_wall(
        model,
        true,
        front,
        left,
        right,
        opening(Surface::WallFront),
        wall,
        WallSurface::Front,
    );
    if model.aero && matches!(scene, SceneId::ParlorOne | SceneId::ParlorTwo) {
        let (height, rows) = if scene == SceneId::ParlorOne {
            (1.35, 5)
        } else {
            (0.93, 3)
        };
        for (wall, face, edge, start, end, normal) in [
            (
                Surface::WallBack,
                WallSurface::Back,
                back,
                left,
                right,
                Vec3::Z,
            ),
            (
                Surface::WallFront,
                WallSurface::Front,
                front,
                left,
                right,
                Vec3::NEG_Z,
            ),
            (
                Surface::WallLeft,
                WallSurface::Left,
                left,
                back,
                front,
                Vec3::X,
            ),
            (
                Surface::WallRight,
                WallSurface::Right,
                right,
                back,
                front,
                Vec3::NEG_X,
            ),
        ] {
            let mark = model.mark();
            for (a, b) in wall_segments(start, end, opening(wall)) {
                let along = (a + b) * 0.5;
                let length = b - a;
                let (pos, size) = if normal.z != 0. {
                    (vec3(along, height * 0.5, edge), vec3(length, height, 0.032))
                } else {
                    (vec3(edge, height * 0.5, along), vec3(0.032, height, length))
                };
                let columns = (length * rows as f32 / height).round().max(1.) as u8;
                model.block_no_shadow(
                    pos + normal * 0.093,
                    size,
                    0.008,
                    Finish::Map(0xffffff, Pattern::TileWall(columns, rows)),
                );
            }
            model.wall_since(mark, WallMotion::Detail(face));
        }
    }
    // Keep low trim out of every door threshold so it cannot cross the
    // casing, sill or walking surface.
    let mark = model.mark();
    draw_wall_baseboard(
        model,
        true,
        back,
        left,
        right,
        opening(Surface::WallBack),
        trim,
    );
    model.wall_since(mark, WallMotion::Detail(WallSurface::Back));
    let mark = model.mark();
    draw_wall_baseboard(
        model,
        false,
        left,
        back,
        front,
        opening(Surface::WallLeft),
        trim,
    );
    model.wall_since(mark, WallMotion::Detail(WallSurface::Left));
    let mark = model.mark();
    draw_wall_baseboard(
        model,
        false,
        right,
        back,
        front,
        opening(Surface::WallRight),
        trim,
    );
    model.wall_since(mark, WallMotion::Detail(WallSurface::Right));
    let mark = model.mark();
    draw_wall_baseboard(
        model,
        true,
        front,
        left,
        right,
        opening(Surface::WallFront),
        trim,
    );
    model.wall_since(mark, WallMotion::Detail(WallSurface::Front));
    let mark = model.mark();
    model.block_no_shadow(
        vec3(center_x, 3.03, back + 0.16),
        vec3(width, 0.16, 0.16),
        0.06,
        trim,
    );
    model.wall_since(mark, WallMotion::Detail(WallSurface::Back));
}

fn floor_plank_rows(back: f32, front: f32) -> impl Iterator<Item = (f32, f32)> {
    let rows = ((front - back) / 0.34).ceil().max(0.) as usize;
    (0..rows)
        .map(move |row| {
            let start = back + row as f32 * 0.34;
            let depth = (front - start).min(0.336);
            (start + depth * 0.5, depth)
        })
        .take_while(|(_, depth)| *depth > 0.02)
}

pub fn draw_small_room(model: &mut Model, scene: SceneId) {
    let (wall, trim, floor) = match (scene, model.aero) {
        (SceneId::ParlorOne, true) => (0xeaf6f7, 0x94bbbf, 0xeae7d9),
        (SceneId::ParlorTwo, true) => (0xf1edda, 0x9eb9ab, 0xe5e1d1),
        (SceneId::ParlorThree, true) => (0xe4e4de, 0x929cac, 0xc7c0d1),
        (SceneId::ParlorOne, false) => (0xf2d9bd, 0xa77454, 0xf4c98c),
        (SceneId::ParlorTwo, false) => (0xd8e3cf, 0x67866c, 0xd1ad78),
        (SceneId::ParlorThree, false) => (0xdad5f0, 0x7772a3, 0xd7b68b),
        _ => return,
    };
    draw_room_shell(model, scene, wall, trim, floor);
}

pub fn draw_room_details(model: &mut Model, scene: SceneId) {
    match scene {
        SceneId::ParlorOne | SceneId::ParlorTwo | SceneId::ParlorThree => {
            draw_small_room(model, scene)
        }
        SceneId::Loft if model.aero => draw_room_shell(model, scene, 0xe5e4d8, 0xb9c7be, 0xeae7d9),
        SceneId::Loft => draw_room_shell(model, scene, 0xf0e8dc, 0x8d6849, 0xa67e54),
        SceneId::Upstairs if model.aero => {
            draw_room_shell(model, scene, 0xdedbea, 0x929cac, 0x777b89)
        }
        SceneId::Upstairs => draw_room_shell(model, scene, 0xf3eadd, 0xb08b67, 0xe0bf91),
        SceneId::Basement if model.aero => {
            // Preserve the classic Level 0 look independently of the house palette.
            draw_room_shell(model, scene, 0xdbd093, 0x9e9a70, 0xcfc382);
        }
        SceneId::Basement => {
            draw_room_shell(model, scene, 0x68443a, 0x3d2b27, 0x49352c);
            draw_basement_brickwork(model, scene);
        }
        SceneId::Porch => {
            model.block(
                vec3(0., -0.075, 0.),
                vec3(8., 0.15, 7.),
                0.045,
                if model.aero { 0xbfc2c0 } else { 0xd4c2a5 },
            );
            for row in 0..9 {
                let z = -3.1 + row as f32 * 0.76;
                for column in 0..8 {
                    let x = -3.5 + column as f32 * 1.0 + if row % 2 == 0 { 0. } else { 0.5 };
                    if x - 0.48 >= -3.95 && x + 0.48 <= 3.95 {
                        model.block(
                            vec3(x, 0.012, z),
                            vec3(0.94, 0.024, 0.7),
                            0.035,
                            if model.aero {
                                if (row + column) % 2 == 0 {
                                    0xe4e4df
                                } else {
                                    0xd3d5d6
                                }
                            } else if (row + column) % 2 == 0 {
                                0xe5d2b0
                            } else {
                                0xd9c39f
                            },
                        );
                    }
                }
            }
            for x in [-3.68, 3.68] {
                for z in [-2.8, 0., 2.8] {
                    model.block(
                        vec3(x, 0.34, z),
                        vec3(0.12, 0.68, 0.12),
                        0.035,
                        if model.aero { 0xf3f4f3 } else { 0x92704e },
                    );
                }
                for (a, b) in [(-2.8, 0.), (0., 2.8)] {
                    model.block(
                        vec3(x, 0.54, (a + b) * 0.5),
                        vec3(0.1, 0.1, b - a - 0.12),
                        0.035,
                        if model.aero { 0xf3f4f3 } else { 0xb08862 },
                    );
                }
                model.block(
                    vec3(x, 0.22, 0.),
                    vec3(0.12, 0.08, 6.0),
                    0.025,
                    if model.aero { 0xf3f4f3 } else { 0xa88965 },
                );
            }
        }
        _ => {}
    }
}

fn draw_basement_brickwork(model: &mut Model, scene: SceneId) {
    let (left, _, back, _) = room_bounds(scene).world_edges();
    let mark = model.mark();
    let colors = [0xa5533d, 0x934936, 0xb26045, 0x874332];
    for row in 0..9 {
        let y = 0.52 + row as f32 * 0.28;
        let offset = if row % 2 == 0 { 0.0 } else { 0.38 };
        for column in 0..17 {
            let x = left + 0.45 + column as f32 * 0.76 + offset;
            // Keep the brick face out of the stair opening in the back wall.
            if (2.5 - 1.2..2.5 + 1.2).contains(&x) || x > 6.2 {
                continue;
            }
            model.block_no_shadow(
                vec3(x, y, back + 0.105),
                vec3(0.70, 0.22, 0.045),
                0.012,
                colors[(row + column) % colors.len()],
            );
        }
    }
    model.wall_since(mark, WallMotion::Detail(WallSurface::Back));
}

pub use super::portals::{draw_portals, portal_target};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floor_planks_stop_at_each_room_front_edge() {
        for scene in [
            SceneId::Loft,
            SceneId::ParlorOne,
            SceneId::ParlorTwo,
            SceneId::Upstairs,
            SceneId::Basement,
        ] {
            let (_, _, back, front) = room_bounds(scene).world_edges();
            let rows: Vec<_> = floor_plank_rows(back, front).collect();
            assert!(!rows.is_empty());
            assert!(rows.iter().all(|(center, depth)| {
                center - depth * 0.5 >= back - 1e-5 && center + depth * 0.5 <= front + 1e-5
            }));
        }
    }
    #[test]
    fn wall_baseboards_stop_at_portal_thresholds() {
        assert_eq!(
            wall_segments(-5.0, 5.0, Some((0.0, 2.0, 2.45))),
            vec![(-5.0, -1.0), (1.0, 5.0)]
        );
        for scene in [
            SceneId::Loft,
            SceneId::ParlorOne,
            SceneId::ParlorTwo,
            SceneId::ParlorThree,
            SceneId::Upstairs,
            SceneId::Basement,
            SceneId::Porch,
        ] {
            let bounds = room_bounds(scene);
            let (left, right, back, front) = bounds.world_edges();
            for surface in [Surface::WallBack, Surface::WallLeft, Surface::WallRight] {
                let Some((center, width, height)) =
                    super::super::portals::wall_opening(scene, surface)
                else {
                    continue;
                };
                let (min, max) = match surface {
                    Surface::WallBack | Surface::WallFront => (left, right),
                    Surface::WallLeft | Surface::WallRight => (back, front),
                    Surface::Floor | Surface::Ceiling => unreachable!(),
                };
                for (start, end) in wall_segments(min, max, Some((center, width, height))) {
                    assert!(
                        end <= center - width * 0.5 + 1e-5 || start >= center + width * 0.5 - 1e-5
                    );
                }
            }
        }
    }

    #[test]
    fn ceiling_mounts_share_the_roof_anchor_for_downward_models() {
        for kind in [
            Kind::CeilingLamp,
            Kind::Chandelier,
            Kind::PendantLamp,
            Kind::CeilingFan,
            Kind::PaperLantern,
            Kind::StarProjector,
        ] {
            let mounted = item(kind, 4, 4, 0);
            assert_eq!(mounted.surface, Surface::Ceiling);
            assert_eq!(item_pose(SceneId::Loft, mounted).translation.y, 3.02);
        }
    }

    #[test]
    fn wall_mounts_fit_their_visible_bounds_inside_three_metre_walls() {
        let fixtures = [
            (Kind::Painting, 4, 3),
            (Kind::PigPortrait, 3, 3),
            (Kind::WallClock, 2, 2),
            (Kind::Curtains, 5, 4),
            (Kind::HangingPlanter, 4, 4),
            (Kind::WindChime, 2, 3),
            (Kind::WallShelf, 3, 3),
            (Kind::AirConditioner, 3, 2),
            (Kind::NeonSign, 3, 2),
        ];
        assert_eq!(surface_bounds(SceneId::Loft, Surface::WallBack).max_z, 6);
        for (kind, width, height) in fixtures {
            let (model_min, model_max) = wall_model_bounds_y(kind);
            let mut item = item(kind, 11, 0, 0);
            item.surface = Surface::WallBack;
            assert_eq!(item.size(), (width, height), "{kind:?}");
            assert!(item.fits_in(SceneId::Loft, &[], None), "{kind:?}");
            let root = item_pose(SceneId::Loft, item).translation.y;
            let intended_center = item.size().1 as f32 * CELL * 0.5;
            assert!((root + wall_model_center_y(kind) - intended_center).abs() < 1e-5);
            let rendered_bottom = root + model_min;
            let rendered_top = root + model_max;
            assert!(rendered_bottom >= 0., "{kind:?} bottom {rendered_bottom}");
            assert!(
                rendered_top <= item.size().1 as f32 * CELL,
                "{kind:?} top {rendered_top}"
            );
        }

        let side_item = item(Kind::Painting, 11, 0, 0);
        assert!(side_item.fits_in(SceneId::Loft, &[], None));
        let mut side_item = side_item;
        side_item.surface = Surface::WallLeft;
        assert!(side_item.fits_in(SceneId::Loft, &[], None));
        assert!((item_pose(SceneId::Loft, side_item).rotation * Vec3::Z).dot(Vec3::X) > 0.99);
    }

    #[test]
    fn legacy_wall_and_ceiling_mounts_survive_expansion_and_portal_overlap() {
        let mut back_painting = item(Kind::Painting, 6, 2, 0);
        back_painting.surface = Surface::WallBack;
        let mut left_painting = item(Kind::Painting, 2, 2, 0);
        left_painting.surface = Surface::WallLeft;
        let ceiling_lamp = item(Kind::CeilingLamp, 6, 6, 0);
        let saved = [back_painting, left_painting, ceiling_lamp];

        // The old back-wall coordinates overlap the new main-hall passage.
        // Existing entries remain valid and mounted; only the room shell is cut.
        assert!(super::super::layout::valid_in(SceneId::Loft, &saved));
        let bounds = room_bounds(SceneId::Loft);
        assert!(
            (item_pose(SceneId::Loft, back_painting).translation.z - (-5. + 0.08)).abs() < 1e-5
        );
        assert!(
            (item_pose(SceneId::Loft, left_painting).translation.x - (-5. + 0.08)).abs() < 1e-5
        );
        assert_eq!(item_pose(SceneId::Loft, ceiling_lamp).translation.y, 3.02);
        assert_eq!(bounds.min_x, -2);
    }

    #[test]
    fn tabletop_assets_snap_to_legacy_support_and_fall_back_to_floor() {
        let catalog = super::super::catalog::FurnitureCatalog::default();
        let tabletop = Kind::Glb(
            super::super::catalog::FurnitureKey::with_layout(
                "test_tabletop",
                1,
                1,
                super::super::catalog::Mount::Tabletop,
            )
            .unwrap(),
        );
        let support = item(Kind::Tea, 6, 6, 0);
        let placed = item(tabletop, 6, 6, 0);
        assert!((tabletop_height(placed, &[support], &catalog) - 0.42).abs() < 1e-5);
        assert_eq!(tabletop_height(placed, &[], &catalog), 0.);
    }
}
