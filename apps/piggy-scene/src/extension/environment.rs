use super::{
    Mood,
    effects::{Motion, Source},
    furniture::*,
    layout::SceneId,
    model::*,
    surface::Pattern,
};
use bevy::prelude::*;

mod loft_windows;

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
                    Pearl(0x94cfc4),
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
            // Loft shell geometry is generated from RoomBounds below. The
            // previous handcrafted shell was a closed 8×7m box and would sit
            // across the expanded room's new side passages.
            SceneId::Loft => {
                super::house::draw_room_details(self, id);
                loft_windows::draw(self, mood);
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
