//! Room to room travel and room specific placement surfaces.
//!
//! A doorway has one source of truth for both its visible model and its ray
//! hit volume.  The hit volume is deliberately broad enough to click the door
//! itself rather than a small floor tile below it.
use super::{Game, layout::*, model::Model};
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

#[derive(Clone, Copy, Debug)]
struct Portal {
    destination: SceneId,
    x: f32,
    z: f32,
    kind: PortalKind,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PortalKind {
    Door,
    StairUp,
    StairDown,
    Outdoor,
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

    fn world_edges(self) -> (f32, f32, f32, f32) {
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
    max_x: WIDTH,
    min_z: 0,
    max_z: DEPTH,
};

/// Click bounds and floor rendering use the same tile rectangle. The small
/// rooms are intentionally different footprints, not scaled copies of Loft.
pub fn room_bounds(scene: SceneId) -> RoomBounds {
    match scene {
        SceneId::ParlorOne => RoomBounds {
            min_x: 4,
            max_x: 12,
            min_z: 3,
            max_z: 11,
        },
        SceneId::ParlorTwo => RoomBounds {
            min_x: 3,
            max_x: 13,
            min_z: 4,
            max_z: 10,
        },
        SceneId::ParlorThree => RoomBounds {
            min_x: 5,
            max_x: 11,
            min_z: 2,
            max_z: 12,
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
    const INTERIOR: &[Surface] = &[Surface::WallBack, Surface::WallLeft];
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
    let distance = ray.intersect_plane(point, InfinitePlane3d::new(normal))?;
    let hit = ray.get_point(distance);
    (distance >= 0.).then_some((distance, hit))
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
                ray.intersect_plane(vec3(0., 3.08, 0.), InfinitePlane3d::new(Vec3::Y))?;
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
    Transform::from_translation(position)
        .with_rotation(Quat::from_rotation_y(wall_yaw + item.angle()))
}

pub fn walk_target(scene: SceneId, item: Item) -> IVec2 {
    let bounds = room_bounds(scene);
    let (width, depth) = item.size();
    match item.surface {
        Surface::Floor => ivec2(item.x + width / 2, item.z + depth / 2),
        Surface::Ceiling => ivec2(item.x + width / 2, item.z + depth / 2),
        Surface::WallBack => ivec2(item.x + width / 2, bounds.min_z + 1),
        Surface::WallFront => ivec2(item.x + width / 2, bounds.max_z - 2),
        Surface::WallLeft => ivec2(bounds.min_x + 1, item.x + width / 2),
        Surface::WallRight => ivec2(bounds.max_x - 2, item.x + width / 2),
    }
}

pub fn draw_small_room(model: &mut Model, scene: SceneId) {
    if !matches!(
        scene,
        SceneId::ParlorOne | SceneId::ParlorTwo | SceneId::ParlorThree
    ) {
        return;
    }
    let bounds = room_bounds(scene);
    let (left, right, back, front) = bounds.world_edges();
    let width = right - left;
    let depth = front - back;
    let center_x = (left + right) * 0.5;
    let center_z = (back + front) * 0.5;
    let (wall, trim, floor) = match scene {
        SceneId::ParlorOne => (0xf2d9bd, 0xa77454, 0xf4c98c),
        SceneId::ParlorTwo => (0xd8e3cf, 0x67866c, 0xd1ad78),
        _ => (0xdad5f0, 0x7772a3, 0xd7b68b),
    };
    model.block(
        vec3(center_x, -0.075, center_z),
        vec3(width, 0.15, depth),
        0.045,
        floor,
    );
    let rows = (depth / 0.34).ceil() as i32;
    for row in 0..rows {
        let row_z = back + 0.17 + row as f32 * 0.34;
        let first = width * if row % 2 == 0 { 0.36 } else { 0.58 };
        let second = (width - first) * 0.54;
        let segments = [first, second, width - first - second];
        let mut plank_x = left + 0.01;
        for (part, length) in segments.into_iter().enumerate() {
            let shade = match (scene, (row as usize + part) % 4) {
                (SceneId::ParlorOne, 0) => 0xdca66f,
                (SceneId::ParlorOne, 1) => 0xe6b77f,
                (SceneId::ParlorOne, 2) => 0xd49a63,
                (SceneId::ParlorTwo, 0) => 0xc89a68,
                (SceneId::ParlorTwo, 1) => 0xd7aa76,
                (SceneId::ParlorTwo, 2) => 0xbe8d5d,
                (SceneId::ParlorThree, 0) => 0xc49a71,
                (SceneId::ParlorThree, 1) => 0xd6ad80,
                (SceneId::ParlorThree, 2) => 0xb98e66,
                _ => 0xe3b77f,
            };
            model.block(
                vec3(plank_x + length * 0.5, 0.012, row_z),
                vec3((length - 0.012).max(0.02), 0.024, 0.326),
                0.008,
                shade,
            );
            plank_x += length;
        }
    }
    // Two perpendicular walls preserve an open view from the camera while
    // making each room's actual footprint and furniture boundary apparent.
    model.block(
        vec3(center_x, 1.55, back),
        vec3(width, 3.1, 0.16),
        0.05,
        wall,
    );
    model.block(
        vec3(left, 1.55, center_z),
        vec3(0.16, 3.1, depth),
        0.05,
        wall,
    );
    model.block(
        vec3(center_x, 0.12, back + 0.1),
        vec3(width, 0.24, 0.12),
        0.025,
        trim,
    );
    model.block(
        vec3(left + 0.1, 0.12, center_z),
        vec3(0.12, 0.24, depth),
        0.025,
        trim,
    );
    for x in [left + 0.12, right - 0.12] {
        model.block(
            vec3(x, 1.55, back + 0.1),
            vec3(0.12, 3.18, 0.21),
            0.035,
            trim,
        );
    }
    for z in [back + 0.12, front - 0.12] {
        model.block(
            vec3(left + 0.1, 1.55, z),
            vec3(0.21, 3.18, 0.12),
            0.035,
            trim,
        );
    }
    // Ceiling beams communicate the roof boundary without hiding the room
    // from the isometric camera.
    for z in [back + 0.16, front - 0.16] {
        model.block(vec3(center_x, 3.03, z), vec3(width, 0.16, 0.16), 0.06, trim);
    }
}

pub fn draw_room_details(model: &mut Model, scene: SceneId) {
    draw_small_room(model, scene);
    match scene {
        SceneId::Upstairs => {
            model.block(vec3(0., 1.58, -3.48), vec3(8., 3.16, 0.16), 0.05, 0xdfeef4);
            model.block(vec3(-3.98, 1.58, 0.), vec3(0.16, 3.16, 7.), 0.05, 0xe8f2f2);
            model.block(
                vec3(0., 0.13, -3.35),
                vec3(7.8, 0.26, 0.14),
                0.025,
                0xb9d7e7,
            );
            model.block(
                vec3(-3.85, 0.13, 0.),
                vec3(0.14, 0.26, 6.8),
                0.025,
                0xb9d7e7,
            );
            // Crown trim meets at the two finished walls. The center ceiling
            // stays open so mounted lamps and fans keep a clear drop zone.
            model.block(
                vec3(0., 3.02, -3.39),
                vec3(7.8, 0.12, 0.14),
                0.035,
                0xb9d7e7,
            );
            model.block(
                vec3(-3.85, 3.02, 0.),
                vec3(0.14, 0.12, 6.8),
                0.035,
                0xb9d7e7,
            );
            for x in [-2.75, -1.4, 0., 1.4, 2.75] {
                model.block(
                    vec3(x, 0.78, -3.375),
                    vec3(0.045, 0.95, 0.025),
                    0.012,
                    0xc4dce5,
                );
            }
            model.block(
                vec3(0., 1.33, -3.375),
                vec3(7.75, 0.045, 0.025),
                0.012,
                0xc4dce5,
            );
        }
        SceneId::Basement => {
            model.block(vec3(0., 1.58, -3.48), vec3(8., 3.16, 0.16), 0.05, 0x697286);
            model.block(vec3(-3.98, 1.58, 0.), vec3(0.16, 3.16, 7.), 0.05, 0x5e687a);
            model.block(
                vec3(0., 0.13, -3.35),
                vec3(7.8, 0.26, 0.14),
                0.025,
                0x8a745a,
            );
            model.block(
                vec3(-3.85, 0.13, 0.),
                vec3(0.14, 0.26, 6.8),
                0.025,
                0x8a745a,
            );
            model.block(
                vec3(0., 3.02, -3.39),
                vec3(7.8, 0.12, 0.14),
                0.035,
                0x8a745a,
            );
            model.block(
                vec3(-3.85, 3.02, 0.),
                vec3(0.14, 0.12, 6.8),
                0.035,
                0x8a745a,
            );
            for x in [-3.45, 3.45] {
                model.block(vec3(x, 1.52, 0.), vec3(0.19, 3.04, 7.0), 0.06, 0x596577);
            }
            for x in [-2.7, -1.35, 0., 1.35, 2.7] {
                model.block(
                    vec3(x, 0.82, -3.375),
                    vec3(0.055, 1.0, 0.025),
                    0.012,
                    0x817365,
                );
            }
            model.block(
                vec3(0., 1.4, -3.375),
                vec3(7.75, 0.05, 0.025),
                0.012,
                0x817365,
            );
            model.orb(vec3(0., 2.7, 0.), vec3(0.5, 0.25, 0.5), 0xe5b85c);
        }
        SceneId::Porch => {
            model.block(vec3(0., -0.075, 0.), vec3(8., 0.15, 7.), 0.045, 0xd4c2a5);
            for row in 0..9 {
                let z = -3.1 + row as f32 * 0.76;
                for column in 0..8 {
                    let x = -3.5 + column as f32 * 1.0 + if row % 2 == 0 { 0. } else { 0.5 };
                    if x - 0.48 >= -3.95 && x + 0.48 <= 3.95 {
                        model.block(
                            vec3(x, 0.012, z),
                            vec3(0.94, 0.024, 0.7),
                            0.035,
                            if (row + column) % 2 == 0 {
                                0xe5d2b0
                            } else {
                                0xd9c39f
                            },
                        );
                    }
                }
            }
            // Short side rails frame the porch without a roof of long bars
            // crossing the exit signs and return door.
            for x in [-3.68, 3.68] {
                for z in [-2.8, 0., 2.8] {
                    model.block(vec3(x, 0.34, z), vec3(0.12, 0.68, 0.12), 0.035, 0x92704e);
                }
                for (a, b) in [(-2.8, 0.), (0., 2.8)] {
                    model.block(
                        vec3(x, 0.54, (a + b) * 0.5),
                        vec3(0.1, 0.1, b - a - 0.12),
                        0.035,
                        0xb08862,
                    );
                }
                model.block(vec3(x, 0.22, 0.), vec3(0.12, 0.08, 6.0), 0.025, 0xa88965);
            }
        }
        _ => {}
    }
}

impl Portal {
    fn center(self, scene: SceneId) -> Vec3 {
        let y = match (scene, self.kind) {
            (SceneId::Loft, PortalKind::Door | PortalKind::Outdoor) => 1.075,
            (_, PortalKind::Door | PortalKind::Outdoor) => 1.45,
            (_, PortalKind::StairUp | PortalKind::StairDown) => 1.0,
        };
        let z = if matches!(self.kind, PortalKind::StairUp | PortalKind::StairDown) {
            self.z - 0.55
        } else {
            self.z
        };
        vec3(self.x, y, z)
    }

    fn half_extents(self, scene: SceneId) -> Vec3 {
        match self.kind {
            PortalKind::Door | PortalKind::Outdoor if scene == SceneId::Loft => {
                vec3(0.55, 1.025, 0.24)
            }
            PortalKind::Door | PortalKind::Outdoor => vec3(0.55, 1.45, 0.35),
            PortalKind::StairUp | PortalKind::StairDown => vec3(0.48, 0.9, 0.7),
        }
    }
}

fn portals(scene: SceneId) -> Vec<Portal> {
    let front = 3.22;
    match scene {
        SceneId::Loft => vec![
            Portal {
                destination: SceneId::ParlorOne,
                x: -1.9,
                z: front,
                kind: PortalKind::Door,
            },
            Portal {
                destination: SceneId::ParlorTwo,
                x: -0.63,
                z: front,
                kind: PortalKind::Door,
            },
            Portal {
                destination: SceneId::ParlorThree,
                x: 0.63,
                z: front,
                kind: PortalKind::Door,
            },
            Portal {
                destination: SceneId::Upstairs,
                x: -3.2,
                z: front,
                kind: PortalKind::StairUp,
            },
            Portal {
                destination: SceneId::Basement,
                x: 3.2,
                z: front,
                kind: PortalKind::StairDown,
            },
            Portal {
                destination: SceneId::Porch,
                x: 1.9,
                z: front,
                kind: PortalKind::Outdoor,
            },
        ],
        SceneId::Porch => vec![
            Portal {
                destination: SceneId::Garden,
                x: -1.35,
                z: front,
                kind: PortalKind::Outdoor,
            },
            Portal {
                destination: SceneId::Riverside,
                x: 1.35,
                z: front,
                kind: PortalKind::Outdoor,
            },
            Portal {
                destination: SceneId::Loft,
                x: 0.,
                z: -front,
                kind: PortalKind::Door,
            },
        ],
        SceneId::ParlorOne
        | SceneId::ParlorTwo
        | SceneId::ParlorThree
        | SceneId::Upstairs
        | SceneId::Basement => {
            let (left, right, _, front) = room_bounds(scene).world_edges();
            vec![Portal {
                destination: SceneId::Loft,
                x: (left + right) * 0.5,
                z: front - 0.08,
                kind: PortalKind::Door,
            }]
        }
        SceneId::Garden | SceneId::Riverside => vec![Portal {
            destination: SceneId::Porch,
            x: 0.,
            z: front,
            kind: PortalKind::Outdoor,
        }],
    }
}

fn destination_color(destination: SceneId) -> u32 {
    match destination {
        SceneId::ParlorOne => 0xd47d68,
        SceneId::ParlorTwo => 0x679d6c,
        SceneId::ParlorThree => 0x5d7fb4,
        SceneId::Porch => 0x389a91,
        SceneId::Garden => 0x65a65e,
        SceneId::Riverside => 0x4d9abb,
        _ => 0xb28554,
    }
}

fn destination_marker(model: &mut Model, portal: Portal, main_hall: bool) {
    let x = portal.x;
    let z = portal.z + 0.105;
    let y = if main_hall { 1.52 } else { 2.31 };
    let color = destination_color(portal.destination);
    let icon = 0xffedbb;
    let plaque_size = if main_hall {
        vec3(0.56, 0.2, 0.12)
    } else {
        vec3(0.62, 0.2, 0.14)
    };
    model.block(vec3(x, y, z), plaque_size, 0.045, color);
    let icon_y = y + 0.24;
    match portal.destination {
        SceneId::Garden => {
            model.block(
                vec3(x, icon_y - 0.035, z + 0.01),
                vec3(0.07, 0.13, 0.07),
                0.025,
                0x806044,
            );
            model.orb(
                vec3(x, icon_y + 0.055, z + 0.01),
                vec3(0.29, 0.24, 0.2),
                icon,
            );
        }
        SceneId::Riverside => {
            model.rod(
                vec3(x - 0.12, icon_y - 0.09, z),
                vec3(x + 0.1, icon_y + 0.12, z),
                0.025,
                icon,
            );
            model.rod(
                vec3(x + 0.1, icon_y + 0.12, z),
                vec3(x + 0.2, icon_y - 0.04, z),
                0.01,
                icon,
            );
            model.orb(
                vec3(x + 0.21, icon_y - 0.09, z),
                vec3(0.13, 0.08, 0.07),
                0x74d7e8,
            );
        }
        SceneId::ParlorOne => {
            model.block(
                vec3(x, icon_y - 0.04, z),
                vec3(0.27, 0.07, 0.07),
                0.025,
                icon,
            );
            model.block(
                vec3(x, icon_y + 0.025, z),
                vec3(0.27, 0.07, 0.07),
                0.025,
                icon,
            );
        }
        SceneId::ParlorTwo => {
            model.block(
                vec3(x, icon_y - 0.02, z),
                vec3(0.055, 0.15, 0.055),
                0.02,
                icon,
            );
            model.orb(vec3(x, icon_y + 0.09, z), Vec3::splat(0.13), icon);
        }
        SceneId::ParlorThree => {
            model.block(
                vec3(x - 0.065, icon_y, z),
                vec3(0.12, 0.18, 0.04),
                0.015,
                icon,
            );
            model.block(
                vec3(x + 0.065, icon_y, z),
                vec3(0.12, 0.18, 0.04),
                0.015,
                icon,
            );
        }
        SceneId::Loft | SceneId::Porch => {
            model.block(
                vec3(x, icon_y - 0.01, z),
                vec3(0.07, 0.16, 0.06),
                0.02,
                icon,
            );
            model.block(
                vec3(x - 0.095, icon_y - 0.055, z),
                vec3(0.06, 0.12, 0.06),
                0.02,
                icon,
            );
            model.block(
                vec3(x + 0.095, icon_y - 0.055, z),
                vec3(0.06, 0.12, 0.06),
                0.02,
                icon,
            );
            model.rod(
                vec3(x - 0.16, icon_y + 0.06, z),
                vec3(x, icon_y + 0.19, z),
                0.035,
                icon,
            );
            model.rod(
                vec3(x, icon_y + 0.19, z),
                vec3(x + 0.16, icon_y + 0.06, z),
                0.035,
                icon,
            );
        }
        _ => {
            model.orb(vec3(x, icon_y, z), Vec3::splat(0.14), icon);
        }
    }
}

fn stair_arrow(model: &mut Model, x: f32, z: f32, center_y: f32, up: bool) {
    let color = if up { 0xffe2a0 } else { 0x85cde0 };
    model.block(
        vec3(x, center_y, z + 0.1),
        vec3(0.06, 0.23, 0.055),
        0.02,
        color,
    );
    let (tip_y, wing_y) = if up {
        (center_y + 0.21, center_y + 0.06)
    } else {
        (center_y - 0.21, center_y - 0.06)
    };
    model.rod(
        vec3(x - 0.12, wing_y, z + 0.1),
        vec3(x, tip_y, z + 0.1),
        0.045,
        color,
    );
    model.rod(
        vec3(x + 0.12, wing_y, z + 0.1),
        vec3(x, tip_y, z + 0.1),
        0.045,
        color,
    );
}

fn stair_rails(model: &mut Model, x: f32, z: f32, up: bool, color: u32) {
    let (front_y, back_y) = if up { (0.08, 0.78) } else { (0.78, 0.08) };
    for side in [-0.43, 0.43] {
        let front = vec3(x + side, front_y, z + 0.18);
        let back = vec3(x + side, back_y, z - 1.1);
        model.rod(front, back, 0.045, color);
        for step in [0.0, 0.5, 1.0] {
            let p = front.lerp(back, step);
            model.rod(p, vec3(p.x, p.y - 0.17, p.z), 0.028, color);
        }
    }
}

fn draw_stairs(model: &mut Model, x: f32, z: f32, up: bool) {
    let wood = if up { 0xc49358 } else { 0x805f4a };
    let tread_light = if up { 0xf0c783 } else { 0xb18862 };
    let run = 0.27;
    if up {
        for i in 0..5 {
            let step = i as f32;
            let top = 0.14 + step * 0.15;
            let step_z = z + 0.09 - step * run;
            model.block(
                vec3(x, top - 0.05, step_z),
                vec3(0.56, 0.1, 0.23),
                0.025,
                if i % 2 == 0 { tread_light } else { wood },
            );
            if i < 4 {
                model.block(
                    vec3(x, top - 0.13, step_z - 0.13),
                    vec3(0.53, 0.16, 0.035),
                    0.012,
                    wood,
                );
            }
        }
        model.block(vec3(x, 0.08, z - 1.18), vec3(0.62, 0.16, 0.28), 0.035, wood);
        stair_rails(model, x, z, true, 0x9c744d);
        let sign_x = x + 0.22;
        let sign_z = z - 0.63;
        model.block(
            vec3(sign_x, 1.35, sign_z),
            vec3(0.34, 0.27, 0.09),
            0.045,
            0x977143,
        );
        model.rod(
            vec3(x + 0.43, 0.12, sign_z),
            vec3(x + 0.43, 1.21, sign_z),
            0.035,
            0x9c744d,
        );
        model.rod(
            vec3(x + 0.43, 1.21, sign_z),
            vec3(sign_x, 1.35, sign_z),
            0.035,
            0x9c744d,
        );
        stair_arrow(model, sign_x, sign_z, 1.35, true);
    } else {
        // The dark inset under separated tread slabs reads as an opening;
        // narrow rails expose the descending run instead of a solid stair box.
        model.mat(vec3(x, 0.008, z - 0.48), 0.72, 1.5, 0x403746);
        for side in [-0.39, 0.39] {
            model.block(
                vec3(x + side, 0.055, z - 0.55),
                vec3(0.07, 0.11, 1.5),
                0.025,
                0x5b4a40,
            );
        }
        for i in 0..5 {
            let step = i as f32;
            let top = 0.69 - step * 0.135;
            let step_z = z + 0.1 - step * run;
            model.block(
                vec3(x, top - 0.05, step_z),
                vec3(0.54, 0.1, 0.23),
                0.022,
                if i % 2 == 0 { tread_light } else { wood },
            );
        }
        stair_rails(model, x, z, false, 0x755844);
        let sign_x = x + 0.22;
        let sign_z = z - 0.63;
        model.block(
            vec3(sign_x, 1.35, sign_z),
            vec3(0.34, 0.27, 0.09),
            0.045,
            0x446b79,
        );
        model.rod(
            vec3(x + 0.43, 0.12, sign_z),
            vec3(x + 0.43, 1.21, sign_z),
            0.035,
            0x755844,
        );
        model.rod(
            vec3(x + 0.43, 1.21, sign_z),
            vec3(sign_x, 1.35, sign_z),
            0.035,
            0x755844,
        );
        stair_arrow(model, sign_x, sign_z, 1.35, false);
    }
}

/// Add recognizable door and stair models. Their positions and clickable
/// bounds are shared with `pick`, so visuals cannot drift away from input.
pub fn draw_portals(model: &mut Model, scene: SceneId) {
    for portal in portals(scene) {
        let x = portal.x;
        let z = portal.z;
        match portal.kind {
            PortalKind::Door | PortalKind::Outdoor => {
                let main_hall = scene == SceneId::Loft;
                let frame = if main_hall { 0x8d6849 } else { 0x76583f };
                let panel = destination_color(portal.destination);
                let jamb_y = if main_hall { 0.7 } else { 1.05 };
                let jamb_h = if main_hall { 1.4 } else { 2.2 };
                let jamb_width = if main_hall { 0.11 } else { 0.14 };
                model.block(
                    vec3(x - 0.46, jamb_y, z),
                    vec3(jamb_width, jamb_h, 0.13),
                    0.035,
                    frame,
                );
                model.block(
                    vec3(x + 0.46, jamb_y, z),
                    vec3(jamb_width, jamb_h, 0.13),
                    0.035,
                    frame,
                );
                let header_y = if main_hall { 1.41 } else { 2.12 };
                model.block(vec3(x, header_y, z), vec3(1.02, 0.12, 0.15), 0.04, 0xe5c58f);
                if main_hall {
                    // Low colored half door leaves the room open above the
                    // panel and keeps the front row from becoming a fence.
                    model.block(vec3(x, 0.36, z + 0.07), vec3(0.69, 0.64, 0.1), 0.035, panel);
                    model.block(
                        vec3(x, 0.68, z + 0.07),
                        vec3(0.69, 0.06, 0.11),
                        0.018,
                        0xffe1a1,
                    );
                    model.orb(vec3(x + 0.24, 0.41, z + 0.14), Vec3::splat(0.065), 0xffe7b1);
                    model.block(
                        vec3(x, 0.055, z + 0.09),
                        vec3(0.82, 0.08, 0.34),
                        0.025,
                        0xe5c58f,
                    );
                } else {
                    model.block(
                        vec3(x, 1.02, z + 0.045),
                        vec3(0.79, 1.96, 0.075),
                        0.035,
                        panel,
                    );
                    model.block(
                        vec3(x, 1.0, z + 0.092),
                        vec3(0.52, 0.86, 0.025),
                        0.022,
                        0xf0d39b,
                    );
                    model.orb(vec3(x + 0.27, 1.0, z + 0.12), Vec3::splat(0.075), 0xffe7b1);
                }
                destination_marker(model, portal, main_hall);
            }
            PortalKind::StairUp => draw_stairs(model, x, z, true),
            PortalKind::StairDown => draw_stairs(model, x, z, false),
        }
    }
}

fn portal_hit(scene: SceneId, ray: Ray3d) -> Option<(f32, SceneId)> {
    portals(scene)
        .into_iter()
        .filter_map(|portal| {
            ray_aabb(ray, portal.center(scene), portal.half_extents(scene))
                .map(|distance| (distance, portal.destination))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

pub fn portal_distance(scene: SceneId, ray: Ray3d) -> Option<f32> {
    portal_hit(scene, ray).map(|(distance, _)| distance)
}

pub fn portal_target(scene: SceneId, ray: Ray3d) -> Option<SceneId> {
    portal_hit(scene, ray).map(|(_, destination)| destination)
}

/// Consume a click on a visible travel model. Returns false when the ray did
/// not hit a portal so normal furniture and walking input can continue.
pub fn pick(game: &mut Game, ray: Ray3d) -> bool {
    if game.editor.active || game.editor.selection.is_some() {
        return false;
    }
    let hit = portal_hit(game.scene, ray);
    let Some((_, destination)) = hit else {
        return false;
    };
    game.switch(destination);
    game.hint(match destination {
        SceneId::Porch => "🚪 先到门廊，再选公园或钓鱼处。",
        SceneId::Garden => "🌳 来到屋后的公园啦！",
        SceneId::Riverside => "🎣 到河边走走吧！",
        SceneId::ParlorOne => "🚪 来到小客厅一",
        SceneId::ParlorTwo => "🚪 来到小客厅二",
        SceneId::ParlorThree => "🚪 来到小客厅三",
        SceneId::Upstairs => "🪜 来到楼上啦！",
        SceneId::Basement => "🪜 来到底层啦！",
        SceneId::Loft => "🏡 回到主客厅啦！",
    });
    true
}

fn ray_aabb(ray: Ray3d, center: Vec3, half: Vec3) -> Option<f32> {
    let origin = ray.origin;
    let direction = ray.direction.as_vec3();
    let min = center - half;
    let max = center + half;
    let mut near = 0.0_f32;
    let mut far = f32::INFINITY;
    for axis in 0..3 {
        let o = origin[axis];
        let d = direction[axis];
        if d.abs() < 1e-6 {
            if o < min[axis] || o > max[axis] {
                return None;
            }
            continue;
        }
        let a = (min[axis] - o) / d;
        let b = (max[axis] - o) / d;
        near = near.max(a.min(b));
        far = far.min(a.max(b));
        if near > far {
            return None;
        }
    }
    (far >= 0.).then_some(near)
}

#[cfg(test)]
mod tests {
    use super::*;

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
        ];
        assert_eq!(surface_bounds(SceneId::Loft, Surface::WallBack).max_z, 6);
        for (kind, width, height) in fixtures {
            let (model_min, model_max) = wall_model_bounds_y(kind);
            let mut item = item(kind, 2, 0, 0);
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

        let side_item = item(Kind::Painting, 2, 0, 0);
        assert!(side_item.fits_in(SceneId::Loft, &[], None));
        let mut side_item = side_item;
        side_item.surface = Surface::WallLeft;
        assert!(side_item.fits_in(SceneId::Loft, &[], None));
        assert!((item_pose(SceneId::Loft, side_item).rotation * Vec3::Z).dot(Vec3::X) > 0.99);
    }
}
