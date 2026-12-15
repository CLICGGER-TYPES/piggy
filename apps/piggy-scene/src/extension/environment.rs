use super::{
    Mood,
    effects::{Motion, Source},
    furniture::*,
    layout::SceneId,
    model::*,
    surface::Pattern,
};
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

impl Model {
    pub fn environment(&mut self, id: SceneId, mood: Mood, breeze: bool) {
        if self.aero {
            let mark = self.mark();
            self.panel(Vec3::ZERO, 32., 13.6, Flat(Pattern::Horizon(mood)));
            self.animate_since(mark, Motion::Backdrop);
        }
        if breeze {
            self.bubbles(Source::Sky, Vec3::NEG_Y * 0.69, 29);
        }
        if id != SceneId::Riverside {
            let (left, right, back, front) = super::house::room_bounds(id).world_edges();
            let room_width = right - left;
            let room_depth = front - back;
            let center = vec3((left + right) * 0.5, 0., (back + front) * 0.5);
            if !self.aero {
                let gradient = match mood {
                    Mood::Night => Pattern::Lavender,
                    Mood::Sunset => Pattern::Peach,
                    Mood::Day if id == SceneId::Garden => Pattern::Mint,
                    _ => Pattern::Mist,
                };
                self.mat(vec3(0., -0.65, 0.), 45., 45., Flat(gradient));
                self.shade(center + Vec3::NEG_Y * 0.634, room_width, room_depth, 179);
                self.shade(
                    center + Vec3::NEG_Y * 0.625,
                    room_width * 0.74,
                    room_depth * 0.74,
                    100,
                );
            } else {
                self.block(
                    center + Vec3::NEG_Y * 0.417,
                    vec3(room_width + 0.258, 0.336, room_depth + 0.258),
                    0.15,
                    Pearl(0xf0ffff),
                );
                self.block(
                    center + Vec3::NEG_Y * 0.234,
                    vec3(room_width + 0.302, 0.085, room_depth + 0.302),
                    0.042,
                    Pearl(0x1bcee8),
                );
            }
            if !self.aero {
                self.block(
                    center + Vec3::NEG_Y * 0.393,
                    vec3(room_width + 0.221, 0.326, room_depth + 0.22),
                    0.136,
                    WALNUT,
                );
                self.block(
                    center + Vec3::NEG_Y * 0.244,
                    vec3(room_width + 0.315, 0.13, room_depth + 0.315),
                    0.062,
                    HONEY,
                );
            }
        }
        match id {
            SceneId::Loft if self.aero => {
                self.glass_house(mood);
                super::house::draw_room_details(self, id);
            }
            SceneId::Loft => {
                self.loft(mood);
                super::house::draw_room_details(self, id);
            }
            SceneId::ParlorOne | SceneId::ParlorTwo | SceneId::ParlorThree => {
                super::house::draw_room_details(self, id)
            }
            SceneId::Upstairs | SceneId::Basement => super::house::draw_room_details(self, id),
            SceneId::Porch => super::house::draw_room_details(self, id),
            SceneId::Garden => self.garden(),
            SceneId::Riverside => self.river(),
        }
        super::house::draw_portals(self, id);
    }
    fn planks_room(&mut self, scene: SceneId, deck: bool) {
        let bounds = super::house::room_bounds(scene);
        let (left, right, back, front) = bounds.world_edges();
        let width = right - left;
        let depth = front - back;
        let center_x = (left + right) * 0.5;
        let center_z = (back + front) * 0.5;
        self.block(
            vec3(center_x, -0.146, center_z),
            vec3(width + 0.11, 0.147, depth + 0.11),
            0.057,
            WALNUT,
        );
        let shades = if self.aero && deck {
            [0xffe2ba, 0xfff8eb, 0xffffff, 0xffedc8, 0xffffff]
        } else if self.aero {
            [0xfff7e9, 0xfffff7, 0xfff5e2, 0xffeed5, 0xfffafa]
        } else if deck {
            [0xda934c, 0xeeab68, 0xe99e59, 0xffbf74, 0xf3ad69]
        } else {
            [0xf8c889, 0xffd19b, 0xfbc284, 0xf1b678, 0xffcb89]
        };
        let rows = (depth / 0.35).ceil() as usize;
        for row in 0..rows {
            let mut x = left;
            let z = back + 0.17 + row as f32 * 0.35;
            let mut segment = 0;
            while x < right - 0.01 {
                let length = (1.1 + ((row * 13 + segment * 7) % 6) as f32 * 0.24).min(right - x);
                self.block(
                    vec3(x + length * 0.5, -0.047, z),
                    vec3((length - 0.006).max(0.02), 0.094, 0.347),
                    0.011,
                    Wood(shades[(row * 17 + segment * 7) % 5]),
                );
                x += length;
                segment += 1;
            }
        }
    }
    fn planks(&mut self, deck: bool) {
        self.block(vec3(0., -0.146, 0.), vec3(8.11, 0.147, 7.11), 0.057, WALNUT);
        let shades = if self.aero && deck {
            [0xffe2ba, 0xfff8eb, 0xffffff, 0xffedc8, 0xffffff]
        } else if self.aero {
            [0xfff7e9, 0xfffff7, 0xfff5e2, 0xffeed5, 0xfffafa]
        } else if deck {
            [0xda934c, 0xeeab68, 0xe99e59, 0xffbf74, 0xf3ad69]
        } else {
            [0xf8c889, 0xffd19b, 0xfbc284, 0xf1b678, 0xffcb89]
        };
        for row in 0..20 {
            let mut x = -4.;
            for i in 0..4 {
                let w = if i == 0 {
                    0.63 + (row * 13 % 7) as f32 * 0.249
                } else {
                    2.76_f32.min(4. - x)
                };
                if w < 0.01 {
                    break;
                }
                let z = -3.325 + row as f32 * 0.35;
                self.block(
                    vec3(x + w * 0.5, -0.047, z),
                    vec3(w - 0.006, 0.094, 0.347),
                    0.011,
                    Wood(shades[(row * 17 + i * 7) % 5]),
                );
                if deck {
                    for dx in [0.086, w - 0.086] {
                        self.drum(vec3(x + dx, 0.001, z), 0.029, 0.003, 0x8d583e);
                    }
                }
                x += w;
            }
        }
    }
    fn glass_house(&mut self, mood: Mood) {
        let pearl = Pearl(0xf8ffff);
        self.planks_room(SceneId::Loft, false);
        for (y, h, finish) in [
            (0.108, 0.198, Chrome),
            (0.54, 0.702, pearl),
            (0.973, 0.134, Pearl(0x4bd2ed)),
            (1.08, 0.11, pearl),
            (3.033, 0.17, pearl),
            (3.139, 0.046, Chrome),
        ] {
            self.block(vec3(0., y, -3.566), vec3(8.253, h, 0.26), 0.049, finish);
            self.block(vec3(-4.072, y, 0.), vec3(0.251, h, 7.194), 0.049, finish);
        }
        // A panorama sits behind a bank of individually framed glass panes.
        self.panel(
            vec3(0., 2.019, -3.691),
            8.18,
            2.051,
            Display(Pattern::Panorama(mood), 1),
        );
        for i in 0..=5 {
            let x = -4. + i as f32 * 1.6;
            self.block(vec3(x, 2., -3.486), vec3(0.092, 2.034, 0.151), 0.034, pearl);
            if i < 5 {
                self.block(
                    vec3(x + 0.8, 2., -3.545),
                    vec3(1.535, 1.901, 0.051),
                    0.025,
                    Glass(0x99e9ff, 47),
                );
            }
        }
        for j in 0..=4 {
            let z = -3.484 + j as f32 * 1.739;
            self.block(vec3(-4.019, 2., z), vec3(0.177, 2.105, 0.105), 0.038, pearl);
            if j < 4 {
                self.block(
                    vec3(-4.061, 2., z + 0.87),
                    vec3(0.097, 1.931, 1.716),
                    0.041,
                    Glass(0x56def8, 168),
                );
                self.block(
                    vec3(-4.144, 2., z + 0.87),
                    vec3(0.032, 1.949, 1.716),
                    0.012,
                    Glass(0x6ff4ff, 144),
                );
                for offset in [0., 0.17] {
                    self.block(
                        vec3(-3.999, 2., z + 0.684 + offset),
                        vec3(0.012, 1.734, if offset == 0. { 0.173 } else { 0.047 }),
                        0.005,
                        Glass(0xffffff, 124),
                    )
                    .rotate_x(0.38);
                }
            }
        }
        let sun = if mood == Mood::Night {
            0xa9edff
        } else {
            0xffeb77
        };
        self.drum(vec3(1.412, 2.586, -3.644), 0.543, 0.026, Glow(sun, 5))
            .rotate_x(FRAC_PI_2);
        for (x, y, w) in [
            (-2.32, 2.612, 0.854),
            (-0.538, 2.429, 0.569),
            (2.899, 2.302, 0.741),
        ] {
            for (dx, dy, r) in [
                (-0.361, 0., 0.359),
                (0., 0.104, 0.551),
                (0.373, 0., 0.397),
                (0., -0.023, 0.524),
            ] {
                self.orb(
                    vec3(x + w * dx, y + w * dy, -3.641),
                    vec3(w * r * 1.281, w * r * 0.79, 0.062),
                    if mood == Mood::Night {
                        Pearl(0x41a5d2)
                    } else {
                        Glow(0xfaffff, 2)
                    },
                );
            }
        }
        for x in [-3.955, 3.955] {
            self.block(
                vec3(x, 1.557, -3.456),
                vec3(0.188, 3.149, 0.225),
                0.069,
                pearl,
            );
        }
        for z in [-2.21, 0.473, 2.889] {
            self.rod(vec3(-4., 2.959, z), vec3(-3.768, 2.959, z), 0.058, Chrome);
            self.rod(
                vec3(-3.768, 2.959, z),
                vec3(-3.768, 2.539, z),
                0.025,
                Chrome,
            );
            self.orb(
                vec3(-3.768, 2.438, z),
                Vec3::splat(0.297),
                Glow(0x70ffff, 3),
            );
            self.colored_light(vec3(-3.649, 2.256, z), 2050., 0x35eaff);
        }
        for x in [1.685, 3.554] {
            self.rod(
                vec3(x, 3.041, -3.451),
                vec3(x, 3.041, -3.026),
                0.064,
                Chrome,
            );
            self.rod(
                vec3(x, 3.041, -3.026),
                vec3(x, 2.324, -3.026),
                0.021,
                Chrome,
            );
            self.orb(
                vec3(x, 2.248, -3.026),
                Vec3::splat(0.249),
                Glow(0xffb242, 5),
            );
            self.taper(vec3(x, 2.39, -3.026), 0.403, 0.142, 0.197, pearl);
            self.light(vec3(x, 2.064, -2.947), 7640.);
        }
        if mood != Mood::Night {
            self.mat(
                vec3(0.482, 0.038, -0.493),
                5.196,
                3.877,
                Decal(0xffffbf, Pattern::Sunbeam, 92),
            );
        }
    }
    fn loft(&mut self, mood: Mood) {
        self.planks_room(SceneId::Loft, false);
        // The open sides have a fine brass edge, the closed sides a painted dado.
        self.block(
            vec3(0., -0.054, 3.527),
            vec3(8.121, 0.105, 0.085),
            0.021,
            OAK,
        );
        self.block(
            vec3(4.023, -0.054, 0.),
            vec3(0.082, 0.105, 7.099),
            0.021,
            OAK,
        );
        self.block(
            vec3(-4.073, 1.52, 0.),
            vec3(0.173, 3.138, 7.168),
            0.059,
            Map(0xffebc7, Pattern::Paper),
        );
        self.block(
            vec3(0., 1.52, -3.583),
            vec3(8.193, 3.138, 0.173),
            0.059,
            Map(0xffebc7, Pattern::Paper),
        );
        for j in 0..16 {
            let x = -3.75 + j as f32 * 0.5;
            self.block(
                vec3(x, 0.506, -3.452),
                vec3(0.493, 1.022, 0.109),
                0.018,
                0xa4c5ac,
            );
            if j < 14 {
                self.block(
                    vec3(-3.954, 0.506, x + 0.5),
                    vec3(0.098, 1.022, 0.493),
                    0.018,
                    0xa4c5ac,
                );
            }
        }
        for (y, h, c) in [
            (0.096, 0.182, OAK),
            (1.019, 0.084, Matte(IVORY)),
            (1.089, 0.065, HONEY),
            (3.019, 0.124, Matte(IVORY)),
            (3.133, 0.129, OAK),
        ] {
            self.block(vec3(0., y, -3.503), vec3(8.231, h, 0.254), 0.025, c);
            self.block(vec3(-3.992, y, 0.), vec3(0.255, h, 7.161), 0.025, c);
        }
        for p in [
            vec3(-4.002, 1.554, 3.472),
            vec3(3.979, 1.554, -3.527),
            vec3(-3.963, 1.554, -3.464),
        ] {
            self.block(p, vec3(0.178, 3.129, 0.211), 0.033, OAK);
        }
        self.window(mood);
        // A small gallery of painted hills, suns and gilded frames.
        for (i, z) in [-0.947, 0.164, 1.255].into_iter().enumerate() {
            let y = if i == 1 { 2.166 } else { 1.99 };
            let height = if i == 1 { 1.141 } else { 0.916 };
            self.block(vec3(-3.936, y, z), vec3(0.111, height, 0.9), 0.029, WALNUT);
            self.block(
                vec3(-3.874, y, z),
                vec3(0.018, height - 0.086, 0.812),
                0.008,
                IVORY,
            );
            self.block(
                vec3(-3.86, y, z),
                vec3(0.014, height - 0.216, 0.692),
                0.005,
                [0xf6bd83, 0x86c7c4, 0xf7956b][i],
            );
            self.drum(vec3(-3.843, y + 0.113, z - 0.105), 0.263, 0.026, 0xffed9f)
                .rotate_z(FRAC_PI_2);
            for k in 0..2 {
                self.orb(
                    vec3(
                        -3.822 + k as f32 * 0.011,
                        y - 0.149,
                        z - 0.132 + 0.248 * k as f32,
                    ),
                    vec3(0.018, 0.302, 0.44),
                    [0x427f7e, 0x71a07c, 0x3d646b][(k + i) % 3],
                );
            }
        }
        self.drum(vec3(2.602, 2.211, -3.416), 0.962, 0.155, WALNUT)
            .rotate_x(FRAC_PI_2);
        self.drum(vec3(2.602, 2.211, -3.327), 0.829, 0.036, IVORY)
            .rotate_x(FRAC_PI_2);
        for i in 0..12 {
            let a = i as f32 * std::f32::consts::TAU / 12.;
            self.orb(
                vec3(2.602 + 0.347 * a.sin(), 2.211 + 0.347 * a.cos(), -3.296),
                Vec3::splat(0.039),
                Brass,
            );
        }
        for p in [vec3(2.424, 2.309, -3.285), vec3(2.685, 2.493, -3.285)] {
            self.rod(vec3(2.602, 2.211, -3.285), p, 0.036, 0x62402e);
        }
        for x in [1.729, 3.48] {
            self.rod(vec3(x, 2.051, -3.48), vec3(x, 2.051, -3.186), 0.062, Brass);
            self.orb(
                vec3(x, 1.989, -3.186),
                Vec3::splat(0.257),
                Glow(0xffc369, 3),
            );
            self.taper(vec3(x, 2.119, -3.186), 0.429, 0.159, 0.175, Brass);
            self.light(vec3(x, 1.827, -3.022), 8630.);
        }
        self.shade(vec3(-3.954, 0.006, 0.), 1.636, 13., 90);
        self.shade(vec3(0., 0.007, -3.427), 13., 1.94, 82);
    }
    fn window(&mut self, mood: Mood) {
        let sky = match mood {
            Mood::Day => Pattern::Sky,
            Mood::Sunset => Pattern::Dusk,
            Mood::Night => Pattern::Stars,
        };
        self.panel(vec3(-0.31, 1.977, -3.432), 2.84, 1.89, Flat(sky));
        self.drum(
            vec3(0.43, 2.526, -3.388),
            0.326,
            0.017,
            Glow(
                if mood == Mood::Night {
                    0xabcfff
                } else {
                    0xffe18c
                },
                3,
            ),
        )
        .rotate_x(FRAC_PI_2);
        for i in 0..7 {
            self.orb(
                vec3(
                    -1.571 + 0.384 * i as f32,
                    1.269 + (i as f32 * 2.3).sin() * 0.106,
                    -3.361,
                ),
                vec3(0.618, 0.449, 0.062),
                if mood == Mood::Night {
                    0x314765
                } else {
                    0x81c586
                },
            );
        }
        for i in 0..4 {
            self.block(
                vec3(-1.651 + i as f32 * 0.889, 1.976, -3.302),
                vec3(0.071, 1.89, 0.112),
                0.011,
                IVORY,
            );
        }
        for y in [1.071, 1.961, 2.87] {
            self.block(
                vec3(-0.31, y, -3.309),
                vec3(2.789, 0.073, 0.106),
                0.011,
                IVORY,
            );
        }
        self.block(
            vec3(-0.31, 1.046, -3.385),
            vec3(3.281, 0.126, 0.223),
            0.037,
            HONEY,
        );
        self.rod(
            vec3(-2.056, 2.966, -3.086),
            vec3(1.443, 2.966, -3.086),
            0.062,
            Brass,
        );
        for side in [-1., 1.] {
            let x = -0.31 + side * 1.396;
            self.orb(
                vec3(-0.31 + side * 1.781, 2.966, -3.086),
                Vec3::splat(0.134),
                Brass,
            );
            for i in -2..=2 {
                let f = i as f32;
                let z = -3.117 + 0.073 * (i % 2) as f32;
                self.taper(
                    vec3(x + side * 0.053 + f * 0.069, 2.287, z),
                    0.101,
                    0.229,
                    1.314,
                    Cloth(if i % 2 == 0 { 0xec9262 } else { 0xffbf82 }),
                )
                .rotate_z(side * 0.066 - f * 0.045);
                self.taper(
                    vec3(x + side * 0.08 + f * 0.088, 1.235, z),
                    0.215,
                    0.109,
                    0.83,
                    Cloth(0xf3a56f),
                )
                .rotate_z(f * 0.074);
            }
            self.block(
                vec3(x + side * 0.093, 1.631, -3.087),
                vec3(0.392, 0.098, 0.307),
                0.042,
                Brass,
            );
        }
        if mood != Mood::Night {
            self.mat(
                vec3(0.413, 0.039, -0.214),
                4.326,
                3.715,
                Decal(
                    0xffdf86,
                    Pattern::Sunbeam,
                    if mood == Mood::Day { 102 } else { 151 },
                ),
            );
        }
    }
    fn garden(&mut self) {
        self.block(
            vec3(0., -0.119, 0.),
            vec3(8.16, 0.218, 7.152),
            0.101,
            Map(0x9dcc63, Pattern::Grass),
        );
        for i in 0..9 {
            self.block(
                vec3(-2.021, -0.021, -3.346 + i as f32 * 0.311),
                vec3(4.02, 0.041, 0.306),
                0.011,
                if i % 2 == 0 { HONEY } else { OAK },
            );
        }
        for i in 0..5 {
            for j in 0..5 {
                self.block(
                    vec3(0.652 + i as f32 * 0.728, -0.023, -2.002 + j as f32 * 0.728),
                    vec3(0.709, 0.052, 0.709),
                    0.023,
                    Map(
                        if (i + j) % 3 == 0 { 0xe1c4a4 } else { 0xffe8bd },
                        Pattern::Stone,
                    ),
                );
            }
        }
        for i in 0..8 {
            let f = i as f32;
            self.orb(
                vec3(0.89 - f * 0.292, -0.021, 3.221 - f * 0.518),
                vec3(0.682, 0.076, 0.497),
                Map(0xffe7c3, Pattern::Stone),
            )
            .rotate_y(f * 0.85);
        }
        for i in 0..26 {
            let x = -3.923 + i as f32 * 0.314;
            self.picket(vec3(x, 0.464, -3.598), false);
            if i < 23 {
                self.picket(vec3(-4.112, 0.464, x + 0.502), true);
            }
        }
        for y in [0.227, 0.632] {
            self.block(vec3(0., y, -3.665), vec3(8.228, 0.107, 0.099), 0.02, OAK);
            self.block(vec3(-4.173, y, 0.), vec3(0.092, 0.107, 7.175), 0.02, OAK);
        }
        for x in [-3.944, -0.111] {
            self.block(
                vec3(x, 1.309, -3.594),
                vec3(0.195, 2.659, 0.189),
                0.029,
                WALNUT,
            );
            self.block(
                vec3(x, 2.676, -2.909),
                vec3(0.188, 0.154, 1.938),
                0.021,
                OAK,
            );
        }
        for z in [-3.51, -2.279] {
            self.block(vec3(-2., 2.58, z), vec3(4.34, 0.171, 0.18), 0.028, WALNUT);
        }
        for i in 0..9 {
            self.block(
                vec3(-3.961 + i as f32 * 0.489, 2.765, -2.925),
                vec3(0.158, 0.15, 1.912),
                0.025,
                HONEY,
            );
        }
        for (x, z, s) in [
            (-4.476, -1.922, 1.054),
            (-4.558, 1.631, 0.741),
            (3.45, -3.974, 1.),
            (1.847, -4.292, 0.721),
        ] {
            self.tree(vec3(x, -0.22, z), s);
        }
        for i in 0..64 {
            let f = i as f32;
            let p = if i < 32 {
                vec3(-4.034, 0., -3.321 + f * 0.213)
            } else {
                vec3(-3.916 + (f - 32.) * 0.251, 0., -3.576)
            };
            self.orb(
                p,
                vec3(0.462, 0.43 + (f * 4.).sin() * 0.14, 0.482),
                [0x438e54, 0x7cb752, 0x368451][i % 3],
            );
            if i % 3 == 0 {
                self.blossom(p + Vec3::Y * 0.141, i);
            }
        }
        for i in 0..118 {
            let x = ((i * 77) % 191) as f32 * 0.041 - 3.921;
            let z = ((i * 37) % 125) as f32 * 0.051 - 3.09;
            if (z > 1.112 || (x < 0.14 && z > -0.56)) && (x - 0.51 * z + 0.778).abs() > 0.48 {
                self.orb(
                    vec3(x, 0.016, z),
                    vec3(0.074, 0.076, 0.035),
                    if i % 2 == 0 { 0xc2dd67 } else { 0x66a749 },
                )
                .rotate_z(0.54);
            }
        }
    }
    fn picket(&mut self, p: Vec3, side: bool) {
        let size = if side {
            vec3(0.074, 0.946, 0.212)
        } else {
            vec3(0.212, 0.946, 0.074)
        };
        self.block(p, size, 0.036, IVORY);
    }
    fn tree(&mut self, p: Vec3, s: f32) {
        self.taper(p + Vec3::Y * s, 0.445 * s, 0.224 * s, 2.437 * s, WALNUT);
        for i in 0..10 {
            let a = i as f32 * 2.4;
            let dir = vec3(a.cos(), 0., a.sin());
            let h = 1.681 + i as f32 * 0.115;
            let q = p + s * (dir * (0.693 - i as f32 * 0.062) + Vec3::Y * h);
            self.rod(p + Vec3::Y * 1.174 * s, q, 0.128 * s, OAK);
            self.orb(
                q,
                vec3(1.228, 1.341, 1.265) * s,
                [0x3f9757, 0x67b147, 0x88c54d, 0x54a653, 0x99d159][i / 2],
            );
        }
        self.shade(p + Vec3::Y * 0.233, 3. * s, 2.485 * s, 104);
    }
    fn river(&mut self) {
        self.mat(
            Vec3::NEG_Y * 0.39,
            52.,
            52.,
            if self.aero {
                Lagoon
            } else {
                Map(0xffffff, Pattern::River)
            },
        );
        for i in 0..320 {
            let x = ((i * 149) % 397) as f32 * 0.052 - 10.07;
            let z = ((i * 109) % 313) as f32 * 0.058 - 9.042;
            if x.abs() > 4.16 || z.abs() > 3.72 {
                self.glimmer(vec3(x, -0.28, z));
            }
        }
        for i in 0..14 {
            let x = -14. + i as f32 * 1.28;
            let p = vec3(x, -0.472, -7.958 + (i as f32 * 2.7).cos() * 0.525);
            self.orb(
                p,
                vec3(4.32, 2.451 + (i as f32 * 1.61).sin() * 1.217, 2.762),
                [0x5aa28a, 0x77b8a2, 0x6fae85][i % 3],
            );
        }
        self.planks(true);
        for i in 0..6 {
            let x = -3.924 + i as f32 * 1.571;
            for p in [
                vec3(x, 0., 3.556),
                vec3(4.029, 0., -3.496 + i as f32 * 1.398),
            ] {
                self.drum(p - Vec3::Y * 0.196, 0.245, 0.849, OAK);
                self.drum(p + Vec3::Y * 0.229, 0.266, 0.052, HONEY);
                for k in 0..3 {
                    self.drum(
                        p + Vec3::Y * (0.076 + k as f32 * 0.044),
                        0.271,
                        0.037,
                        IVORY,
                    );
                }
                let mark = self.mark();
                self.hoop(
                    p - Vec3::Y * 0.277,
                    0.731,
                    if self.aero {
                        Glow(0x96fcff, 1)
                    } else {
                        Glaze(0x91e5df)
                    },
                )
                .scale
                .y = 0.062;
                self.animate_since(mark, Motion::Foam);
            }
        }
        for x in [-3.935, -0.084] {
            self.block(
                vec3(x, 1.159, -3.592),
                vec3(0.143, 2.886, 0.166),
                0.031,
                WALNUT,
            );
            self.rod(vec3(x, 1.881, -3.592), vec3(x, 2.459, -2.129), 0.084, Brass);
        }
        for i in 0..13 {
            let x = -4.127 + i as f32 * 0.354;
            let c = if i % 2 == 0 {
                if self.aero {
                    Glass(0x00bfff, 196)
                } else {
                    Cloth(0xe45545)
                }
            } else {
                Cloth(IVORY)
            };
            self.block(vec3(x, 2.69, -2.876), vec3(0.357, 0.112, 1.96), 0.042, c)
                .rotate_x(0.275);
            self.block(vec3(x, 2.327, -1.941), vec3(0.359, 0.304, 0.086), 0.042, c);
            self.orb(vec3(x, 2.184, -1.943), vec3(0.354, 0.225, 0.081), c);
        }
        for x in [-3.771, -2.597, -1.416, -0.243] {
            self.rod(
                vec3(x, 2.651, -2.459),
                vec3(x, 1.957, -2.459),
                0.024,
                WALNUT,
            );
            self.orb(
                vec3(x, 1.823, -2.459),
                vec3(0.246, 0.362, 0.243),
                Glow(0xff903b, 4),
            );
            self.drum(vec3(x, 2.016, -2.459), 0.184, 0.081, Brass);
        }
        // Each adjacent pair of lanterns shares one pool of light.
        for x in [-3.184, -0.830] {
            self.colored_light(
                vec3(x, 1.617, -2.459),
                11600.,
                if self.aero { 0x5bdfff } else { 0xffab58 },
            );
        }
        for i in 0..7 {
            let x = 0.475 + i as f32 * 0.567;
            self.drum(vec3(x, 0.244, -3.577), 0.155, 1.122, OAK);
            self.orb(vec3(x, 0.833, -3.577), Vec3::splat(0.161), Brass);
        }
        self.block(
            vec3(2.161, 0.763, -3.577),
            vec3(3.693, 0.104, 0.12),
            0.032,
            HONEY,
        );
    }
}
