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
        } else if breeze {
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
                    Matte(0xe9e7e4),
                );
                self.block(
                    center + Vec3::NEG_Y * 0.234,
                    vec3(room_width + 0.302, 0.085, room_depth + 0.302),
                    0.042,
                    Matte(0xb5b7be),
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
                let windows = self.mark();
                loft_windows::draw(self, mood);
                self.wall_since(windows, WallMotion::Detail(WallSurface::Back));
            }
            SceneId::ParlorOne
            | SceneId::ParlorTwo
            | SceneId::ParlorThree
            | SceneId::Upstairs
            | SceneId::Basement => {
                super::house::draw_room_details(self, id);
                let windows = self.mark();
                if self.aero
                    && matches!(
                        id,
                        SceneId::ParlorOne
                            | SceneId::ParlorTwo
                            | SceneId::ParlorThree
                            | SceneId::Basement
                    )
                {
                    self.wall_tube_light(id);
                }
                loft_windows::room_window(self, mood, id);
                self.wall_since(windows, WallMotion::Detail(WallSurface::Back));
            }
            SceneId::Porch => {
                super::house::draw_room_details(self, id);
                self.porch_paths();
            }
            SceneId::Garden => self.garden(),
            SceneId::Riverside => self.river(),
        }
        super::house::draw_portals(self, id);
    }
    fn wall_tube_light(&mut self, id: SceneId) {
        let (left, right, back, _) = super::house::room_bounds(id).world_edges();
        let basement = id == SceneId::Basement;
        let count = if basement { 3 } else { 1 };
        let width = if basement { 2.12 } else { 1.84 };
        for n in 0..count {
            let center = left + (right - left) * (n as f32 + 0.5) / count as f32;
            let pos = vec3(center, 2.985, back + 0.31);
            self.block_no_shadow(pos, vec3(width + 0.12, 0.12, 0.40), 0.024, Matte(0xa3a49e));
            for depth in [-0.09, 0.09] {
                let p = pos + vec3(0., 0.085, depth);
                self.rod_no_shadow(
                    p - Vec3::X * width * 0.5,
                    p + Vec3::X * width * 0.5,
                    0.092,
                    Glow(0xedfff3, 6),
                );
            }
            self.block_no_shadow(
                pos + vec3(0., -0.02, 0.204),
                vec3(width, 0.079, 0.05),
                0.02,
                Glow(0xe1fff3, 4),
            );
            self.colored_light(
                pos + vec3(0., -0.48, 0.38),
                2300.,
                if basement { 0xe4ffd9 } else { 0xe0faff },
            );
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
    fn porch_paths(&mut self) {
        // The porch door belongs to a short house facade, visible from the deck.
        let mark = self.mark();
        let trim = if self.aero { 0xadb4be } else { 0x9f583d };
        for side in [-1., 1.] {
            self.block(
                vec3(side * 1.79, 1.31, -3.38),
                vec3(1.56, 2.62, 0.29),
                0.055,
                IVORY,
            );
            self.block(
                vec3(side * 1.81, 1.53, -3.21),
                vec3(0.91, 1.14, 0.09),
                0.05,
                trim,
            );
            for dx in [-0.19, 0.19] {
                for dy in [-0.25, 0.25] {
                    self.block(
                        vec3(side * 1.81 + dx, 1.53 + dy, -3.15),
                        vec3(0.33, 0.44, 0.055),
                        0.02,
                        Glaze(0xb0e3e9),
                    );
                }
            }
            self.block(
                vec3(side * 1.81, 0.92, -3.13),
                vec3(1.1, 0.11, 0.3),
                0.025,
                Wood(0xf2c588),
            );
            self.block(
                vec3(side * 0.45, 1.15, -3.48),
                vec3(0.89, 2.3, 0.12),
                0.024,
                Wood(0x80452a),
            );
            for (y, h) in [(0.56, 0.76), (1.61, 1.09)] {
                self.block(
                    vec3(side * 0.45, y, -3.41),
                    vec3(0.73, h, 0.058),
                    0.03,
                    Wood(0xbd8352),
                );
            }
            self.orb(vec3(side * 0.12, 1.03, -3.31), Vec3::splat(0.077), 0xffd165);
        }
        self.block(vec3(0., 2.62, -3.34), vec3(5.26, 0.27, 0.59), 0.04, IVORY);
        self.block(vec3(0., 2.83, -3.31), vec3(5.56, 0.21, 1.03), 0.07, trim);
        self.wall_since(mark, WallMotion::Detail(WallSurface::Back));
        for i in 0..7 {
            let z = 1.36 + i as f32 * 0.46;
            self.block(
                vec3(-1.35, 0.022, z),
                vec3(1.14, 0.07, 0.415),
                0.045,
                Map(if i % 2 == 0 { 0xe2ece0 } else { 0xbfd8c9 }, Pattern::Stone),
            );
            self.block(
                vec3(1.35, 0.022, z),
                vec3(1.2, 0.07, 0.43),
                0.024,
                if i % 2 == 0 {
                    Wood(0xbd8352)
                } else {
                    Wood(0xf2c588)
                },
            );
        }
        if self.aero {
            // Inlays point to the two paths, with a return arrow at the house door.
            for (x, z, direction) in [(-1.35, 2.7, 1.), (1.35, 2.7, 1.), (0., -2.66, -1.)] {
                for side in [-1., 1.] {
                    self.rod_no_shadow(
                        vec3(x + side * 0.28, 0.09, z - direction * 0.14),
                        vec3(x, 0.09, z + direction * 0.14),
                        0.067,
                        Matte(0x43465c),
                    );
                }
            }
        }
        let post = vec3(0., 0., 2.72);
        self.block(
            post + Vec3::Y * 0.83,
            vec3(0.13, 1.66, 0.14),
            0.025,
            Wood(0x80452a),
        );
        self.sign_board(post + Vec3::Y * 1.52, "GARDEN", -1.);
        self.sign_board(post + Vec3::Y * 1.06, "RIVER", 1.);
    }

    fn return_signpost(&mut self, p: Vec3, point_right: bool) {
        self.block(
            p + Vec3::Y * 0.74,
            vec3(0.13, 1.48, 0.14),
            0.022,
            Wood(0x80452a),
        );
        self.sign_board(
            p + Vec3::Y * 1.31,
            "PORCH",
            if point_right { 1. } else { -1. },
        );
    }

    fn sign_board(&mut self, p: Vec3, word: &str, side: f32) {
        self.block(p, vec3(1.43, 0.406, 0.12), 0.025, Wood(0x80452a));
        self.block(
            p + vec3(side * 0.695, 0., 0.),
            vec3(0.29, 0.29, 0.115),
            0.013,
            Wood(0x80452a),
        )
        .rotate_z(std::f32::consts::FRAC_PI_4);
        for y in [-1., 1.] {
            self.block(
                p + vec3(side * 0.67, y * 0.051, 0.071),
                vec3(0.165, 0.046, 0.027),
                0.008,
                IVORY,
            )
            .rotate_z(-side * y * 0.7);
        }
        // Carved 3 x 5 letters on the front face, with the detailed Chinese
        // destination also available through the portal hover hint.
        let cell = 0.048;
        for (i, letter) in word.chars().enumerate() {
            let rows = match letter {
                'A' => [2, 5, 7, 5, 5],
                'C' => [3, 4, 4, 4, 3],
                'D' => [6, 5, 5, 5, 6],
                'E' => [7, 4, 6, 4, 7],
                'G' => [3, 4, 5, 5, 3],
                'H' => [5, 5, 7, 5, 5],
                'I' => [7, 2, 2, 2, 7],
                'N' => [5, 7, 7, 7, 5],
                'O' => [7, 5, 5, 5, 7],
                'P' => [6, 5, 6, 4, 4],
                'R' => [6, 5, 6, 5, 5],
                'V' => [5, 5, 5, 5, 2],
                _ => continue,
            };
            for (row, bits) in rows.into_iter().enumerate() {
                for col in 0..3 {
                    if bits & (4 >> col) != 0 {
                        let x = (4 * i + col + 1) as f32 - word.len() as f32 * 2.;
                        self.block(
                            p + vec3(x * cell, (2. - row as f32) * cell, 0.067),
                            vec3(cell * 0.89, cell * 0.89, 0.021),
                            0.003,
                            IVORY,
                        );
                    }
                }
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
        self.return_signpost(vec3(1.37, 0., 3.21), false);
        // A broad stepping-stone walk carries the garden entrance into the
        // existing path. Keep the entry centre and its approach lane open.
        for i in 0..7 {
            let z = 4.22 - i as f32 * 0.51;
            self.block(
                vec3(0., -0.015, z),
                vec3(1.13, 0.084, 0.46),
                0.045,
                Map(if i % 2 == 0 { 0xf8e2bd } else { 0xe7ceaa }, Pattern::Stone),
            );
        }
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
        self.return_signpost(vec3(1.58, 0., 2.84), false);
        // A lighter centreline makes the entrance read as a boardwalk into
        // the fishing deck while leaving the arrival point unobstructed.
        for i in 0..7 {
            let z = 4.18 - i as f32 * 0.62;
            let x = -0.12 + i as f32 * 0.045;
            self.block(
                vec3(x, 0.008, z),
                vec3(1.46, 0.035, 0.54),
                0.025,
                Wood(if i % 2 == 0 { 0xf3c786 } else { 0xe7ad6c }),
            );
        }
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
