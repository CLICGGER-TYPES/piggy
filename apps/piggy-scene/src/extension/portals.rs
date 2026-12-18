//! Room portals, their walk targets, hit volumes, and hand-built architecture.
//!
//! The same portal record drives the passage, its clickable volume, and
//! the points used by travel animation. Coordinates are world-space metres.
use super::{
    layout::*,
    model::{Model, WallMotion, WallSurface},
};
use bevy::prelude::*;

const DOOR_WIDTH: f32 = 2.0;
const DOOR_HEIGHT: f32 = 2.4;
const TUNNEL_DEPTH: f32 = 0.9;
const RETURN_STAIR_WIDTH: f32 = 1.7;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum PortalKind {
    Door,
    StairUp,
    StairDown,
    Outdoor,
}

/// Navigation contract shared by portal drawing, clicking, and actor travel.
/// `forward` points from the approach point through the threshold and outward
/// from `source`; `landing` is the exterior foyer/stair foot and `stair_end`
/// is the far end of an exterior flight. `exit` is walkable floor in the
/// destination room. Stair flights use `stair_axis`, independent of the door.
#[derive(Clone, Copy, Debug)]
pub(super) struct Portal {
    pub(super) source: SceneId,
    pub(super) destination: SceneId,
    pub(super) approach: Vec3,
    pub(super) threshold: Vec3,
    /// Exterior foyer/stair foot, after crossing the wall threshold.
    pub(super) landing: Vec3,
    /// Far end of an exterior stair flight (or the outdoor doorway endpoint).
    pub(super) stair_end: Vec3,
    /// Direction along an exterior stair flight, independent of the doorway.
    pub(super) stair_axis: Vec3,
    pub(super) exit: Vec3,
    pub(super) forward: Vec3,
    pub(super) kind: PortalKind,
}

#[derive(Clone, Copy, Debug)]
struct StairRoute {
    approach: Vec3,
    threshold: Vec3,
    forward: Vec3,
    landing: Vec3,
    stair_end: Vec3,
    stair_axis: Vec3,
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
        let approach = threshold
            - forward
                * if matches!(kind, PortalKind::StairUp | PortalKind::StairDown) {
                    1.25
                } else {
                    0.92
                };
        let landing = threshold + forward * 0.55;
        Self {
            source,
            destination,
            approach,
            threshold,
            landing,
            stair_end: landing,
            stair_axis: forward,
            exit,
            forward,
            kind,
        }
    }

    fn stair(
        source: SceneId,
        destination: SceneId,
        route: StairRoute,
        exit: Vec3,
        kind: PortalKind,
    ) -> Self {
        Self {
            source,
            destination,
            approach: route.approach,
            threshold: route.threshold,
            landing: route.landing,
            stair_end: route.stair_end,
            stair_axis: route.stair_axis.normalize(),
            exit,
            forward: route.forward.normalize(),
            kind,
        }
    }

    fn with_route(mut self, approach: Vec3, landing: Vec3, stair_end: Vec3) -> Self {
        self.approach = approach;
        self.landing = landing;
        self.stair_end = stair_end;
        self
    }

    fn tangent(self) -> Vec3 {
        vec3(self.forward.z, 0., -self.forward.x)
    }

    fn yaw(self) -> f32 {
        let tangent = self.tangent();
        (-tangent.z).atan2(tangent.x)
    }

    fn stair_yaw(self) -> f32 {
        let tangent = vec3(self.stair_axis.z, 0., -self.stair_axis.x);
        (-tangent.z).atan2(tangent.x)
    }

    fn hit_center(self) -> Vec3 {
        match self.kind {
            PortalKind::StairUp | PortalKind::StairDown => (self.landing + self.stair_end) * 0.5,
            PortalKind::Door | PortalKind::Outdoor => {
                self.threshold + self.forward * 0.22 + Vec3::Y * 1.2
            }
        }
    }

    fn hit_half_extents(self) -> Vec3 {
        match self.kind {
            PortalKind::StairUp | PortalKind::StairDown => vec3(
                (self.stair_end - self.landing).xz().length() * 0.5 + 0.42,
                1.15,
                0.92,
            ),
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
            // Both stair routes begin at the shared front door. The exterior
            // porch branches into lateral flights beyond the room footprint.
            Portal::stair(
                scene,
                SceneId::Upstairs,
                StairRoute {
                    approach: vec3(0., 0., 4.),
                    threshold: vec3(0., 0., 5.),
                    forward: Vec3::Z,
                    landing: vec3(-1.7, 0., 6.25),
                    stair_end: vec3(-3.2, 1.22, 6.25),
                    stair_axis: Vec3::NEG_X,
                },
                vec3(-2.5, 0., -2.66),
                up,
            ),
            Portal::stair(
                scene,
                SceneId::Basement,
                StairRoute {
                    approach: vec3(0., 0., 4.),
                    threshold: vec3(0., 0., 5.),
                    forward: Vec3::Z,
                    landing: vec3(1.7, 0., 6.25),
                    stair_end: vec3(3.2, -0.98, 6.25),
                    stair_axis: Vec3::X,
                },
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
            )
            .with_route(vec3(0., 0., 4.), vec3(0., 0., 6.6), vec3(0., 0., 6.6)),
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
        SceneId::Upstairs => vec![Portal::stair(
            scene,
            SceneId::Loft,
            StairRoute {
                approach: vec3(-2.5, 0., -2.35),
                threshold: vec3(-2.5, 0., -3.5),
                forward: Vec3::NEG_Z,
                landing: vec3(-2.5, 0., -4.15),
                stair_end: vec3(-2.5, -0.98, -5.65),
                stair_axis: Vec3::NEG_Z,
            },
            vec3(-0.75, 0., 5.9),
            down,
        )],
        SceneId::Basement => vec![Portal::stair(
            scene,
            SceneId::Loft,
            StairRoute {
                approach: vec3(2.5, 0., -2.35),
                threshold: vec3(2.5, 0., -3.5),
                forward: Vec3::NEG_Z,
                landing: vec3(2.5, 0., -4.15),
                stair_end: vec3(2.5, 1.22, -5.65),
                stair_axis: Vec3::NEG_Z,
            },
            vec3(0.75, 0., 5.9),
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
                vec3(0., 0., 5.98),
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
                RETURN_STAIR_WIDTH
            } else {
                DOOR_WIDTH
            };
            (along, width, DOOR_HEIGHT + 0.05)
        })
}

fn block_oriented_no_shadow(model: &mut Model, center: Vec3, size: Vec3, color: u32, yaw: f32) {
    model.block_no_shadow(center, size, 0.035, color).rotation = Quat::from_rotation_y(yaw);
}

fn mat_oriented_no_shadow(
    model: &mut Model,
    center: Vec3,
    width: f32,
    depth: f32,
    color: u32,
    yaw: f32,
) {
    model.panel_no_shadow(center, width, depth, color).rotation =
        Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
}
fn sloped_reveal_wall(model: &mut Model, near: Vec3, far: Vec3, height: f32, color: u32) {
    let span = far - near;
    let length = span.xz().length();
    let yaw = (-span.z).atan2(span.x);
    block_oriented_no_shadow(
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
    let width = 3.7;

    // A solid, slightly ajar oak leaf gives the main hall a readable front
    // entrance while keeping the center passage usable from the isometric view.
    let door_mark = model.mark();
    let (door, inset, handle) = if model.aero {
        (0x9fc8bc, 0xc9e1d8, 0xe5bf70)
    } else {
        (0x81563a, 0xb88455, 0xe3bd72)
    };
    let hinge = point - tangent * 0.92;
    let leaf = Quat::from_rotation_y(0.34) * tangent;
    let inside = Quat::from_rotation_y(0.34) * -forward;
    block_oriented_no_shadow(
        model,
        hinge + leaf * 0.81 + Vec3::Y * 1.11,
        vec3(1.62, 2.22, 0.12),
        door,
        yaw + 0.34,
    );
    for y in [0.565, 1.64] {
        block_oriented_no_shadow(
            model,
            hinge + leaf * 0.81 + Vec3::Y * y + inside * 0.07,
            vec3(1.32, 0.84, 0.035),
            inset,
            yaw + 0.34,
        );
    }
    model.orb_no_shadow(
        hinge + leaf * 1.43 + Vec3::Y * 1.05 + inside * 0.13,
        Vec3::splat(0.075),
        handle,
    );
    // Casing remains tied to the wall so it retracts with the near wall.
    let frame = if model.aero { 0xc3d9d4 } else { 0xb48455 };
    for side in [-1., 1.] {
        block_oriented_no_shadow(
            model,
            point + tangent * (side * 1.06) + Vec3::Y * 1.2,
            vec3(0.13, 2.4, 0.18),
            frame,
            yaw,
        );
    }
    block_oriented_no_shadow(
        model,
        point + Vec3::Y * 2.38,
        vec3(2.25, 0.16, 0.18),
        frame,
        yaw,
    );
    model.wall_since(door_mark, WallMotion::Detail(WallSurface::Front));

    // Keep the threshold and two guide inlays visible in cutaway view.
    block_oriented_no_shadow(
        model,
        point + Vec3::Y * 0.074,
        vec3(1.96, 0.16, 0.34),
        frame,
        yaw,
    );
    for side in [-1., 1.] {
        block_oriented_no_shadow(
            model,
            point + Vec3::Y * 0.157 + tangent * (side * 0.13),
            vec3(0.35, 0.015, 0.07),
            0xfff1cc,
            yaw + side * 0.55,
        );
    }
    // A shallow, broad porch begins fully beyond the room's front edge. It
    // joins the centered door to both lateral stair wings without consuming
    // a single interior furnishing tile.
    let (deck, plank, side_finish, cap) = if model.aero {
        (0xd4e4dc, 0xe6eee4, 0xcbded5, 0xe6eee4)
    } else {
        (0xcba878, 0xe4cba3, 0xd5b98e, 0xf0ddb7)
    };
    block_oriented_no_shadow(
        model,
        point + forward * 0.84 + Vec3::Y * 0.055,
        vec3(width, 0.11, 1.62),
        deck,
        yaw,
    );
    for distance in [0.32, 0.72, 1.12, 1.48] {
        mat_oriented_no_shadow(
            model,
            point + forward * distance + Vec3::Y * 0.12,
            width - 0.12,
            0.025,
            plank,
            yaw,
        );
    }
    // Inlaid brass chevrons line up with the three walk-off edges.
    for (x, z, turn) in [(-1.18, 1.04, -1.), (1.18, 1.04, 1.), (0., 1.39, 0.)] {
        let angle = yaw + turn * std::f32::consts::FRAC_PI_2;
        for side in [-1., 1.] {
            block_oriented_no_shadow(
                model,
                point
                    + tangent * x
                    + forward * z
                    + Quat::from_rotation_y(angle) * vec3(side * 0.12, 0.137, 0.),
                vec3(0.32, 0.018, 0.07),
                if model.aero { 0x468779 } else { 0x875323 },
                angle + side * 0.56,
            );
        }
    }
    for side in [-1., 1.] {
        block_oriented_no_shadow(
            model,
            point + tangent * (side * (width * 0.5 - 0.12)) + forward * 0.84 + Vec3::Y * 0.135,
            vec3(0.10, 0.12, 0.88),
            side_finish,
            yaw,
        );
        block_oriented_no_shadow(
            model,
            point + tangent * (side * (width * 0.5 - 0.12)) + forward * 0.84 + Vec3::Y * 0.20,
            vec3(0.12, 0.025, 0.90),
            cap,
            yaw,
        );
    }
}

/// A short, visibly deep passage with tapered reveals and a connected floor.
/// Keep the passage empty so destination rooms and stairs remain visible.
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
    let free_porch_gate = portal.source == SceneId::Porch;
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
    let floor = if model.aero { 0xd7e1d8 } else { 0xc79d6c };

    // A light oak run and paired chamfered side walls draw the eye through the
    // opening. There is no transverse wall at the far end: rooms and daylight
    // remain visible through the passage from both sides.
    let (near_floor, middle_floor, far_floor) = if model.aero {
        (0xe4eee7, 0xd4e2d9, 0xeaf2e9)
    } else {
        (0xd9bd93, 0xcaa574, 0xe5d4b4)
    };
    let floor_strips = if side_door {
        [
            (0.16, near_floor, opening_width - 0.06),
            (0.36, middle_floor, opening_width - 0.30),
            (0.56, far_floor, end_width),
        ]
    } else {
        [
            (0.20, near_floor, opening_width - 0.06),
            (0.57, middle_floor, opening_width - 0.38),
            (0.89, far_floor, opening_width - 0.72),
        ]
    };
    let frame_mark;
    if !free_porch_gate {
        for (distance, color, width) in floor_strips {
            mat_oriented_no_shadow(
                model,
                point + outward * distance + Vec3::Y * 0.03,
                width,
                0.34,
                color,
                yaw,
            );
        }
        frame_mark = model.mark();
        for side in [-1., 1.] {
            let near = point + outward * 0.08 + tangent * (side * (opening_width * 0.5 - 0.25));
            let far = point + outward * reveal_depth + tangent * (side * end_width * 0.5);
            sloped_reveal_wall(model, near, far, 2.22, side_color);
            let reveal = near.lerp(far, 0.58) + Vec3::Y * 0.12;
            model.rod_no_shadow(reveal, reveal + Vec3::Y * 1.96, 0.025, reveal_edge);
        }
    } else {
        frame_mark = model.mark();
    }

    // Keep the passage open; a blended inset here produced dark overdraw and
    // looked like a misplaced door leaf from oblique camera angles.

    // Four-sided casing with a narrow brass reveal, kept inside the wall cut.
    let jamb_offset = opening_width * 0.5 - 0.095;
    let jamb_height = 2.29;
    for side in [-1., 1.] {
        let jamb = point + tangent * (side * jamb_offset) + Vec3::Y * (jamb_height * 0.5);
        block_oriented_no_shadow(model, jamb, vec3(0.19, jamb_height, 0.12), frame, yaw);
        block_oriented_no_shadow(
            model,
            jamb - tangent * (side * 0.055),
            vec3(0.035, 2.25, 0.135),
            edge,
            yaw,
        );
        if free_porch_gate {
            let foot = point + tangent * (side * jamb_offset) + outward * 0.04 + Vec3::Y * 0.06;
            block_oriented_no_shadow(model, foot, vec3(0.24, 0.12, 0.18), frame, yaw);
        }
    }
    block_oriented_no_shadow(
        model,
        point + Vec3::Y * 2.365,
        vec3(opening_width, 0.15, 0.12),
        frame,
        yaw,
    );
    block_oriented_no_shadow(
        model,
        point + Vec3::Y * 2.275,
        vec3(opening_width - 0.08, 0.035, 0.135),
        edge,
        yaw,
    );
    let surface = if outward.z < -0.5 {
        WallSurface::Back
    } else if outward.z > 0.5 {
        WallSurface::Front
    } else if outward.x < -0.5 {
        WallSurface::Left
    } else {
        WallSurface::Right
    };
    model.wall_since(frame_mark, WallMotion::Detail(surface));
    let sill = if model.aero { 0xd8e6dd } else { 0xe2c89f };
    block_oriented_no_shadow(
        model,
        point
            + outward * if free_porch_gate { 0.10 } else { 0.12 }
            + Vec3::Y * if free_porch_gate { 0.035 } else { 0.016 },
        vec3(
            if free_porch_gate {
                opening_width + 0.08
            } else {
                opening_width
            },
            if free_porch_gate { 0.07 } else { 0.028 },
            if free_porch_gate { 0.32 } else { 0.38 },
        ),
        sill,
        yaw,
    );
    for (distance, plank_width) in [(0.2, opening_width), (0.48, opening_width - 0.08)] {
        block_oriented_no_shadow(
            model,
            point + outward * distance + Vec3::Y * 0.018,
            vec3(plank_width, 0.03, 0.27),
            floor,
            yaw,
        );
    }
}

fn stair_rail(model: &mut Model, a: Vec3, b: Vec3, color: u32) {
    model.rod_no_shadow(a, b, 0.05, color);
}

fn draw_return_stair_frame(model: &mut Model, portal: Portal) {
    let point = portal.threshold;
    let tangent = portal.tangent();
    let yaw = portal.yaw();
    let width = RETURN_STAIR_WIDTH;
    let opening_height = DOOR_HEIGHT + 0.05;
    let (frame, edge) = if model.aero {
        (0xc3d9d4, 0x80c4bd)
    } else {
        (0xb48455, 0xe2c393)
    };
    for side in [-1., 1.] {
        let jamb_height = opening_height - 0.15;
        let jamb = point + tangent * (side * (width * 0.5 - 0.08)) + Vec3::Y * (jamb_height * 0.5);
        block_oriented_no_shadow(model, jamb, vec3(0.16, jamb_height, 0.12), frame, yaw);
        block_oriented_no_shadow(
            model,
            jamb - tangent * (side * 0.045),
            vec3(0.03, opening_height - 0.19, 0.135),
            edge,
            yaw,
        );
    }
    let header_y = opening_height - 0.075;
    block_oriented_no_shadow(
        model,
        point + Vec3::Y * header_y,
        vec3(width, 0.15, 0.12),
        frame,
        yaw,
    );
    block_oriented_no_shadow(
        model,
        point + Vec3::Y * (header_y - 0.09),
        vec3(width - 0.08, 0.035, 0.135),
        edge,
        yaw,
    );
}

/// Exterior stair flights branch from the front porch or rear wall threshold.
/// Their complete footprint, including side rails and landings, stays outside
/// the room bounds used by furniture placement.
fn draw_stairs(model: &mut Model, portal: Portal) {
    let axis = portal.stair_axis.normalize_or_zero();
    let tangent = vec3(axis.z, 0., -axis.x);
    let yaw = portal.stair_yaw();
    let up = portal.kind == PortalKind::StairUp;
    let width = 1.35;
    let run = 0.25;
    let count = 6;
    let (wood, tread, nosing, riser, stringer, rail_color, post_cap) = if model.aero {
        (
            if up { 0xc1d9d0 } else { 0xb6d2c8 },
            if up { 0xf0f4ea } else { 0xe6f0e7 },
            0xfaf7e9,
            0xd9e8e0,
            0xd2e3dc,
            0x9abbb0,
            0xe2eee7,
        )
    } else {
        (
            if up { 0xc9a273 } else { 0xbd9d77 },
            if up { 0xf0d8ad } else { 0xe6d0a9 },
            0xf6dfb1,
            0xddbf97,
            0xd6b98e,
            0xb28f69,
            0xe3cba2,
        )
    };

    let base = portal.landing;
    if matches!(portal.source, SceneId::Upstairs | SceneId::Basement) {
        let landing_tone = if model.aero { 0xe8f0e8 } else { 0xead6b4 };
        block_oriented_no_shadow(
            model,
            portal.threshold + axis * 0.31 + Vec3::Y * 0.016,
            vec3(width - 0.05, 0.032, 0.62),
            landing_tone,
            yaw,
        );
    }

    let mut tread_centers = Vec::with_capacity(count as usize);
    for index in 0..count {
        let t = index as f32;
        let step_center = base + axis * ((t + 0.5) * run);
        let step_y = if up { 0.12 + t * 0.21 } else { 0.12 - t * 0.21 };
        tread_centers.push(vec3(step_center.x, step_y, step_center.z));
        block_oriented_no_shadow(
            model,
            vec3(step_center.x, step_y - 0.055, step_center.z),
            vec3(width, 0.11, 0.31),
            if index % 2 == 0 { tread } else { wood },
            yaw,
        );
        // Visible risers and inset nosings keep the half-metre steps readable.
        block_oriented_no_shadow(
            model,
            vec3(
                (step_center - axis * 0.15).x,
                step_y - 0.13,
                (step_center - axis * 0.15).z,
            ),
            vec3(width - 0.04, 0.16, 0.045),
            riser,
            yaw,
        );
        block_oriented_no_shadow(
            model,
            vec3(
                (step_center + axis * 0.105).x,
                step_y + 0.003,
                (step_center + axis * 0.105).z,
            ),
            vec3(width - 0.08, 0.018, 0.045),
            nosing,
            yaw,
        );
    }

    // A full-width end pad makes both the low and high landings legible.
    block_oriented_no_shadow(
        model,
        portal.stair_end + axis * 0.08 + Vec3::Y * 0.055,
        vec3(width + 0.10, 0.07, 0.32),
        wood,
        yaw,
    );

    // Slim, pale stringers connect the treads without forming a dark band
    // visible through the return doorway.
    if let (Some(first), Some(last)) = (tread_centers.first(), tread_centers.last()) {
        for edge in [-1., 1.] {
            model.rod_no_shadow(
                *first + tangent * (edge * (width * 0.5 + 0.025)) + Vec3::Y * -0.08,
                *last + tangent * (edge * (width * 0.5 + 0.025)) + Vec3::Y * -0.08,
                0.11,
                stringer,
            );
        }
    }

    for edge in [-1., 1.] {
        let rail_offset = tangent * (edge * (width * 0.5 + 0.025));
        let first = tread_centers.first().copied().unwrap_or(base);
        let last = tread_centers.last().copied().unwrap_or(portal.stair_end);
        let a = first + rail_offset + Vec3::Y * 0.66;
        let b = last + rail_offset + Vec3::Y * 0.66;
        stair_rail(model, a, b, rail_color);
        for tread in &tread_centers {
            let post = *tread + rail_offset;
            model.rod_no_shadow(
                post + Vec3::Y * 0.64,
                post + Vec3::Y * -0.02,
                0.035,
                rail_color,
            );
        }
        model.block_no_shadow(a, Vec3::splat(0.08), 0.03, post_cap);
        model.block_no_shadow(b, Vec3::splat(0.08), 0.03, post_cap);
    }
}

/// Build a room's portal architecture from the same records used by movement.
pub fn draw_portals(model: &mut Model, scene: SceneId) {
    for portal in portal_specs(scene) {
        match portal.kind {
            PortalKind::Door => draw_doorway(model, portal),
            // Outdoor connections are open path ends. The house's front
            // vestibule stays visible, while landscape entrances have no frame.
            PortalKind::Outdoor
                if portal.source == SceneId::Loft && portal.destination == SceneId::Porch =>
            {
                draw_entry_threshold(model, portal)
            }
            PortalKind::Outdoor => {}
            PortalKind::StairUp | PortalKind::StairDown => {
                if matches!(scene, SceneId::Upstairs | SceneId::Basement) {
                    let mark = model.mark();
                    draw_return_stair_frame(model, portal);
                    model.wall_since(mark, WallMotion::Detail(WallSurface::Back));
                }
                draw_stairs(model, portal);
            }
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
            let yaw = if matches!(portal.kind, PortalKind::StairUp | PortalKind::StairDown) {
                // Stair meshes use local X for their width. The hit box uses
                // local X for the flight length, so rotate it a quarter-turn.
                portal.stair_yaw() + std::f32::consts::FRAC_PI_2
            } else {
                portal.yaw()
            };
            let rotation = Quat::from_rotation_y(yaw);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extension::house::room_bounds;

    #[test]
    fn front_stair_wings_share_the_center_door_and_stay_outside_the_room() {
        let portals = portal_specs(SceneId::Loft);
        let front = portals
            .iter()
            .find(|portal| portal.kind == PortalKind::Outdoor)
            .copied()
            .unwrap();
        let stairs: Vec<_> = portals
            .into_iter()
            .filter(|portal| matches!(portal.kind, PortalKind::StairUp | PortalKind::StairDown))
            .collect();
        assert_eq!(stairs.len(), 2);

        let room_front = room_bounds(SceneId::Loft).world_edges().3;
        for stair in stairs {
            assert_eq!(stair.approach, front.approach);
            assert_eq!(stair.threshold, front.threshold);
            assert_eq!(stair.forward, front.forward);
            assert!(stair.landing.z - 0.92 > room_front);
            assert!(stair.stair_end.z - 0.92 > room_front);

            // The exterior stair hit volume starts outside the centered door
            // click width, so walking straight out still selects the porch.
            let half_length = stair.hit_half_extents().x;
            let inner_x = (stair.landing.x + stair.stair_end.x) * 0.5
                - half_length * stair.stair_axis.x.signum();
            assert!(inner_x.abs() > DOOR_WIDTH * 0.5 + 0.1);

            let hit_rotation =
                Quat::from_rotation_y(stair.stair_yaw() + std::f32::consts::FRAC_PI_2);
            let local_end = hit_rotation.inverse() * (stair.stair_end - stair.hit_center());
            let half = stair.hit_half_extents();
            assert!(local_end.x.abs() < half.x);
            assert!(local_end.z.abs() < half.z);
        }
    }

    #[test]
    fn upper_and_lower_return_stairs_are_beyond_the_rear_wall() {
        for scene in [SceneId::Upstairs, SceneId::Basement] {
            let portal = portal_specs(scene)
                .into_iter()
                .find(|portal| matches!(portal.kind, PortalKind::StairUp | PortalKind::StairDown))
                .unwrap();
            let rear = room_bounds(scene).world_edges().2;
            assert!(portal.approach.z > rear);
            assert_eq!(portal.threshold.z, rear);
            assert!(portal.landing.z + 0.21 < rear);
            assert!(portal.stair_end.z + 0.21 < rear);
            assert!(portal.hit_center().z + portal.hit_half_extents().x < rear);
            let opening = wall_opening(scene, super::super::house::Surface::WallBack).unwrap();
            assert_eq!(opening.1, RETURN_STAIR_WIDTH);
            assert_eq!(opening.2, DOOR_HEIGHT + 0.05);
        }
    }
}
