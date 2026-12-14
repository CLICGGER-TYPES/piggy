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
            max_z: 7,
        },
        Surface::WallLeft | Surface::WallRight => RoomBounds {
            min_x: room.min_z,
            max_x: room.max_z,
            min_z: 0,
            max_z: 7,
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
    (distance >= 0.
        && hit.y >= 0.25
        && hit.y <= 3.05
        && hit.x >= left
        && hit.x <= right
        && hit.z >= back
        && hit.z <= front)
        .then_some((distance, hit))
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
            let bounds = room_bounds(scene);
            bounds
                .contains(cell.x, cell.y, 1, 1)
                .then_some(PlacementPoint {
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
                let z = ((hit.y - 0.25) / CELL).floor() as i32;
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
            room_bounds(scene)
                .contains(cell.x, cell.y, 1, 1)
                .then_some(PlacementPoint {
                    surface: Surface::Ceiling,
                    x: cell.x,
                    z: cell.y,
                    rotation: 0,
                })
        }
    }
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
                0.25 + (item.z as f32 + height as f32 * 0.5) * CELL,
                back + 0.08,
            ),
            0.,
        ),
        Surface::WallLeft => (
            vec3(
                left + 0.08,
                0.25 + (item.z as f32 + height as f32 * 0.5) * CELL,
                -3.5 + (item.x as f32 + width as f32 * 0.5) * CELL,
            ),
            std::f32::consts::FRAC_PI_2,
        ),
        Surface::WallFront => (
            vec3(
                item.center().x,
                0.25 + (item.z as f32 + height as f32 * 0.5) * CELL,
                front - 0.08,
            ),
            std::f32::consts::PI,
        ),
        Surface::WallRight => (
            vec3(
                right - 0.08,
                0.25 + (item.z as f32 + height as f32 * 0.5) * CELL,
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
            model.block(vec3(0., 2.95, -2.9), vec3(7.2, 0.12, 0.12), 0.05, 0xb9d7e7);
            for x in [-3.4, 3.4] {
                model.block(vec3(x, 1.45, -3.3), vec3(0.18, 2.9, 0.18), 0.04, 0xb9d7e7);
            }
            model.block(vec3(0., 0.04, -3.0), vec3(7.6, 0.08, 0.12), 0.03, 0xb9d7e7);
        }
        SceneId::Basement => {
            model.block(vec3(0., 1.58, -3.48), vec3(8., 3.16, 0.16), 0.05, 0x697286);
            model.block(vec3(-3.98, 1.58, 0.), vec3(0.16, 3.16, 7.), 0.05, 0x5e687a);
            for x in [-3.45, 3.45] {
                model.block(vec3(x, 1.52, 0.), vec3(0.19, 3.04, 7.0), 0.06, 0x596577);
            }
            for x in [-3., -1.5, 0., 1.5, 3.] {
                model.block(vec3(x, 2.98, 0.), vec3(0.11, 0.14, 6.7), 0.045, 0x8a745a);
            }
            model.orb(vec3(0., 2.7, 0.), vec3(0.5, 0.25, 0.5), 0xe5b85c);
        }
        SceneId::Porch => {
            for x in [-3.5, -2.2, 2.2, 3.5] {
                model.block(vec3(x, 1.55, 0.), vec3(0.16, 3.1, 0.16), 0.04, 0x9a7654);
            }
            model.block(vec3(0., 3.12, -3.0), vec3(6.5, 0.18, 0.18), 0.07, 0xc7a579);
            model.block(vec3(0., 3.12, 2.8), vec3(6.5, 0.18, 0.18), 0.07, 0xc7a579);
            for z in [-2.6, -1.4, -0.2, 1., 2.2] {
                model.block(vec3(0., 3.02, z), vec3(6.3, 0.12, 0.12), 0.04, 0x896648);
            }
        }
        _ => {}
    }
}

impl Portal {
    fn center(self, scene: SceneId) -> Vec3 {
        let y = if scene == SceneId::Loft
            && self.kind != PortalKind::StairUp
            && self.kind != PortalKind::StairDown
        {
            1.8
        } else {
            1.08
        };
        vec3(self.x, y, self.z)
    }

    fn half_extents(self, scene: SceneId) -> Vec3 {
        match self.kind {
            PortalKind::Door | PortalKind::Outdoor if scene == SceneId::Loft => {
                vec3(0.4, 1.2, 0.24)
            }
            PortalKind::Door | PortalKind::Outdoor => vec3(0.43, 1.12, 0.35),
            PortalKind::StairUp | PortalKind::StairDown => vec3(0.53, 1.0, 0.52),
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

/// Add recognizable door and stair models. Their positions and clickable
/// bounds are shared with `pick`, so visuals cannot drift away from input.
pub fn draw_portals(model: &mut Model, scene: SceneId) {
    for portal in portals(scene) {
        let x = portal.x;
        let z = portal.z;
        match portal.kind {
            PortalKind::Door | PortalKind::Outdoor => {
                let wood = if portal.kind == PortalKind::Outdoor {
                    0x6f9f75
                } else {
                    0x9a6342
                };
                if scene == SceneId::Loft {
                    // The main room uses low, open thresholds and partial
                    // arch frames. Six tall slabs would hide the furnished
                    // room and make normal ground clicks hard to target.
                    model.block(vec3(x - 0.46, 0.64, z), vec3(0.11, 1.28, 0.12), 0.035, wood);
                    model.block(vec3(x + 0.46, 0.64, z), vec3(0.11, 1.28, 0.12), 0.035, wood);
                    model.block(vec3(x, 1.3, z), vec3(1.02, 0.12, 0.15), 0.04, 0xe6bd79);
                    model.block(
                        vec3(x, 0.05, z + 0.08),
                        vec3(0.82, 0.08, 0.38),
                        0.025,
                        0xe6bd79,
                    );
                } else {
                    model.block(vec3(x - 0.48, 1.05, z), vec3(0.14, 2.2, 0.14), 0.04, wood);
                    model.block(vec3(x + 0.48, 1.05, z), vec3(0.14, 2.2, 0.14), 0.04, wood);
                    model.block(vec3(x, 2.12, z), vec3(1.1, 0.16, 0.18), 0.05, 0xe6bd79);
                    model.block(
                        vec3(x, 1.02, z + 0.035),
                        vec3(0.79, 1.96, 0.07),
                        0.035,
                        wood,
                    );
                    model.orb(vec3(x + 0.27, 1.0, z + 0.09), Vec3::splat(0.11), 0xf5d279);
                }
                // A bright sign above the frame marks this as an entrance.
                model.block(vec3(x, 2.34, z), vec3(0.62, 0.14, 0.19), 0.05, 0xe5f0cc);
                match portal.destination {
                    SceneId::Garden => {
                        model.block(vec3(x, 2.58, z), vec3(0.09, 0.23, 0.09), 0.035, 0x805337);
                        model.orb(vec3(x, 2.78, z), vec3(0.36, 0.31, 0.28), 0x62ad72);
                    }
                    SceneId::Riverside => {
                        model.rod(
                            vec3(x - 0.16, 2.52, z),
                            vec3(x + 0.13, 2.88, z),
                            0.035,
                            0x79573a,
                        );
                        model.orb(vec3(x + 0.23, 2.67, z), vec3(0.19, 0.11, 0.09), 0x68bfe0);
                        model.rod(
                            vec3(x + 0.13, 2.88, z),
                            vec3(x + 0.26, 2.69, z),
                            0.012,
                            0xe8e1ba,
                        );
                    }
                    SceneId::ParlorOne => {
                        model.block(
                            vec3(x, 2.39, z + 0.13),
                            vec3(0.3, 0.1, 0.09),
                            0.025,
                            0xdd947a,
                        );
                        model.block(
                            vec3(x, 2.49, z + 0.17),
                            vec3(0.3, 0.1, 0.09),
                            0.025,
                            0xdd947a,
                        );
                    }
                    SceneId::ParlorTwo => {
                        model.block(
                            vec3(x, 2.5, z + 0.13),
                            vec3(0.07, 0.25, 0.07),
                            0.025,
                            0x8b6b4c,
                        );
                        model.orb(vec3(x, 2.66, z + 0.13), Vec3::splat(0.19), 0x75af71);
                    }
                    SceneId::ParlorThree => {
                        model.block(
                            vec3(x - 0.08, 2.52, z + 0.14),
                            vec3(0.13, 0.18, 0.06),
                            0.02,
                            0x5e78ae,
                        );
                        model.block(
                            vec3(x + 0.08, 2.52, z + 0.14),
                            vec3(0.13, 0.18, 0.06),
                            0.02,
                            0xe8c66d,
                        );
                    }
                    SceneId::Loft => {
                        model.block(
                            vec3(x, 2.58, z + 0.14),
                            vec3(0.35, 0.08, 0.08),
                            0.03,
                            0xa6754f,
                        );
                        model.block(
                            vec3(x - 0.12, 2.48, z + 0.14),
                            vec3(0.08, 0.18, 0.08),
                            0.025,
                            0xa6754f,
                        );
                        model.block(
                            vec3(x + 0.12, 2.48, z + 0.14),
                            vec3(0.08, 0.18, 0.08),
                            0.025,
                            0xa6754f,
                        );
                    }
                    SceneId::Porch => {
                        model.block(
                            vec3(x, 2.57, z + 0.14),
                            vec3(0.36, 0.1, 0.08),
                            0.03,
                            0x7a9f74,
                        );
                        model.block(
                            vec3(x - 0.12, 2.47, z + 0.14),
                            vec3(0.08, 0.18, 0.08),
                            0.025,
                            0x7a9f74,
                        );
                        model.block(
                            vec3(x + 0.12, 2.47, z + 0.14),
                            vec3(0.08, 0.18, 0.08),
                            0.025,
                            0x7a9f74,
                        );
                    }
                    _ => {}
                }
            }
            PortalKind::StairUp | PortalKind::StairDown => {
                for step in 0..5 {
                    let i = step as f32;
                    let height = if matches!(portal.kind, PortalKind::StairUp) {
                        0.18 + i * 0.22
                    } else {
                        1.06 - i * 0.18
                    };
                    let depth = 0.42;
                    model.block(
                        vec3(x, height * 0.5, z - i * 0.31),
                        vec3(0.92, height, depth),
                        0.045,
                        if matches!(portal.kind, PortalKind::StairUp) {
                            0xb98b5e
                        } else {
                            0x846546
                        },
                    );
                }
                let rail_start = vec3(x - 0.53, 0.12, z + 0.2);
                let rail_end = vec3(x - 0.53, 1.28, z - 1.24);
                model.rod(rail_start, rail_end, 0.075, 0xe1c592);
                model.orb(vec3(x, 1.78, z - 0.68), vec3(0.42, 0.32, 0.15), 0xf3d789);
            }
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
