//! Local-space animation channels. One shared clock per prop keeps multi-part
//! fish, their stripes and fins in sync through feeding and scene rebuilds.
use super::{Game, model::*, play::PigActivity, surface::Pattern};
use bevy::prelude::*;

pub const GLOBE_COLORS: [u32; 4] = [0x33ffea, 0x429aff, 0x41ff84, 0xffb13d];

#[derive(Clone, Copy, Default)]
pub struct PropState {
    pub off: bool,
    pub color: usize,
    pub triggered: Option<f32>,
    pub fed: Option<f32>,
    swim_offset: f32,
}
impl PropState {
    fn age(self, now: f32) -> f32 {
        self.triggered.map_or(f32::INFINITY, |t| now - t)
    }
    fn feed_tick(&mut self, now: f32, dt: f32) {
        let Some(start) = self.fed else { return };
        let age = now - start;
        self.swim_offset += 2.4 * (age.clamp(0., 5.) - (age - dt).clamp(0., 5.));
    }
}

#[derive(Clone, Copy)]
pub enum Source {
    Sky,
    Air,
    Jet,
    Burst,
}

#[derive(Clone, Copy)]
pub enum Motion {
    Backdrop,
    Bubble(Source, usize),
    Fish(usize),
    Plant,
    Globe,
    Orbit,
    Food(usize),
    Flower,
    Droplet(usize),
    Foam,
    Screen,
}
#[derive(Component)]
pub struct Animated {
    pub channel: Motion,
    pub rest: Transform,
    pub prop: Option<usize>,
    pub local: Quat,
}

fn fish_transform(id: usize, time: f32) -> Transform {
    let phase = time * 0.74 + id as f32 * std::f32::consts::TAU / 3.;
    let (s, c) = phase.sin_cos();
    let (s2, c2) = (phase * 2.).sin_cos();
    let yaw = -(0.29 * c2).atan2(0.79 * c);
    Transform::from_xyz(
        0.79 * s,
        1.42 + (id as f32 - 1.) * 0.23 + s2 * 0.091,
        0.145 * s2,
    )
    .with_rotation(
        Quat::from_rotation_y(yaw + (phase * 8.).sin() * 0.075) * Quat::from_rotation_z(0.12 * c2),
    )
}

fn bubble(source: Source, i: usize, time: f32, state: PropState) -> (Vec3, f32) {
    let f = i as f32;
    let a = f * 2.4;
    let (phase, rise, drift) = match source {
        Source::Sky => (
            (time * (0.042 + 0.004 * (f % 5.)) + f * 0.618).fract(),
            4.7,
            0.19,
        ),
        Source::Air => ((time * 0.42 + f * 0.618).fract(), 0.94, 0.038),
        Source::Jet => {
            if state.off {
                return (Vec3::ZERO, 0.);
            }
            ((time * 0.249 + f * 0.618).fract(), 2.95, 0.12)
        }
        Source::Burst => {
            let u = (state.age(time) - f * 0.056) / 2.65;
            if !(0.0..1.).contains(&u) {
                return (Vec3::ZERO, 0.);
            }
            (u, 1.72, 0.25)
        }
    };
    let wave = (time * 1.58 + a).sin();
    let spread = match source {
        Source::Burst | Source::Jet => phase * 0.66,
        _ => 0.,
    };
    (
        vec3(
            wave * drift + spread * a.cos(),
            phase * rise + wave * drift * 0.47,
            (time + a).cos() * drift + spread * a.sin(),
        ),
        (phase * 9.).min((1. - phase) * 6.).clamp(0., 1.),
    )
}

pub fn animate(
    time: Res<Time>,
    mut game: ResMut<Game>,
    camera: Single<&Transform, (With<Camera3d>, Without<Animated>)>,
    mut parts: Query<(
        &Animated,
        &mut Transform,
        &mut Visibility,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
    mut library: ResMut<Library>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let now = time.elapsed_secs();
    let game = &mut *game;
    for state in game.effects.values_mut() {
        state.feed_tick(now, time.delta_secs());
    }
    let desk = game.actors.first().and_then(|a| match a.activity {
        PigActivity::UsingDesk { prop, .. } => Some(prop),
        _ => None,
    });
    for (part, mut pose, mut visibility, mut material) in &mut parts {
        let state = part
            .prop
            .and_then(|id| game.effects.get(&id))
            .copied()
            .unwrap_or_default();
        let age = state.age(now);
        let mut tr = part.rest;
        let mut shown = true;
        match part.channel {
            Motion::Backdrop => {
                tr.translation = camera.translation + *camera.forward() * 55.;
                tr.rotation = camera.rotation;
            }
            Motion::Bubble(source, id) => {
                let (offset, size) = bubble(source, id, now, state);
                shown = size > 0.001;
                tr.translation += offset;
                tr.scale *= size.max(0.001);
                tr.rotation = part.local * camera.rotation;
            }
            Motion::Fish(id) => tr = fish_transform(id, now + state.swim_offset).mul_transform(tr),
            Motion::Plant => {
                let sway = (now * 1.9 + tr.translation.x * 5.).sin() * 0.105;
                tr.rotate_z(sway);
                tr.translation.x -= sway * tr.scale.y * 0.45;
            }
            Motion::Globe | Motion::Orbit => {
                tr.translation.y += (now * 1.6).sin() * 0.049;
                if matches!(part.channel, Motion::Globe) {
                    tr.rotate_local_y(0.29 * now);
                }
            }
            Motion::Food(i) => {
                let f = i as f32;
                let u = (age - f * 0.096) / 1.94;
                shown = (0.0..1.).contains(&u);
                if shown {
                    tr.translation += vec3(
                        (now + f).sin() * 0.08,
                        -u * 1.21,
                        0.68 * (1. - u * 4.).max(0.),
                    );
                }
            }
            Motion::Flower => {
                if age < 6. {
                    let lift = (age * 6.).sin().abs() * (1. - age / 6.);
                    tr.translation.y += 0.12 * lift;
                    tr.scale *= 1. + lift * 0.26;
                }
            }
            Motion::Droplet(i) => {
                let f = i as f32;
                shown = age < 3.;
                if shown {
                    tr.translation.y -= (age * 1.3 + f * 0.618).fract() * 0.66;
                }
            }
            Motion::Foam => {
                let phase = (now * 0.48 + tr.translation.x).rem_euclid(1.);
                tr.scale.x *= 0.72 + phase * 0.52;
                tr.scale.z *= 0.72 + phase * 0.52;
                tr.translation.y += (now * 1.5 + tr.translation.z).sin() * 0.012;
            }
            Motion::Screen => {
                let key = Display(Pattern::Aurora, if part.prop == desk { 5 } else { 2 });
                let handle = library.material(key, &mut materials, &mut images);
                if material.0 != handle {
                    material.0 = handle.clone();
                }
                if let Some(mut screen) = materials.get_mut(&handle) {
                    screen.uv_transform = bevy::math::Affine2::from_scale_angle_translation(
                        vec2(0.68, 1.),
                        0.,
                        vec2(0.16 + 0.158 * (now * 0.94).sin(), 0.),
                    );
                }
            }
        }
        *pose = tr;
        visibility.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

impl Model {
    pub fn bubbles(&mut self, source: Source, center: Vec3, count: usize) {
        for i in 0..count {
            let f = i as f32;
            let dir = vec3((f * 2.4).cos(), 0., (f * 2.4).sin());
            let (origin, width) = match source {
                Source::Sky => (dir * (4.45 + (f * 7. % 5.) * 0.44), 0.14 + f * 0.173 % 0.46),
                Source::Air => (dir * 0.073, 0.035 + f * 0.012 % 0.051),
                Source::Jet => (dir * 0.078, 0.112 + f * 0.081 % 0.23),
                Source::Burst => (dir * 0.143, 0.092 + f * 0.124 % 0.18),
            };
            let p = center + origin;
            let start = self.mark();
            self.orb(
                p,
                Vec3::splat(width),
                Bubble([0x77e9ff, 0x88ffdf, 0xffbafa][i % 3]),
            );
            self.panel(
                p,
                width * 1.04,
                width * 1.04,
                Decal(0xffffff, Pattern::Iridescence, 255),
            );
            self.animate_since(start, Motion::Bubble(source, i));
        }
    }
}
