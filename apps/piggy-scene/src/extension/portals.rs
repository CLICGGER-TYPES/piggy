//! Room portals, their walk targets, hit volumes, and hand-built architecture.
//!
//! The same portal record drives the passage, its clickable volume, and
//! the points used by travel animation. Coordinates are world-space metres.
use super::{
    layout::*,
    model::{Finish, Model},
};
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
                self.threshold + self.forward * 0.22 + Vec3::Y * 1.2
            }
        }
    }

    fn hit_half_extents(self) -> Vec3 {
        match self.kind {
            PortalKind::StairUp | PortalKind::StairDown => vec3(0.95, 1.25, 0.74),
            PortalKind::Door | PortalKind::Outdoor => vec3(
                DOOR_WIDTH * 0.5 + 0.1,
                DOOR_HEIGHT * 0.5,
                TUNNEL_DEPTH * 0.84,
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
            // The foyer's stair wings split across the front axis, away from furniture.
            Portal::new(
                scene,
                SceneId::Upstairs,
                vec3(-2.5, 0., 4.3),
                Vec3::NEG_X,
                vec3(-2.5, 0., -2.66),
                up,
            ),
            Portal::new(
                scene,
                SceneId::Basement,
                vec3(2.5, 0., 4.3),
                Vec3::X,
                vec3(2.5, 0., -2.66),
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
            vec3(-2.5, 0., -3.5),
            Vec3::NEG_Z,
            vec3(-2.5, 0., 4.3),
            down,
        )],
        SceneId::Basement => vec![Portal::new(
            scene,
            SceneId::Loft,
            vec3(2.5, 0., -3.5),
            Vec3::NEG_Z,
            vec3(2.5, 0., 4.3),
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

fn mat_oriented(model: &mut Model, center: Vec3, width: f32, depth: f32, color: u32, yaw: f32) {
    model.panel(center, width, depth, color).rotation =
        Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
}

fn sloped_reveal_wall(model: &mut Model, near: Vec3, far: Vec3, height: f32, color: u32) {
    let span = far - near;
    let length = span.xz().length();
    let yaw = (-span.z).atan2(span.x);
    block_oriented(
        model,
        vec3((near.x + far.x) * 0.5, height * 0.5, (near.z + far.z) * 0.5),
        vec3(length, height, 0.09),
        color,
        yaw,
    );
}

/// The front entrance has a low, open vestibule. Pale timber planks and low
/// side curbs keep the threshold legible while leaving the room visible above.
fn draw_entry_threshold(model: &mut Model, portal: Portal) {
    let point = portal.threshold;
    let tangent = portal.tangent();
    let forward = portal.forward;
    let yaw = portal.yaw();
    let width = DOOR_WIDTH;

    block_oriented(
        model,
        point + forward * 0.08 + Vec3::Y * 0.045,
        vec3(width + 0.24, 0.09, 0.46),
        0xe2c89f,
        yaw,
    );
    for (distance, color, run_width) in [
        (0.32, 0xc9a878, width + 0.04),
        (0.64, 0xd8ba8d, width - 0.12),
        (0.94, 0xe8d7b7, width - 0.3),
    ] {
        mat_oriented(
            model,
            point + forward * distance + Vec3::Y * 0.03,
            run_width,
            0.34,
            color,
            yaw,
        );
    }
    for side in [-1., 1.] {
        block_oriented(
            model,
            point + tangent * (side * (width * 0.5 + 0.07)) + forward * 0.52 + Vec3::Y * 0.19,
            vec3(0.14, 0.38, 0.92),
            0xc7a47b,
            yaw,
        );
        block_oriented(
            model,
            point + tangent * (side * (width * 0.5 + 0.07)) + forward * 0.52 + Vec3::Y * 0.39,
            vec3(0.18, 0.05, 0.92),
            0xe4c495,
            yaw,
        );
    }
}

/// A short, visibly deep passage: layered timber jambs, tapered warm reveals,
/// a softly lit view beyond, and a connected oak floor. The cavity stays clear
/// at pig height and remains visually open from either side of the wall.
fn draw_doorway(model: &mut Model, portal: Portal) {
    let point = portal.threshold;
    let tangent = portal.tangent();
    let outward = portal.forward;
    let yaw = portal.yaw();
    let opening_width = if portal.kind == PortalKind::Outdoor {
        DOOR_WIDTH * 0.92
    } else {
        DOOR_WIDTH
    };
    let side_door = portal.forward.x.abs() > 0.5;
    let reveal_depth = if side_door { 0.58 } else { 0.92 };
    let taper = if side_door { 0.24 } else { 0.40 };
    let end_width = opening_width - 2. * taper;
    let side_color = if model.aero {
        0xe1eee9
    } else if side_door {
        0xd8c6a9
    } else {
        0xe2d3b8
    };
    let reveal_edge = if model.aero { 0x80bcb4 } else { 0xc8a77b };
    let frame = if model.aero { 0xc3d9d4 } else { 0xb48455 };
    let edge = if model.aero { 0x80c4bd } else { 0xe2c393 };
    let floor = 0xc79d6c;

    // A light oak run and paired chamfered side walls draw the eye through the
    // opening. There is no transverse wall at the far end: rooms and daylight
    // remain visible through the passage from both sides.
    let floor_strips = if side_door {
        [
            (0.16, 0xd9bd93, opening_width - 0.06),
            (0.36, 0xcaa574, opening_width - 0.30),
            (0.56, 0xe5d4b4, end_width),
        ]
    } else {
        [
            (0.20, 0xd9bd93, opening_width - 0.06),
            (0.57, 0xcaa574, opening_width - 0.38),
            (0.89, 0xe5d4b4, opening_width - 0.72),
        ]
    };
    for (distance, color, width) in floor_strips {
        mat_oriented(
            model,
            point + outward * distance + Vec3::Y * 0.03,
            width,
            0.34,
            color,
            yaw,
        );
    }
    for side in [-1., 1.] {
        let near = point + outward * 0.04 + tangent * (side * (opening_width * 0.5 - 0.035));
        let far = point + outward * reveal_depth + tangent * (side * end_width * 0.5);
        sloped_reveal_wall(model, near, far, 2.22, side_color);
        let reveal = near.lerp(far, 0.58) + Vec3::Y * 0.12;
        model.rod(reveal, reveal + Vec3::Y * 1.96, 0.025, reveal_edge);
    }

    // A softly glowing inset at the end reads as a lit continuation of the
    // hall, while the surrounding opening stays clear for the walking route.
    // Its modest width and translucent finish avoid a flat, door-sized panel.
    let glow_center = point + outward * (reveal_depth + 0.015) + Vec3::Y * 1.22;
    let glow_color = if model.aero { 0xe7fff8 } else { 0xfff0d2 };
    model
        .panel(glow_center, 0.72, 1.36, Finish::Glass(glow_color, 76))
        .rotation = Quat::from_rotation_y(yaw);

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
        point + outward * 0.12 + Vec3::Y * 0.045,
        vec3(opening_width + 0.22, 0.075, 0.5),
        0xe2c89f,
        yaw,
    );
    for (distance, plank_width) in [(0.2, opening_width), (0.48, opening_width - 0.08)] {
        block_oriented(
            model,
            point + outward * distance + Vec3::Y * 0.018,
            vec3(plank_width, 0.03, 0.27),
            floor,
            yaw,
        );
    }
    // Side-mounted low lanterns are recessed into the casing rather than floating.
    for side in [-1., 1.] {
        model.block(
            point + tangent * (side * (opening_width * 0.5 + 0.095)) + Vec3::Y * 1.83
                - portal.forward * 0.13,
            vec3(0.075, 0.16, 0.075),
            0.035,
            0xf0d59d,
        );
    }
}

fn stair_rail(model: &mut Model, a: Vec3, b: Vec3, post_drop: f32, color: u32) {
    model.rod(a, b, 0.065, color);
    for t in [0.18, 0.48, 0.78] {
        let p = a.lerp(b, t);
        model.rod(p, vec3(p.x, p.y - post_drop, p.z), 0.035, color);
    }
}

/// Two compact, distinct stair wells branch from the central vestibule. The
/// lower flight uses muted walnut under each tread; upper treads brighten
/// toward their landing. Rails stay on the outer edge of each route.
fn draw_stairs(model: &mut Model, portal: Portal) {
    let forward = portal.forward;
    let tangent = portal.tangent();
    let yaw = portal.yaw();
    let up = portal.kind == PortalKind::StairUp;
    let width = 1.35;
    let run = 0.25;
    let count = 6;
    let dark_well = if up { 0xd5bb98 } else { 0xb99c7d };
    let wood = if up { 0xb48455 } else { 0x9b7658 };
    let tread = if up { 0xe0bb86 } else { 0xc6a27a };

    // Recessed floor cutout and side curbs; the opening is wider than a single tile.
    let shaft_center = portal.threshold - forward * 0.62;
    mat_oriented(
        model,
        vec3(shaft_center.x, 0.03, shaft_center.z),
        width + 0.32,
        1.5,
        dark_well,
        yaw,
    );
    for edge in [-1., 1.] {
        block_oriented(
            model,
            shaft_center + tangent * (edge * (width * 0.5 + 0.12)) + Vec3::Y * 0.035,
            vec3(0.12, 0.07, 1.52),
            0x5f4739,
            yaw,
        );
    }
    // The entry landing starts just outside the original furniture footprint.
    let base = portal.threshold - forward * 1.22;
    block_oriented(
        model,
        vec3(base.x, 0.055, base.z),
        vec3(width + 0.24, 0.11, 0.3),
        0xb99065,
        yaw,
    );

    let mut tread_centers = Vec::with_capacity(count as usize);
    for index in 0..count {
        let t = index as f32;
        let step_center = portal.threshold - forward * ((count as f32 - 1. - t) * run);
        let step_y = if up { 0.12 + t * 0.22 } else { 0.12 - t * 0.01 };
        tread_centers.push(vec3(step_center.x, step_y, step_center.z));
        block_oriented(
            model,
            vec3(step_center.x, step_y - 0.055, step_center.z),
            vec3(width, 0.11, 0.31),
            if index % 2 == 0 { tread } else { wood },
            yaw,
        );
        // Visible risers and inset nosings keep the half-metre steps readable.
        block_oriented(
            model,
            vec3(
                (step_center - forward * 0.15).x,
                step_y - 0.13,
                (step_center - forward * 0.15).z,
            ),
            vec3(width - 0.04, 0.16, 0.045),
            if up { 0x8b6347 } else { 0x735b4a },
            yaw,
        );
        block_oriented(
            model,
            vec3(
                (step_center + forward * 0.105).x,
                step_y + 0.003,
                (step_center + forward * 0.105).z,
            ),
            vec3(width - 0.08, 0.018, 0.045),
            if up { 0xeac48d } else { 0x665444 },
            yaw,
        );
    }

    // Solid side stringers physically connect the treads to the foyer landing.
    if let (Some(first), Some(last)) = (tread_centers.first(), tread_centers.last()) {
        for edge in [-1., 1.] {
            model.rod(
                *first + tangent * (edge * (width * 0.5 + 0.08)) + Vec3::Y * -0.08,
                *last + tangent * (edge * (width * 0.5 + 0.08)) + Vec3::Y * -0.08,
                0.22,
                if up { 0x866044 } else { 0x735b4a },
            );
        }
    }

    let rail_color = if up { 0x9b704b } else { 0x765b48 };
    for edge in [-1., 1.] {
        let rail_offset = tangent * (edge * (width * 0.5 + 0.12));
        let a = base + rail_offset + Vec3::Y * if up { 0.42 } else { 0.28 };
        let b = portal.threshold + rail_offset + Vec3::Y * if up { 1.38 } else { 0.13 };
        stair_rail(model, a, b, if up { 0.26 } else { 0.1 }, rail_color);
        model.block(a, Vec3::splat(0.11), 0.035, 0xcca779);
        model.block(b, Vec3::splat(0.11), 0.035, 0xcca779);
    }
    if !up {
        // A darker surface below the falling flight makes the well read deeper.
        mat_oriented(
            model,
            vec3(shaft_center.x, 0.031, shaft_center.z),
            width - 0.1,
            1.2,
            0xa98d72,
            yaw,
        );
    }
}

/// Build a room's portal architecture from the same records used by movement.
pub fn draw_portals(model: &mut Model, scene: SceneId) {
    for portal in portal_specs(scene) {
        match portal.kind {
            PortalKind::Door => draw_doorway(model, portal),
            PortalKind::Outdoor
                if portal.source == SceneId::Loft && portal.destination == SceneId::Porch =>
            {
                draw_entry_threshold(model, portal)
            }
            PortalKind::Outdoor => draw_doorway(model, portal),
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

pub fn portal_target(scene: SceneId, ray: Ray3d) -> Option<SceneId> {
    portal_hit(scene, ray).map(|(_, portal)| portal.destination)
}
