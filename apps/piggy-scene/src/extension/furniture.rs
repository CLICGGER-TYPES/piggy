use super::{Mood, layout::Kind, model::*, surface::Pattern};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

pub const OAK: Finish = Wood(0xe8a769);
pub const HONEY: Finish = Wood(0xffcd89);
pub const WALNUT: Finish = Wood(0x99543a);
pub const IVORY: u32 = 0xfff1d0;
const LEAF: [u32; 4] = [0x23795a, 0x66ab5c, 0x9bc65b, 0x368558];
const BOOKS: [u32; 7] = [
    0xe7674b, 0x4c9094, 0xf4c157, 0xffe8bd, 0x415473, 0x9eb955, 0xbe6371,
];

impl Model {
    pub fn furniture(&mut self, k: Kind, on: bool, mood: Mood) {
        use Kind::*;
        match k {
            Sofa => self.sofa(),
            Bed => self.bed(),
            Tea => self.tea(),
            Desk => self.desk(),
            Shelf => self.shelf(),
            Lamp | Lantern => self.lamp(k == Lantern, on),
            Monstera => self.plant(Vec3::ZERO, 1.04, false),
            Succulent => self.plant(Vec3::ZERO, 0.55, true),
            Rug => {
                self.drum(Vec3::Y * 0.015, 3.41, 0.03, Cloth(0xc26541));
                self.mat(Vec3::Y * 0.032, 3.4, 3.4, Map(0xffffff, Pattern::Carpet));
            }
            Umbrella | Bistro => self.cafe(k == Umbrella),
            Bench | Chair => self.bench(k == Chair),
            Flowers => self.flowers(),
            Fountain => self.fountain(),
            Citrus => self.citrus(),
            Pier => self.pier(),
            Lights => self.string(on, mood),
        }
    }
    fn legs(&mut self, x: f32, z: f32, h: f32, w: f32) {
        for i in [-1., 1.] {
            for j in [-1., 1.] {
                self.rod(
                    vec3(x * i, h, z * j),
                    vec3((x + 0.053) * i, 0.02, (z + 0.05) * j),
                    w,
                    WALNUT,
                );
            }
        }
    }
    fn pillow(&mut self, p: Vec3, w: f32, c: u32, angle: f32) {
        let rotation = Quat::from_rotation_z(angle) * Quat::from_rotation_x(-0.26);
        self.block(p, vec3(w, w, 0.25), 0.115, Cloth(c)).rotation = rotation;
        self.orb(
            p + rotation * Vec3::Z * 0.124,
            Vec3::splat(0.064),
            Cloth(IVORY),
        );
    }
    fn sofa(&mut self) {
        self.legs(0.98, 0.3, 0.25, 0.11);
        self.block(
            vec3(0., 0.245, 0.),
            vec3(2.42, 0.31, 0.99),
            0.105,
            Cloth(0x277267),
        );
        self.block(
            vec3(0., 0.282, 0.),
            vec3(2.44, 0.048, 1.),
            0.023,
            Cloth(0x76bd95),
        );
        for x in [-1., 1.] {
            self.block(
                vec3(x * 1.074, 0.52, 0.),
                vec3(0.36, 0.6, 1.02),
                0.17,
                Cloth(0x48a28a),
            );
            self.block(
                vec3(x * 0.46, 0.462, 0.1),
                vec3(0.925, 0.25, 0.815),
                0.118,
                Cloth(0x79c3a0),
            );
            self.block(
                vec3(x * 0.47, 0.76, -0.33),
                vec3(0.952, 0.86, 0.372),
                0.18,
                Cloth(0x58ae93),
            )
            .rotate_x(-0.12);
            for y in [0.79, 0.995] {
                for dx in [-0.21, 0.21] {
                    self.orb(
                        vec3(x * 0.47 + dx, y, -0.145 - (y - 0.76) * 0.12),
                        Vec3::splat(0.053),
                        Cloth(0x347965),
                    );
                }
            }
        }
        self.pillow(vec3(-0.64, 0.793, 0.09), 0.485, 0xffbb54, 0.22);
        self.pillow(vec3(0.6, 0.813, 0.045), 0.515, 0xffd9af, -0.26);
        self.pillow(vec3(0.28, 0.75, 0.215), 0.4, 0xee7763, 0.17);
    }
    fn bed(&mut self) {
        self.legs(0.786, 0.99, 0.33, 0.138);
        self.block(vec3(0., 0.305, 0.), vec3(1.95, 0.28, 2.45), 0.084, OAK);
        self.block(vec3(0., 0.758, -1.132), vec3(1.93, 1.21, 0.165), 0.08, OAK);
        self.block(
            vec3(0., 0.97, -1.025),
            vec3(1.73, 0.61, 0.123),
            0.057,
            Cloth(0xe59960),
        );
        for i in -2..=2 {
            self.orb(
                vec3(i as f32 * 0.326, 1.049, -0.961),
                Vec3::splat(0.056),
                Brass,
            );
        }
        self.block(
            vec3(0., 0.552, 0.),
            vec3(1.865, 0.34, 2.29),
            0.148,
            Cloth(IVORY),
        );
        for x in [-0.426, 0.426] {
            self.block(
                vec3(x, 0.803, -0.66),
                vec3(0.827, 0.256, 0.563),
                0.126,
                Cloth(0xfff6e3),
            )
            .rotate_x(0.105);
        }
        self.block(
            vec3(0., 0.674, 0.405),
            vec3(1.916, 0.31, 1.587),
            0.15,
            Cloth(0xdd735a),
        );
        for i in -2..=2 {
            for j in 0..3 {
                let c = if (i + j) % 2 == 0 { 0xe9826a } else { 0xf59c79 };
                self.block(
                    vec3(i as f32 * 0.364, 0.803, 0.084 + j as f32 * 0.357),
                    vec3(0.363, 0.103, 0.359),
                    0.05,
                    Cloth(c),
                );
            }
        }
        self.block(
            vec3(0., 0.819, -0.208),
            vec3(1.941, 0.16, 0.36),
            0.079,
            Cloth(0xffd3a3),
        );
        for z in [-0.308, -0.09] {
            self.block(
                vec3(0., 0.897, z),
                vec3(1.83, 0.012, 0.021),
                0.005,
                0xf09369,
            );
        }
        self.block(
            vec3(0., 0.853, 0.861),
            vec3(1.925, 0.082, 0.365),
            0.04,
            Cloth(0xe9a541),
        );
        for z in [0.744, 0.972] {
            self.block(vec3(0., 0.895, z), vec3(1.885, 0.008, 0.028), 0.003, IVORY);
        }
    }
    pub fn cup(&mut self, p: Vec3) {
        self.drum(p + Vec3::Y * 0.014, 0.292, 0.025, Glaze(IVORY));
        self.taper(p + Vec3::Y * 0.103, 0.135, 0.192, 0.155, Glaze(0xfff6df));
        self.drum(p + Vec3::Y * 0.182, 0.155, 0.005, Glaze(0x78381b));
        self.hoop(p + vec3(0.097, 0.103, 0.), 0.119, Glaze(IVORY))
            .rotate_x(FRAC_PI_2);
    }
    fn tea(&mut self) {
        self.legs(0.3, 0.515, 0.46, 0.077);
        self.block(vec3(0., 0.412, 0.), vec3(0.77, 0.143, 1.26), 0.053, OAK);
        self.block(vec3(0., 0.516, 0.), vec3(0.958, 0.136, 1.46), 0.061, HONEY);
        self.block(
            vec3(-0.135, 0.603, -0.359),
            vec3(0.382, 0.037, 0.495),
            0.016,
            0x437c82,
        )
        .rotate_y(0.14);
        self.block(
            vec3(-0.135, 0.626, -0.359),
            vec3(0.331, 0.013, 0.399),
            0.005,
            IVORY,
        )
        .rotate_y(0.14);
        self.cup(vec3(0.126, 0.586, 0.223));
        self.drum(vec3(-0.19, 0.606, 0.399), 0.286, 0.032, Glaze(0x659399));
        for x in [-0.242, -0.155] {
            self.drum(vec3(x, 0.652, 0.392), 0.118, 0.06, 0xd68745);
        }
    }
    fn desk(&mut self) {
        self.legs(0.82, 0.33, 0.758, 0.104);
        self.block(vec3(0., 0.77, 0.), vec3(1.974, 0.134, 0.942), 0.059, HONEY);
        for y in [0.58, 0.352] {
            self.block(vec3(0.587, y, -0.01), vec3(0.615, 0.213, 0.737), 0.035, OAK);
            self.orb(vec3(0.587, y, 0.371), Vec3::splat(0.076), Brass);
        }
        self.block(
            vec3(-0.044, 0.865, 0.107),
            vec3(0.72, 0.051, 0.452),
            0.023,
            Glaze(0x8895a1),
        );
        self.block(
            vec3(-0.044, 0.895, 0.054),
            vec3(0.584, 0.012, 0.188),
            0.004,
            0x3a4657,
        );
        self.block(
            vec3(-0.044, 1.099, -0.083),
            vec3(0.719, 0.46, 0.042),
            0.019,
            0x394455,
        )
        .rotate_x(-0.19);
        self.block(
            vec3(-0.044, 1.099, -0.06),
            vec3(0.657, 0.399, 0.014),
            0.006,
            Glow(0x63ccdc, 1),
        )
        .rotate_x(-0.19);
        self.drum(vec3(-0.729, 0.872, -0.163), 0.315, 0.065, Brass);
        self.rod(
            vec3(-0.729, 0.875, -0.163),
            vec3(-0.815, 1.39, -0.163),
            0.043,
            0x395354,
        );
        self.rod(
            vec3(-0.815, 1.39, -0.163),
            vec3(-0.559, 1.515, -0.068),
            0.05,
            Brass,
        );
        self.taper(
            vec3(-0.56, 1.45, -0.06),
            0.34,
            0.165,
            0.185,
            Glaze(0x347671),
        )
        .rotate_z(0.24);
        self.orb(
            vec3(-0.543, 1.367, -0.053),
            Vec3::splat(0.132),
            Glow(0xffc76a, 6),
        );
        self.light(vec3(-0.528, 1.275, 0.038), 13800.);
        self.plant(vec3(0.64, 0.839, -0.03), 0.393, true);
    }
    fn shelf(&mut self) {
        self.block(
            vec3(0., 1.17, -0.331),
            vec3(1.96, 2.31, 0.104),
            0.04,
            WALNUT,
        );
        for x in [-0.918, 0.918] {
            self.block(vec3(x, 1.17, 0.), vec3(0.118, 2.33, 0.736), 0.045, OAK);
        }
        self.block(vec3(0., 0.292, 0.), vec3(1.84, 0.567, 0.73), 0.04, OAK);
        for x in [-0.433, 0.433] {
            self.block(
                vec3(x, 0.315, 0.368),
                vec3(0.828, 0.464, 0.043),
                0.02,
                HONEY,
            );
            self.orb(vec3(x * 0.315, 0.315, 0.414), Vec3::splat(0.074), Brass);
        }
        for j in 0..5 {
            let y = 0.57 + j as f32 * 0.446;
            self.block(vec3(0., y, 0.), vec3(1.997, 0.08, 0.795), 0.028, HONEY);
            if j == 4 {
                break;
            }
            for i in 0..11 {
                if j == 2 && i > 6 {
                    continue;
                }
                let x = -0.758 + i as f32 * 0.15;
                let h = 0.255 + ((i + 3 * j) * 23 % 6) as f32 * 0.021;
                self.block(
                    vec3(x, y + 0.04 + h * 0.5, 0.053),
                    vec3(0.126, h, 0.417),
                    0.012,
                    BOOKS[(i + j * 3) % 7],
                );
                self.block(
                    vec3(x, y + 0.11, 0.265),
                    vec3(0.111, 0.023, 0.008),
                    0.003,
                    0xffd898,
                );
            }
        }
        self.plant(vec3(0.575, 1.508, 0.052), 0.366, true);
        self.plant(vec3(-0.477, 2.394, 0.022), 0.47, true);
    }
    fn lamp(&mut self, outdoor: bool, on: bool) {
        let metal = if outdoor { Matte(0x284846) } else { Brass };
        self.drum(Vec3::Y * 0.058, 0.476, 0.107, metal);
        self.taper(Vec3::Y * 0.139, 0.261, 0.115, 0.136, metal);
        self.drum(Vec3::Y * 0.96, 0.061, 1.75, metal);
        self.orb(Vec3::Y * 1.69, Vec3::splat(0.154), Brass);
        let linen = if on { Glow(0xffc364, 3) } else { Cloth(IVORY) };
        if outdoor {
            self.taper(Vec3::Y * 1.994, 0.333, 0.418, 0.506, linen);
            for s in [-1., 1.] {
                for t in [-1., 1.] {
                    self.rod(
                        vec3(0.115 * s, 1.729, 0.115 * t),
                        vec3(0.15 * s, 2.27, 0.15 * t),
                        0.031,
                        metal,
                    );
                }
            }
            self.taper(Vec3::Y * 2.33, 0.62, 0.12, 0.237, metal);
            self.orb(Vec3::Y * 2.46, Vec3::splat(0.11), Brass);
        } else {
            self.taper(Vec3::Y * 1.97, 0.786, 0.46, 0.549, linen);
            self.drum(Vec3::Y * 1.701, 0.794, 0.036, Brass);
            self.drum(Vec3::Y * 2.244, 0.473, 0.032, Brass);
            self.rod(vec3(0.224, 1.71, 0.), vec3(0.224, 1.375, 0.), 0.012, Brass);
            self.orb(vec3(0.224, 1.37, 0.), Vec3::splat(0.052), Brass);
        }
        if on {
            self.light(vec3(0., 1.628, 0.075), 26800.);
        }
    }
    pub fn plant(&mut self, p: Vec3, s: f32, small: bool) {
        self.taper(
            p + Vec3::Y * 0.26 * s,
            s * 0.403,
            s * 0.598,
            0.512 * s,
            Glaze(if small { 0xe17a4d } else { IVORY }),
        );
        self.drum(
            p + Vec3::Y * 0.48 * s,
            0.629 * s,
            0.094 * s,
            Glaze(if small { 0xf19a63 } else { 0xe4aa65 }),
        );
        self.drum(p + Vec3::Y * 0.524 * s, 0.542 * s, 0.029 * s, 0x65432d);
        for i in 0..11 {
            let a = i as f32 * 2.4;
            let h = if small {
                0.714 + 0.063 * (i % 3) as f32
            } else {
                0.88 + 0.179 * (i % 5) as f32
            };
            let dir = vec3(a.cos(), 0., a.sin());
            let center = p + s * (dir * (if small { 0.166 } else { 0.31 }) + Vec3::Y * h);
            let tilt = Quat::from_rotation_arc(Vec3::Y, (dir + Vec3::Y * (h - 0.35)).normalize());
            self.rod(p + Vec3::Y * 0.52 * s, center, 0.022 * s, LEAF[0]);
            let length = if small { 0.371 } else { 0.571 };
            self.orb(center, vec3(length * 0.578, length, 0.112) * s, LEAF[i % 4])
                .rotation = tilt * Quat::from_rotation_y(a);
            if !small {
                self.rod(
                    center,
                    center + tilt * Vec3::Y * 0.243 * s,
                    0.015 * s,
                    LEAF[2],
                );
            }
        }
    }
    fn bench(&mut self, chair: bool) {
        let half = if chair { 0.401 } else { 0.964 };
        self.legs(half - 0.109, 0.249, 0.497, 0.076);
        for i in 0..4 {
            self.block(
                vec3(0., 0.473, -0.281 + 0.18 * i as f32),
                vec3(half * 2., 0.083, 0.169),
                0.032,
                HONEY,
            );
        }
        for x in [half - 0.119, -half + 0.119] {
            self.rod(vec3(x, 0.255, -0.282), vec3(x, 1.092, -0.42), 0.076, WALNUT);
        }
        for i in 0..3 {
            self.block(
                vec3(0., 0.646 + 0.179 * i as f32, -0.32 - i as f32 * 0.03),
                vec3(half * 2., 0.159, 0.067),
                0.03,
                OAK,
            )
            .rotate_x(-0.16);
        }
        self.block(
            vec3(0., 0.567, 0.),
            vec3(half * 1.85, 0.118, 0.635),
            0.057,
            Cloth(if chair { 0xd75c43 } else { 0x68a998 }),
        );
        if !chair {
            self.pillow(vec3(-0.618, 0.841, -0.099), 0.436, 0xffb44c, 0.23);
        }
    }
    fn cafe(&mut self, umbrella: bool) {
        let w = if umbrella { 1.51 } else { 0.972 };
        self.drum(Vec3::Y * 0.083, w * 0.52, 0.164, 0x305252);
        self.drum(Vec3::Y * 0.46, 0.109, 0.892, Brass);
        self.drum(Vec3::Y * 0.847, w, 0.089, OAK);
        self.drum(Vec3::Y * 0.899, w * 0.992, 0.042, Glaze(IVORY));
        self.cup(vec3(0.256, 0.923, 0.095));
        self.cup(vec3(-0.252, 0.923, -0.123));
        if umbrella {
            self.drum(Vec3::Y * 1.69, 0.064, 1.97, WALNUT);
            self.taper(Vec3::Y * 2.293, 2.391, 0.17, 0.577, Cloth(0xdc6041));
            for i in 0..16 {
                let a = TAU * i as f32 / 16.;
                let dir = vec3(a.cos(), 0., a.sin());
                let stripe = if i % 2 == 0 { IVORY } else { 0xef8051 };
                self.orb(
                    dir * 0.795 + Vec3::Y * 2.233,
                    vec3(0.983, 0.103, 0.437),
                    Cloth(stripe),
                )
                .rotation = Quat::from_rotation_y(-a) * Quat::from_rotation_z(-0.48);
                self.rod(
                    dir * 0.053 + Vec3::Y * 2.59,
                    dir * 1.204 + Vec3::Y * 2.013,
                    0.029,
                    HONEY,
                );
            }
            self.orb(Vec3::Y * 2.63, Vec3::splat(0.162), Brass);
        }
    }
    fn flowers(&mut self) {
        for i in 0..2 {
            self.block(
                vec3(0., 0.109 + 0.195 * i as f32, 0.),
                vec3(1.955, 0.188, 0.978),
                0.037,
                OAK,
            );
        }
        self.block(Vec3::Y * 0.4, vec3(1.834, 0.057, 0.844), 0.024, 0x623429);
        for x in [-0.88, 0.88] {
            for z in [-0.412, 0.412] {
                self.block(vec3(x, 0.219, z), vec3(0.126, 0.438, 0.126), 0.024, WALNUT);
            }
        }
        for i in 0..12 {
            let p = vec3(
                -0.741 + 0.293 * (i % 6) as f32,
                0.417,
                -0.19 + 0.363 * (i / 6) as f32,
            );
            self.blossom(p, i);
        }
    }
    pub fn blossom(&mut self, p: Vec3, i: usize) {
        let top = p + Vec3::Y * (0.221 + (i * 7 % 5) as f32 * 0.053);
        self.rod(p, top, 0.021, LEAF[0]);
        for side in [-1., 1.] {
            self.orb(
                p + vec3(side * 0.076, 0.125, 0.),
                vec3(0.242, 0.097, 0.118),
                LEAF[i % 4],
            )
            .rotate_z(0.64 * side);
        }
        for j in 0..5 {
            let a = j as f32 * TAU / 5.;
            self.orb(
                top + vec3(a.sin(), a.cos(), -a.cos()) * 0.069,
                Vec3::splat(0.125),
                [0xffb314, 0xff6480, IVORY, 0xe76036, 0xbb91ee][i % 5],
            );
        }
        self.orb(top + vec3(0., 0.045, 0.052), Vec3::splat(0.092), 0xffcc35);
    }
    fn fountain(&mut self) {
        for (y, d, h) in [
            (0.092, 1.99, 0.184),
            (0.233, 1.885, 0.204),
            (0.363, 1.98, 0.147),
            (0.693, 0.32, 0.69),
            (0.969, 0.876, 0.141),
        ] {
            self.drum(Vec3::Y * y, d, h, Map(0xe1d7bf, Pattern::Stone));
        }
        for (y, w) in [(0.437, 1.751), (1.045, 0.784)] {
            self.drum(Vec3::Y * y, w, 0.018, Glaze(0x52cbd7));
        }
        for i in 0..12 {
            let a = i as f32 * TAU / 12.;
            let dir = vec3(a.cos(), 0., a.sin());
            self.rod(
                dir * 0.412 + Vec3::Y * 1.051,
                dir * 0.607 + Vec3::Y * 0.441,
                0.033,
                Glaze(0x8feffe),
            );
        }
        self.taper(Vec3::Y * 1.219, 0.18, 0.054, 0.398, Glaze(0x9eeaf1));
        self.orb(Vec3::Y * 1.458, Vec3::splat(0.102), Glow(0xc2ffff, 1));
    }
    fn citrus(&mut self) {
        self.taper(Vec3::Y * 0.32, 0.512, 0.789, 0.62, Glaze(0xde7143));
        self.drum(Vec3::Y * 0.597, 0.821, 0.131, Glaze(0xf2965e));
        self.drum(Vec3::Y * 0.967, 0.103, 0.85, WALNUT);
        self.orb(Vec3::Y * 1.613, Vec3::splat(0.846), LEAF[0]);
        for i in 0..24 {
            let a = i as f32 * 2.4;
            let dir = vec3(a.sin(), (i % 5) as f32 * 0.56 - 1.12, a.cos()).normalize();
            self.orb(
                Vec3::Y * 1.653 + dir * 0.406,
                Vec3::splat(0.401),
                LEAF[i % 4],
            );
            if i % 2 == 0 {
                self.orb(
                    Vec3::Y * 1.624 + dir * 0.593,
                    Vec3::splat(0.172),
                    Glaze(0xff971a),
                );
            }
        }
    }
    fn pier(&mut self) {
        let post = vec3(0.155, 0.45, 0.);
        self.drum(post, 0.29, 0.9, OAK);
        for y in [0.166, 0.22, 0.274] {
            self.drum(post + Vec3::Y * y, 0.326, 0.052, IVORY);
        }
        self.taper(
            vec3(-0.21, 0.238, 0.155),
            0.367,
            0.469,
            0.469,
            Glaze(0x5593a4),
        );
        self.drum(vec3(-0.21, 0.477, 0.155), 0.385, 0.017, 0x29566c);
        self.hoop(vec3(-0.21, 0.467, 0.155), 0.451, Brass)
            .rotate_x(FRAC_PI_2);
        self.rod(
            vec3(0.089, 0.089, 0.1),
            vec3(0.711, 1.602, 0.622),
            0.041,
            WALNUT,
        );
        self.rod(
            vec3(0.711, 1.602, 0.622),
            vec3(0.711, -0.352, 0.622),
            0.009,
            IVORY,
        );
    }
    fn string(&mut self, on: bool, mood: Mood) {
        for x in [-1.893, 1.893] {
            self.block(vec3(x, 1.217, 0.), vec3(0.166, 2.45, 0.165), 0.035, OAK);
            self.orb(vec3(x, 2.467, 0.), Vec3::splat(0.194), Brass);
        }
        let mut prev = vec3(-1.894, 2.4, 0.);
        for i in 1..=16 {
            let u = i as f32 / 8. - 1.;
            let p = vec3(u * 1.894, 2.025 + 0.375 * u * u, 0.);
            self.rod(prev, p, 0.022, 0x42403b);
            prev = p;
            if i % 2 == 0 {
                continue;
            }
            self.drum(p - Vec3::Y * 0.049, 0.065, 0.102, 0x403338);
            self.orb(
                p - Vec3::Y * 0.155,
                vec3(0.148, 0.188, 0.148),
                if on {
                    Glow(0xffc258, if mood == Mood::Day { 5 } else { 9 })
                } else {
                    Glaze(IVORY)
                },
            );
            if on && (i == 3 || i == 13) {
                self.light(p - Vec3::Y * 0.235, 14600.);
            }
        }
    }
}
