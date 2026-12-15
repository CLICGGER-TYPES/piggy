//! Room portals, their walk targets, hit volumes, and hand-built architecture.
//!
//! The same portal record drives the dark passage, its clickable volume, and
//! the points used by travel animation. Coordinates are world-space metres.
use super::{layout::*, model::Model};
use bevy::prelude::*;

const DOOR_WIDTH: f32 = 2.0;
const DOOR_HEIGHT: f32 = 2.4;
const TUNNEL_DEPTH: f32 = 0.9;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum PortalKind {
    Door,
    StairUp,
    StairDown,
    Outdoor,
}

/// Navigation contract shared by portal drawing, clicking, and actor travel.
/// `forward` points from the approach point through the threshold and outward
/// from `source`; `exit` is already on walkable floor in `destination`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Portal {
    pub(super) source: SceneId,
    pub(super) destination: SceneId,
    pub(super) approach: Vec3,
    pub(super) threshold: Vec3,
    pub(super) exit: Vec3,
    pub(super) forward: Vec3,
    pub(super) kind: PortalKind,
}

impl Portal {
    fn new(
        source: SceneId,
        destination: SceneId,
        threshold: Vec3,
        forward: Vec3,
        exit: Vec3,
        kind: PortalKind,
    ) -> Self {
        let forward = forward.normalize();
        Self {
            source,
            destination,
            approach: threshold
                - forward
                    * if matches!(kind, PortalKind::StairUp | PortalKind::StairDown) {
                        1.25
                    } else {
                        0.92
                    },
            threshold,
            exit,
            forward,
            kind,
        }
    }

    fn tangent(self) -> Vec3 {
        vec3(self.forward.z, 0., -self.forward.x)
    }

    fn yaw(self) -> f32 {
        let tangent = self.tangent();
        (-tangent.z).atan2(tangent.x)
    }

    fn hit_center(self) -> Vec3 {
        match self.kind {
            PortalKind::StairUp | PortalKind::StairDown => {
                self.threshold - self.forward * 0.6 + Vec3::Y * 0.78
            }
            PortalKind::Door | PortalKind::Outdoor => {
                self.threshold - self.forward * (TUNNEL_DEPTH * 0.38) + Vec3::Y * 1.2
            }
        }
    }

    fn hit_half_extents(self) -> Vec3 {
        match self.kind {
            PortalKind::StairUp | PortalKind::StairDown => vec3(0.95, 1.25, 0.74),
            PortalKind::Door | PortalKind::Outdoor => vec3(
                DOOR_WIDTH * 0.5 + 0.1,
                DOOR_HEIGHT * 0.5,
                TUNNEL_DEPTH * 0.62,
            ),
        }
    }
}

/// Each destination uses the same half-metre grid origin as the room bounds:
/// tile centres begin at (-3.75, -3.25). The side rooms are distinct doors,
/// distributed over the rear and side walls instead of a row on the façade.
pub(super) fn portal_specs(scene: SceneId) -> Vec<Portal> {
    let door = PortalKind::Door;
    let outdoor = PortalKind::Outdoor;
    let up = PortalKind::StairUp;
    let down = PortalKind::StairDown;
    match scene {
        SceneId::Loft => vec![
            Portal::new(
                scene,
                SceneId::ParlorOne,
                vec3(-0.25, 0., -5.),
                Vec3::NEG_Z,
                vec3(-0.25, 0., -2.62),
                door,
            ),
            Portal::new(
                scene,
                SceneId::ParlorTwo,
                vec3(-5., 0., 0.25),
                Vec3::NEG_X,
                vec3(-2.82, 0., 0.25),
                door,
            ),
            Portal::new(
                scene,
                SceneId::ParlorThree,
                vec3(5., 0., 0.25),
                Vec3::X,
                vec3(2.82, 0., 0.25),
                door,
            ),
            // A small central vestibule branches into the two short stair runs.
            Portal::new(
                scene,
                SceneId::Upstairs,
                vec3(-1.95, 0., 4.85),
                Vec3::Z,
                vec3(-1.95, 0., -2.66),
                up,
            ),
            Portal::new(
                scene,
                SceneId::Basement,
                vec3(1.95, 0., 4.85),
                Vec3::Z,
                vec3(1.95, 0., -2.66),
                down,
            ),
            Portal::new(
                scene,
                SceneId::Porch,
                vec3(0., 0., 5.),
                Vec3::Z,
                vec3(0., 0., -2.72),
                outdoor,
            ),
        ],
        SceneId::ParlorOne => vec![Portal::new(
            scene,
            SceneId::Loft,
            vec3(-0.25, 0., -3.5),
            Vec3::NEG_Z,
            vec3(-0.25, 0., -4.08),
            door,
        )],
        SceneId::ParlorTwo => vec![Portal::new(
            scene,
            SceneId::Loft,
            vec3(-4., 0., 0.25),
            Vec3::NEG_X,
            vec3(-4.08, 0., 0.25),
            door,
        )],
        SceneId::ParlorThree => vec![Portal::new(
            scene,
            SceneId::Loft,
            vec3(3.5, 0., 0.25),
            Vec3::X,
            vec3(4.08, 0., 0.25),
            door,
        )],
        SceneId::Upstairs => vec![Portal::new(
            scene,
            SceneId::Loft,
            vec3(-1.95, 0., -3.5),
            Vec3::NEG_Z,
            vec3(-1.95, 0., 4.85),
            down,
        )],
        SceneId::Basement => vec![Portal::new(
            scene,
            SceneId::Loft,
            vec3(1.95, 0., -3.5),
            Vec3::NEG_Z,
            vec3(1.95, 0., 4.85),
            up,
        )],
        SceneId::Porch => vec![
            Portal::new(
                scene,
                SceneId::Garden,
                vec3(-1.35, 0., 3.22),
                Vec3::Z,
                vec3(-1.35, 0., -2.72),
                outdoor,
            ),
            Portal::new(
                scene,
                SceneId::Riverside,
                vec3(1.35, 0., 3.22),
                Vec3::Z,
                vec3(1.35, 0., -2.72),
                outdoor,
            ),
            Portal::new(
                scene,
                SceneId::Loft,
                vec3(0., 0., -3.22),
                Vec3::NEG_Z,
                vec3(0., 0., 4.08),
                door,
            ),
        ],
        SceneId::Garden | SceneId::Riverside => vec![Portal::new(
            scene,
            SceneId::Porch,
            vec3(0., 0., 3.22),
            Vec3::Z,
            vec3(0., 0., 2.72),
            outdoor,
        )],
    }
}

/// Opening consumed by the room shell so wall cuts cannot drift from portals.
/// Returned dimensions describe clear space from floor level upward.
pub(super) fn wall_opening(
    scene: SceneId,
    surface: super::house::Surface,
) -> Option<(f32, f32, f32)> {
    let outward = match surface {
        super::house::Surface::WallBack => Vec3::NEG_Z,
        super::house::Surface::WallFront => Vec3::Z,
        super::house::Surface::WallLeft => Vec3::NEG_X,
        super::house::Surface::WallRight => Vec3::X,
        super::house::Surface::Floor | super::house::Surface::Ceiling => return None,
    };
    portal_specs(scene)
        .into_iter()
        .find(|portal| {
            let wall_mouth = matches!(portal.kind, PortalKind::Door | PortalKind::Outdoor)
                || (matches!(scene, SceneId::Upstairs | SceneId::Basement)
                    && matches!(portal.kind, PortalKind::StairUp | PortalKind::StairDown));
            wall_mouth && portal.forward.dot(outward) > 0.99
        })
        .map(|portal| {
            let along = if matches!(
                surface,
                super::house::Surface::WallBack | super::house::Surface::WallFront
            ) {
                portal.threshold.x
            } else {
                portal.threshold.z
            };
            let width = if matches!(portal.kind, PortalKind::StairUp | PortalKind::StairDown) {
                1.7
            } else {
                DOOR_WIDTH
            };
            (along, width, DOOR_HEIGHT + 0.05)
        })
}

fn block_oriented(model: &mut Model, center: Vec3, size: Vec3, color: u32, yaw: f32) {
    model.block(center, size, 0.035, color).rotation = Quat::from_rotation_y(yaw);
}

/// A short, visibly deep tunnel: layered oak jambs, dark inset, warm reveal,
/// stone threshold and connected floor. The cavity remains clear at pig height.
fn draw_doorway(model: &mut Model, portal: Portal) {
    let point = portal.threshold;
    let tangent = portal.tangent();
    let inward = -portal.forward;
    let yaw = portal.yaw();
    let opening_width = if portal.kind == PortalKind::Outdoor {
        DOOR_WIDTH * 0.92
    } else {
        DOOR_WIDTH
    };
    let frame = 0x8b6243;
    let edge = 0xd2aa73;
    let floor = 0xb78555;

    // Shadow plane at the back of the reveal makes the doorway read as a
    // passage even from the opposite side wall camera angle.
    block_oriented(
        model,
        point + inward * 0.76 + Vec3::Y * 1.2,
        vec3(opening_width - 0.04, 2.28, 0.045),
        0x100e13,
        yaw,
    );

    // The tunnel's interior side cheeks and ceiling establish real depth.
    for side in [-1., 1.] {
        block_oriented(
            model,
            point
                + tangent * (side * (opening_width * 0.5 + 0.055))
                + inward * (TUNNEL_DEPTH * 0.5)
                + Vec3::Y * 1.17,
            vec3(0.11, 2.34, TUNNEL_DEPTH),
            0x4c3b35,
            yaw,
        );
    }
    block_oriented(
        model,
        point + inward * (TUNNEL_DEPTH * 0.5) + Vec3::Y * 2.34,
        vec3(opening_width + 0.12, 0.12, TUNNEL_DEPTH),
        0x5b4537,
        yaw,
    );
    block_oriented(
        model,
        point + inward * (TUNNEL_DEPTH * 0.5) + Vec3::Y * 0.035,
        vec3(opening_width, 0.07, TUNNEL_DEPTH),
        0x46372f,
        yaw,
    );

    // Four-sided warm timber casing, with a narrow brass reveal on the inner edge.
    for side in [-1., 1.] {
        let jamb = point + tangent * (side * (opening_width * 0.5 + 0.095)) + Vec3::Y * 1.21;
        block_oriented(model, jamb, vec3(0.19, 2.52, 0.22), frame, yaw);
        block_oriented(
            model,
            jamb - tangent * (side * 0.105),
            vec3(0.035, 2.38, 0.24),
            edge,
            yaw,
        );
    }
    block_oriented(
        model,
        point + Vec3::Y * 2.44,
        vec3(opening_width + 0.36, 0.19, 0.23),
        frame,
        yaw,
    );
    block_oriented(
        model,
        point + Vec3::Y * 2.335,
        vec3(opening_width + 0.15, 0.035, 0.24),
        edge,
        yaw,
    );
    block_oriented(
        model,
        point + inward * 0.12 + Vec3::Y * 0.045,
        vec3(opening_width + 0.28, 0.09, 0.54),
        0xd7b887,
        yaw,
    );
    block_oriented(
        model,
        point - portal.forward * 0.24 + Vec3::Y * 0.012,
        vec3(opening_width, 0.025, 0.42),
        floor,
        yaw,
    );
    // Side-mounted low lanterns are recessed into the casing rather than floating.
    for side in [-1., 1.] {
        model.block(
            point
                + tangent * (side * (opening_width * 0.5 + 0.095))
                + Vec3::Y * 1.83
                + portal.forward * 0.13,
            vec3(0.1, 0.22, 0.1),
            0.035,
            0xd9b878,
        );
    }
}

fn stair_rail(model: &mut Model, a: Vec3, b: Vec3, color: u32) {
    model.rod(a, b, 0.065, color);
    for t in [0.18, 0.48, 0.78] {
        let p = a.lerp(b, t);
        model.rod(p, vec3(p.x, p.y - 0.26, p.z), 0.035, color);
    }
}

/// Two compact, distinct stair wells branch from the central vestibule. The
/// lower flight has a deep plum shadow under each tread; upper treads brighten
/// toward their landing. Rails stay on the outer edge of each route.
fn draw_stairs(model: &mut Model, portal: Portal) {
    let x = portal.threshold.x;
    let z = portal.threshold.z;
    let forward = portal.forward;
    let up = portal.kind == PortalKind::StairUp;
    let width = 1.35;
    let run = 0.25;
    let count = 6;
    let dark_well = if up { 0x342a2b } else { 0x19161d };
    let wood = if up { 0x9a6844 } else { 0x765342 };
    let tread = if up { 0xd7a66c } else { 0x927052 };

    // Recessed floor cutout and side curbs; the opening is wider than a single tile.
    let shaft_center = portal.threshold - forward * 0.52;
    model.mat(vec3(x, 0.03, shaft_center.z), width + 0.32, 1.5, dark_well);
    for edge in [-1., 1.] {
        model.block(
            vec3(x + edge * (width * 0.5 + 0.12), 0.035, shaft_center.z),
            vec3(0.12, 0.07, 1.52),
            0.035,
            0x5f4739,
        );
    }
    // A short landing from the foyer connects the flat floor to the first tread.
    model.block(
        vec3(x, 0.055, (portal.threshold - forward * 1.22).z),
        vec3(width + 0.24, 0.11, 0.3),
        0.035,
        0xb99065,
    );
    for index in 0..count {
        let t = index as f32;
        let step_center = portal.threshold - forward * ((count as f32 - 1. - t) * run);
        let step_y = if up { 0.12 + t * 0.22 } else { 0.73 - t * 0.22 };
        model.block(
            vec3(x, step_y - 0.055, step_center.z),
            vec3(width, 0.11, 0.31),
            0.026,
            if index % 2 == 0 { tread } else { wood },
        );
        // Visible riser and inset nosing make every half-metre step readable.
        model.block(
            vec3(x, step_y - 0.13, (step_center - forward * 0.15).z),
            vec3(width - 0.04, 0.16, 0.045),
            0.015,
            if up { 0x654637 } else { 0x29232a },
        );
        model.block(
            vec3(x, step_y + 0.003, (step_center + forward * 0.105).z),
            vec3(width - 0.08, 0.018, 0.045),
            0.009,
            if up { 0xeac48d } else { 0x665444 },
        );
    }
    let rail_color = if up { 0x9b704b } else { 0x765b48 };
    for edge in [-1., 1.] {
        let a = vec3(
            x + edge * (width * 0.5 + 0.12),
            if up { 0.35 } else { 0.95 },
            (portal.threshold - forward * 1.22).z,
        );
        let b = vec3(
            x + edge * (width * 0.5 + 0.12),
            if up { 1.32 } else { 0.25 },
            z,
        );
        stair_rail(model, a, b, rail_color);
        model.block(a, Vec3::splat(0.11), 0.035, 0xcca779);
        model.block(b, Vec3::splat(0.11), 0.035, 0xcca779);
    }
    if !up {
        // A deep shadow mask below the falling flight gives the cutout depth.
        model.mat(vec3(x, 0.031, shaft_center.z), width - 0.1, 1.2, 0x100d14);
    }
}

/// Build a room's portal architecture from the same records used by movement.
pub fn draw_portals(model: &mut Model, scene: SceneId) {
    for portal in portal_specs(scene) {
        match portal.kind {
            PortalKind::Door | PortalKind::Outdoor => draw_doorway(model, portal),
            PortalKind::StairUp | PortalKind::StairDown => draw_stairs(model, portal),
        }
    }
}

fn ray_aabb(origin: Vec3, direction: Vec3, center: Vec3, half: Vec3) -> Option<f32> {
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
        } else {
            let mut a = (min[axis] - o) / d;
            let mut b = (max[axis] - o) / d;
            if a > b {
                std::mem::swap(&mut a, &mut b);
            }
            near = near.max(a);
            far = far.min(b);
            if near > far {
                return None;
            }
        }
    }
    (far >= 0.).then_some(near.max(0.))
}

pub(super) fn portal_hit(scene: SceneId, ray: Ray3d) -> Option<(f32, Portal)> {
    portal_specs(scene)
        .into_iter()
        .filter_map(|portal| {
            let rotation = Quat::from_rotation_y(portal.yaw());
            let local_origin = rotation.inverse() * (ray.origin - portal.hit_center());
            let local_direction = rotation.inverse() * ray.direction.as_vec3();
            ray_aabb(
                local_origin,
                local_direction,
                Vec3::ZERO,
                portal.hit_half_extents(),
            )
            .map(|distance| (distance, portal))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

pub fn portal_distance(scene: SceneId, ray: Ray3d) -> Option<f32> {
    portal_hit(scene, ray).map(|(distance, _)| distance)
}

pub fn portal_target(scene: SceneId, ray: Ray3d) -> Option<SceneId> {
    portal_hit(scene, ray).map(|(_, portal)| portal.destination)
}
