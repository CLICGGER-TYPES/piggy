//! Local-space animation channels. One shared clock per prop keeps multi-part
//! fish, their stripes and fins in sync through feeding and scene rebuilds.
use super::{Game, model::*, play::PigActivity, surface::Pattern};
use bevy::prelude::*;

pub const GLOBE_COLORS: [u32; 4] = [0x33ffea, 0x429aff, 0x41ff84, 0xffb13d];

#[derive(Clone, Copy, Default)]
pub struct PropState {
    pub off: bool,
    /// Persistent water flow for the shower; lights and appliances use `off`.
    pub running: bool,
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
    ShowerDrop(usize),
    ShowerFoam(usize),
    ShowerStream(usize),
    ClockHand,
    Chime,
    CeilingFan,
    Pinwheel,
    ClickPulse,
    SoundPulse,
    TrainCar(usize),
    WashCycle,
    Airflow,
    Steam,
    Vacuum,
    Toast,
    Pedal,
    KiteTail,
    Swing,
    Vinyl,
    ToyBoxLid,
    ToyBounce,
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
    library: Res<Library>,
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
                let drift = if game.breeze {
                    (now * 0.075).sin() * 0.58
                } else {
                    0.
                };
                tr.translation =
                    camera.translation + *camera.forward() * 55. + *camera.right() * drift;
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
                let frame = library.screen(game.scene, game.style, part.prop == desk, now);
                if &material.0 != frame {
                    material.0 = frame.clone();
                }
            }
            Motion::ShowerDrop(i) => {
                shown = state.running;
                if shown {
                    let f = i as f32;
                    let phase = (now * 2.8 + f * 0.618).fract();
                    tr.translation.y -= phase * 0.64;
                    tr.translation.x += (now * 3.1 + f).sin() * 0.025;
                    tr.scale.y *= 0.7 + phase * 0.55;
                }
            }
            Motion::ShowerFoam(i) => {
                shown = state.running;
                let f = i as f32;
                tr.translation.y += (now * 1.7 + f * 0.8).sin() * 0.025;
                tr.scale *= 0.84 + (now * 2.2 + f).sin().abs() * 0.2;
            }
            Motion::ShowerStream(i) => {
                shown = state.running;
                let phase = now * 4.3 + i as f32 * 0.8;
                tr.translation.x += phase.sin() * 0.018;
                tr.translation.y += phase.cos() * 0.012;
            }
            Motion::ClockHand => {
                let pivot = vec3(0., 1.83, 0.125);
                let spin = Quat::from_rotation_z(-now * 0.42);
                tr.translation = pivot + spin * (part.rest.translation - pivot);
                tr.rotation = spin * part.rest.rotation;
            }
            Motion::Chime => {
                let sway = (now * 3.1 + tr.translation.x * 2.7).sin() * 0.055;
                tr.translation.x += sway;
                tr.rotation = Quat::from_rotation_x(sway * 1.4) * part.rest.rotation;
            }
            Motion::CeilingFan => {
                let pivot = vec3(0., -0.59, 0.);
                let spin = Quat::from_rotation_y(now * 3.2);
                tr.translation = pivot + spin * (part.rest.translation - pivot);
                tr.rotation = spin * part.rest.rotation;
            }
            Motion::Pinwheel => {
                let pivot = vec3(0., 1.54, 0.);
                let spin = Quat::from_rotation_z(now * 5.4);
                tr.translation = pivot + spin * (part.rest.translation - pivot);
                tr.rotation = spin * part.rest.rotation;
            }
            Motion::ClickPulse | Motion::SoundPulse => {
                shown = age < 1.5;
                if shown {
                    let pulse = (age * 9.).sin().abs();
                    tr.scale *= 0.8 + pulse * 0.7;
                    tr.translation.y += pulse * 0.08;
                }
            }
            Motion::TrainCar(i) => {
                shown = age < 5.;
                if shown {
                    let phase = now * 0.82 + i as f32 * 2.1;
                    tr.translation.x = phase.cos() * 0.64;
                    tr.translation.z = phase.sin() * 0.64;
                    tr.rotation = Quat::from_rotation_y(-phase) * part.rest.rotation;
                }
            }
            Motion::WashCycle => {
                tr.rotate_local_z(now * 2.6);
                tr.translation.x += (now * 2.6).sin() * 0.025;
            }
            Motion::Airflow => {
                shown = !state.off;
                tr.translation.x += (now * 3.6 + tr.translation.x * 5.).sin() * 0.07;
                tr.translation.y += (now * 2.1).sin() * 0.04;
            }
            Motion::Steam => {
                shown = !state.off;
                let phase = (now * 0.62 + tr.translation.y).fract();
                tr.translation.y += phase * 0.19;
                tr.translation.x += (now * 2.2 + tr.translation.y).sin() * 0.025;
                tr.scale *= 0.75 + phase * 0.35;
            }
            Motion::Vacuum => {
                let phase = now * 0.72;
                let spin = Quat::from_rotation_y(now * 0.65);
                tr.translation =
                    spin * part.rest.translation + vec3(phase.sin() * 0.28, 0., phase.cos() * 0.28);
                tr.rotation = spin * part.rest.rotation;
            }
            Motion::Toast => {
                shown = age < 2.4;
                if shown {
                    let phase = (age * 2.1).min(1.);
                    tr.translation.y += (phase * std::f32::consts::PI).sin() * 0.52;
                }
            }
            Motion::Pedal => {
                let phase = (now * 3.).sin() * 0.17;
                tr.rotate_local_z(phase);
            }
            Motion::KiteTail => {
                shown = age < 3.8;
                tr.translation.x += (now * 5. + tr.translation.y * 2.).sin() * 0.06;
            }
            Motion::Swing => {
                shown = age < 6.;
                let phase = (age * 2.3).sin() * 0.18;
                tr.rotate_local_x(phase);
                tr.translation.z += phase * 0.16;
            }
            Motion::Vinyl => {
                let pivot = vec3(-0.03, 0., -0.04);
                let spin = Quat::from_rotation_y(now * 2.4);
                tr.translation = pivot + spin * (part.rest.translation - pivot);
                tr.rotation = spin * part.rest.rotation;
            }
            Motion::ToyBoxLid => {
                if age < 1.2 {
                    let lift = (age * 4.2).sin().max(0.);
                    tr.translation.y += lift * 0.11;
                    tr.rotate_local_x(-lift * 0.34);
                }
            }
            Motion::ToyBounce => {
                if age < 1.4 {
                    let phase = age * std::f32::consts::TAU;
                    tr.translation.y += phase.sin().abs() * 0.18;
                    tr.scale *= 1. + phase.sin().abs() * 0.08;
                }
            }
        }
        if shown {
            pose.set_if_neq(tr);
        }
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
