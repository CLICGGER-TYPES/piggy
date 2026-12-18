use super::{
    Mood,
    effects::{GLOBE_COLORS, Motion, PropState, Source},
    layout::Kind,
    model::*,
    surface::Pattern,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

mod extra;
mod life;
mod models;

pub const OAK: Finish = Wood(0xe8a769);
pub const HONEY: Finish = Wood(0xffcd89);
pub const WALNUT: Finish = Wood(0x99543a);
pub const IVORY: u32 = 0xfff1d0;
const LEAF: [u32; 4] = [0x23795a, 0x66ab5c, 0x9bc65b, 0x368558];
const BOOKS: [u32; 7] = [
    0xe7674b, 0x4c9094, 0xf4c157, 0xffe8bd, 0x415473, 0x9eb955, 0xbe6371,
];

impl Model {
    pub fn furniture(&mut self, k: Kind, state: PropState, mood: Mood) {
        use Kind::*;
        let item_mark = self.mark();
        let on = !state.off;
        match k {
            Aquarium => self.aquarium(),
            AeroGlobe => self.globe(GLOBE_COLORS[state.color]),
            BubbleMachine => self.bubble_machine(),
            Rug if self.aero => {
                self.drum(Vec3::Y * 0.014, 3.41, 0.028, Glass(0x18c6fa, 170));
                self.mat(Vec3::Y * 0.031, 3.4, 3.4, Flat(Pattern::Surf));
            }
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
            Fountain => {
                self.fountain();
                self.jet(1.45);
            }
            Citrus => self.citrus(),
            Pier => self.pier(),
            Lights => self.string(on, mood),
            Armchair | Pouf | Cabinet | Easel | FloorMirror | Fridge | Range | Sink | Cupboard
            | CoffeeCart | Piano | Tv | RecordPlayer | Arcade | PlantStand | Cactus | Runner
            | CheckRug | CloudRug | MoonLamp => models::draw(self, k, state),
            Shower | Bathtub | Toilet | Vanity | TowelRail | Hamper | Painting | PigPortrait
            | WallClock | Curtains | HangingPlanter | WindChime | CeilingLamp | Chandelier
            | PendantLamp | CeilingFan | PaperLantern | StarProjector | Vase | PhotoFrame
            | Sculpture | BookStack | WallShelf | Terrarium | Guitar | DrumKit | Speaker
            | Radio | Projector | Microphone | TrainSet | BuildingBlocks | ToyBox | PlushPig
            | Kite | Pinwheel | Washer | AirConditioner | Heater | Humidifier | VacuumRobot
            | Toaster | Hammock | Telescope | ExerciseBike | PicnicBasket | Beanbag | Swing => {
                life::draw(self, k, state, mood)
            }
            PigBed | AutoFeeder | WaterFountain | SnackTower | MudSpa | PigSlide | ScratchPost
            | TrophyCase | CanopyBed | Nightstand | Wardrobe | Dresser | ChestDrawers
            | FoldingScreen | CoatRack | BedBench | DiningTable | BarCounter | BarStool
            | DessertCase | EspressoMachine | BakeryOven | TeaCart | MenuBoard => {
                extra::draw(self, k, state, mood)
            }
            _ => extra::draw(self, k, state, mood),
        }
        if matches!(k, BathCabinet | NeonSign | Tapestry | BulletinBoard) {
            self.wall_since(item_mark, WallMotion::Detail(WallSurface::Back));
        }
        if k.interaction() == super::play::Interaction::Water {
            let (w, d) = k.info_size();
            for i in 0..12 {
                let f = i as f32;
                let start = self.mark();
                self.orb(
                    vec3(
                        (f * 2.4).cos() * w * 0.39,
                        if k == Flowers { 1.37 } else { 1.8 },
                        if k == HangingPlanter {
                            (f * 2.4).sin().abs() * d * 0.42 + 0.1
                        } else {
                            (f * 2.4).sin() * d * 0.42
                        },
                    ),
                    vec3(0.052, 0.11, 0.052),
                    Glow(0x29cfff, 2),
                );
                self.animate_since(start, Motion::Droplet(i));
            }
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
        let upholstery = if self.aero {
            [0x625b57, 0x9a9287, 0x77716b, 0x81786f, 0x8e877d, 0x6e675f]
        } else if self.basement {
            [0x602d21, 0xe7b777, 0x90442a, 0xc27849, 0xb3673e, 0x743020]
        } else {
            [0x277267, 0x76bd95, 0x48a28a, 0x79c3a0, 0x58ae93, 0x347965]
        };
        self.legs(0.98, 0.3, 0.25, 0.11);
        self.block(
            vec3(0., 0.245, 0.),
            vec3(2.42, 0.31, 0.99),
            0.105,
            Cloth(upholstery[0]),
        );
        self.block(
            vec3(0., 0.282, 0.),
            vec3(2.44, 0.048, 1.),
            0.023,
            Cloth(upholstery[1]),
        );
        for x in [-1., 1.] {
            self.block(
                vec3(x * 1.074, 0.52, 0.),
                vec3(0.36, 0.6, 1.02),
                0.17,
                Cloth(upholstery[2]),
            );
            self.block(
                vec3(x * 0.46, 0.462, 0.1),
                vec3(0.925, 0.25, 0.815),
                0.118,
                Cloth(upholstery[3]),
            );
            self.block(
                vec3(x * 0.47, 0.76, -0.33),
                vec3(0.952, 0.86, 0.372),
                0.18,
                Cloth(upholstery[4]),
            )
            .rotate_x(-0.12);
            for y in [0.79, 0.995] {
                for dx in [-0.21, 0.21] {
                    self.orb(
                        vec3(x * 0.47 + dx, y, -0.145 - (y - 0.76) * 0.12),
                        Vec3::splat(0.053),
                        Cloth(upholstery[5]),
                    );
                }
            }
        }
        self.pillow(
            vec3(-0.64, 0.793, 0.09),
            0.485,
            if self.aero { 0xb5a8bb } else { 0xffbb54 },
            0.22,
        );
        self.pillow(
            vec3(0.6, 0.813, 0.045),
            0.515,
            if self.aero { 0x9eb4c7 } else { 0xffd9af },
            -0.26,
        );
        if !self.aero {
            self.pillow(vec3(0.28, 0.75, 0.215), 0.4, 0xee7763, 0.17);
        }
    }
    fn bed(&mut self) {
        self.legs(0.786, 0.99, 0.33, 0.138);
        self.block(vec3(0., 0.305, 0.), vec3(1.95, 0.28, 2.45), 0.084, OAK);
        self.block(vec3(0., 0.758, -1.132), vec3(1.93, 1.21, 0.165), 0.08, OAK);
        self.block(
            vec3(0., 0.97, -1.025),
            vec3(1.73, 0.61, 0.123),
            0.057,
            Cloth(if self.aero { 0xd6d1c2 } else { 0xe59960 }),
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
                Cloth(if self.aero { 0xb6b9d0 } else { 0xfff6e3 }),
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
        if self.aero {
            self.drum(p + Vec3::Y * 0.012, 0.29, 0.022, Pearl(0xfcffff));
            self.taper(
                p + Vec3::Y * 0.148,
                0.149,
                0.215,
                0.263,
                Glass(0x96f5ff, 124),
            );
            self.taper(p + Vec3::Y * 0.124, 0.139, 0.191, 0.191, Pearl(0x00baf6));
            self.rod(
                p + vec3(0.02, 0.16, 0.),
                p + vec3(0.109, 0.406, 0.),
                0.02,
                Pearl(0xff7272),
            );
            self.drum(p + vec3(-0.081, 0.263, 0.), 0.114, 0.031, Pearl(0xb7ed17))
                .rotate_x(FRAC_PI_2);
            return;
        }
        self.drum(p + Vec3::Y * 0.014, 0.292, 0.025, Glaze(IVORY));
        self.taper(p + Vec3::Y * 0.103, 0.135, 0.192, 0.155, Glaze(0xfff6df));
        self.drum(p + Vec3::Y * 0.182, 0.155, 0.005, Glaze(0x78381b));
        self.hoop(p + vec3(0.097, 0.103, 0.), 0.119, Glaze(IVORY))
            .rotate_x(FRAC_PI_2);
    }
    fn tea(&mut self) {
        self.legs(0.3, 0.515, 0.46, 0.077);
        if self.aero {
            self.block(
                vec3(0., 0.247, 0.),
                vec3(0.81, 0.051, 1.29),
                0.024,
                Glass(0x54caff, 135),
            );
            self.block(
                vec3(0., 0.495, 0.),
                vec3(0.97, 0.18, 1.47),
                0.087,
                Glass(0x44dcff, 198),
            );
            for side in [-1., 1.] {
                self.block(
                    vec3(side * 0.454, 0.512, 0.),
                    vec3(0.031, 0.079, 1.35),
                    0.012,
                    Pearl(0x62edff),
                );
                self.block(
                    vec3(0., 0.512, side * 0.691),
                    vec3(0.905, 0.079, 0.031),
                    0.012,
                    Pearl(0x62edff),
                );
            }
            for z in [-0.517, 0.517] {
                self.rod(vec3(-0.3, 0.41, z), vec3(0.3, 0.41, z), 0.047, Chrome);
            }
        } else {
            self.block(vec3(0., 0.412, 0.), vec3(0.77, 0.143, 1.26), 0.053, OAK);
            self.block(vec3(0., 0.516, 0.), vec3(0.958, 0.136, 1.46), 0.061, HONEY);
        }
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
        if self.aero {
            self.computer();
        } else {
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
            let screen = self.mark();
            self.block(
                vec3(-0.044, 1.099, -0.06),
                vec3(0.657, 0.399, 0.014),
                0.006,
                Display(Pattern::Aurora, 2),
            )
            .rotate_x(-0.19);
            self.animate_since(screen, Motion::Screen);
        }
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
        self.light(
            vec3(-0.528, 1.275, 0.038),
            if self.aero { 4100. } else { 13800. },
        );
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
            let start = self.mark();
            self.blossom(p, i);
            self.animate_since(start, Motion::Flower);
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
            self.drum(Vec3::Y * y, w, 0.018, Glaze(0x19cce9));
            if self.aero {
                self.drum(Vec3::Y * (y + 0.036), w, 0.062, Liquid(0x23eeff, 160));
                self.hoop(Vec3::Y * (y + 0.032), w * 1.14, Glass(0x30ceff, 180))
                    .scale
                    .y = 0.45;
            }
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

const WHITE: Finish = Pearl(0xf5fdff);
const ACRYLIC: Finish = Glass(0x3bdcff, 162);

impl Model {
    fn computer(&mut self) {
        self.drum(
            vec3(-0.018, 0.903, -0.197),
            0.561,
            0.119,
            if self.aero { Pearl(0xe4dfca) } else { Chrome },
        );
        self.orb(
            vec3(0., 1.316, -0.251),
            vec3(1.018, 0.875, if self.aero { 0.89 } else { 0.733 }),
            if self.aero { Pearl(0xe7e2ce) } else { ACRYLIC },
        );
        self.block(
            vec3(0., 1.325, -0.077),
            vec3(1.047, 0.853, 0.407),
            0.164,
            WHITE,
        )
        .rotate_x(-0.1);
        self.block(
            vec3(0., 1.379, 0.116),
            vec3(0.944, 0.623, 0.072),
            0.034,
            if self.aero {
                Pearl(0xddd8c5)
            } else {
                Pearl(0x064464)
            },
        )
        .rotate_x(-0.1);
        let screen = self.mark();
        self.block(
            vec3(0., 1.38, 0.154),
            vec3(0.892, 0.563, 0.029),
            0.014,
            Display(Pattern::Desktop, 2),
        )
        .rotate_x(-0.1);
        self.animate_since(screen, Motion::Screen);
        self.orb(
            vec3(0., 1.004, 0.155),
            Vec3::splat(0.058),
            Glow(0x70fcfc, 2),
        );
        for side in [-1., 1.] {
            for i in 0..6 {
                self.orb(
                    vec3(side * (0.205 + i as f32 * 0.029), 1.003, 0.146),
                    Vec3::splat(0.018),
                    Chrome,
                );
            }
        }
        self.block(
            vec3(-0.027, 0.861, 0.326),
            vec3(0.828, 0.044, 0.208),
            0.019,
            ACRYLIC,
        );
        for i in 0..11 {
            for j in 0..3 {
                self.block(
                    vec3(-0.38 + i as f32 * 0.071, 0.889, 0.268 + j as f32 * 0.061),
                    vec3(0.059, 0.018, 0.047),
                    0.008,
                    WHITE,
                );
            }
        }
        self.orb(
            vec3(0.519, 0.894, 0.301),
            vec3(0.128, 0.102, 0.17),
            Pearl(0x11ceee),
        );
        self.colored_light(
            vec3(0., 1.333, 0.3),
            if self.aero { 760. } else { 1950. },
            if self.aero { 0xffd29a } else { 0x41faff },
        );
    }

    fn aquarium(&mut self) {
        for (y, w, h, d, c) in [
            (0.08, 2.32, 0.154, 0.91, Chrome),
            (
                0.419,
                2.22,
                0.668,
                0.816,
                if self.aero { Matte(0xd5c9c2) } else { WHITE },
            ),
            (0.708, 2.381, 0.108, 0.962, Chrome),
            (
                0.769,
                2.348,
                0.049,
                0.95,
                Glow(if self.aero { 0x80c6cf } else { 0x52faff }, 1),
            ),
            (
                0.828,
                2.32,
                0.092,
                0.91,
                Matte(if self.aero { 0xd8d2c0 } else { 0xffd795 }),
            ),
            (
                1.396,
                2.38,
                1.233,
                0.95,
                Glass(if self.aero { 0x9bc3c8 } else { 0xa3f6ff }, 68),
            ),
            (
                1.379,
                2.307,
                1.054,
                0.9,
                Liquid(if self.aero { 0x75bfc5 } else { 0x1ce4f4 }, 88),
            ),
            (2.018, 2.386, 0.05, 0.95, Glass(0x99faff, 92)),
        ] {
            self.block(vec3(0., y, 0.), vec3(w, h, d), 0.072, c);
        }
        for z in [-0.453, 0.453] {
            self.block(vec3(0., 2.013, z), vec3(2.409, 0.062, 0.053), 0.023, WHITE);
            self.block(
                vec3(0., 1.979, z),
                vec3(2.393, 0.032, 0.048),
                0.013,
                Glow(0x64ffff, 2),
            );
        }
        for x in [-1.173, 1.173] {
            self.block(vec3(x, 2.01, 0.), vec3(0.06, 0.067, 0.94), 0.024, WHITE);
        }
        self.block(
            vec3(0., 1.379, -0.441),
            vec3(2.283, 1.141, 0.034),
            0.015,
            Display(Pattern::Reef, 1),
        );
        for x in [-0.56, 0.56] {
            self.block(
                vec3(x, 0.403, 0.409),
                vec3(1.069, 0.501, 0.051),
                0.023,
                WHITE,
            );
            self.block(
                vec3(x, 0.552, 0.446),
                vec3(0.283, 0.029, 0.035),
                0.012,
                Chrome,
            );
        }
        for i in 0..23 {
            let f = i as f32;
            let x = (f * 7.31).cos();
            self.orb(
                vec3(x, 0.888, 0.328 * (f * 2.38).sin()),
                vec3(0.192, 0.105, 0.127),
                [0xfeb96e, 0xfff1cd, 0x84b7bd][i % 3],
            );
            if x.abs() > 0.65 || i % 4 == 0 {
                let mark = self.mark();
                let h = 0.264 + f * 0.133 % 0.413;
                self.orb(
                    vec3(x * 0.984, 0.876 + h * 0.46, -0.305 + (f * 7.).sin() * 0.09),
                    vec3(0.115, h, 0.055),
                    Pearl([0x29b339, 0xb0e723, 0x01bb73][i % 3]),
                )
                .rotate_z((f * 2.4).sin() * 0.32);
                self.animate_since(mark, Motion::Plant);
            }
        }
        for i in 0..3 {
            self.fish(i);
        }
        for i in 0..9 {
            let mark = self.mark();
            self.orb(
                vec3((i as f32 * 3.5).sin() * 0.382, 2.204, 0.),
                Vec3::splat(0.048),
                Pearl(0xff9232),
            );
            self.animate_since(mark, Motion::Food(i));
        }
        self.bubbles(Source::Air, vec3(0.792, 0.903, 0.24), 9);
        self.bubbles(Source::Burst, vec3(-0.236, 1.83, 0.083), 16);
        self.colored_light(vec3(0., 1.841, 0.255), 5460., 0x12e9ff);
    }

    fn fish(&mut self, id: usize) {
        let mark = self.mark();
        let body = [0xff5b00, 0x164bff, 0xffcb03][id];
        let fin = [0xff5500, 0xffd008, 0xff9b00][id];
        self.orb(Vec3::ZERO, vec3(0.433, 0.227, 0.144), Glow(body, 1));
        for sign in [-1., 1.] {
            self.orb(
                vec3(-0.239, sign * 0.037, 0.),
                vec3(0.145, 0.081, 0.041),
                Pearl(fin),
            )
            .rotate_z(-sign * 0.61);
            self.orb(vec3(0.124, 0.029, 0.061 * sign), Vec3::splat(0.054), WHITE);
            self.orb(
                vec3(0.135, 0.033, 0.077 * sign),
                Vec3::splat(0.035),
                0x14243e,
            );
            self.orb(
                vec3(-0.04, -0.027, sign * 0.073),
                vec3(0.117, 0.062, 0.029),
                Pearl(fin),
            )
            .rotate_z(0.44);
        }
        self.orb(
            vec3(-0.027, 0.097, 0.),
            vec3(0.209, 0.083, 0.039),
            Pearl(fin),
        )
        .rotate_z(-0.21);
        if id == 0 {
            for x in [-0.12, 0.048] {
                let h = if x < 0. { 0.203 } else { 0.24 };
                self.orb(vec3(x, 0., 0.), vec3(0.069, h, h * 0.66), WHITE);
            }
        } else if id == 1 {
            self.orb(
                vec3(-0.048, 0.045, 0.),
                vec3(0.281, 0.078, 0.139),
                Pearl(0x092553),
            );
        }
        self.animate_since(mark, Motion::Fish(id));
    }

    fn globe(&mut self, color: u32) {
        if self.aero {
            let base = vec3(0., 1.52, 0.);
            for (dx, dy, w) in [(-0.37, 0., 0.54), (0., 0.14, 0.79), (0.38, 0., 0.55)] {
                self.orb(
                    base + vec3(dx, dy, 0.),
                    vec3(w, w * 0.85, w * 0.87),
                    Glow(0xeaf2f8, 1),
                );
            }
            // One glass iris sits on the side facing the player.
            let iris = base + vec3(0.045, 0.14, 0.34);
            self.orb(iris, vec3(0.33, 0.33, 0.10), Matte(0x293448));
            self.orb(
                iris + Vec3::Z * 0.036,
                vec3(0.26, 0.26, 0.07),
                Glow(color, 1),
            );
            self.orb(
                iris + Vec3::Z * 0.068,
                vec3(0.15, 0.18, 0.05),
                Matte(0x151828),
            );
            self.orb(
                iris + vec3(0.04, 0.061, 0.095),
                Vec3::splat(0.055),
                Glow(0xffffff, 2),
            );
            self.drum(Vec3::Y * 0.12, 0.81, 0.20, Matte(0xd4d2cd));
            self.drum(Vec3::Y * 0.23, 0.6, 0.032, Glow(color, 1));
            self.colored_light(vec3(0., 1.25, 0.2), 850., color);
            return;
        }
        self.drum(Vec3::Y * 0.086, 1.013, 0.157, Chrome);
        self.taper(Vec3::Y * 0.217, 0.922, 0.415, 0.188, WHITE);
        self.drum(Vec3::Y * 0.319, 0.465, 0.062, Glow(color, 3));
        let center = Vec3::Y * 1.132;
        let arc = |i: i32| {
            let a = i as f32 * 0.139 - 1.568;
            center + vec3(-a.cos(), a.sin(), -0.216) * 0.793
        };
        for i in 0..21 {
            self.rod(arc(i), arc(i + 1), 0.068, Chrome);
        }
        self.orb(arc(21), Vec3::splat(0.113), Glow(color, 2));
        let mark = self.mark();
        self.orb(center, Vec3::splat(1.145), Planet).rotate_z(-0.31);
        self.animate_since(mark, Motion::Globe);
        let mark = self.mark();
        self.orb(center, Vec3::splat(1.198), Glass(color, 55));
        let orbit = self.hoop(center, 1.528, Glow(color, 4));
        orbit.scale.y = 0.108;
        orbit.rotate_z(0.34);
        self.animate_since(mark, Motion::Orbit);
        self.colored_light(center + vec3(0., -0.23, 0.498), 9100., color);
    }
    fn bubble_machine(&mut self) {
        self.drum(Vec3::Y * 0.071, 0.902, 0.131, Chrome);
        self.orb(Vec3::Y * 0.307, vec3(0.989, 0.575, 0.989), WHITE);
        self.drum(Vec3::Y * 0.469, 0.832, 0.076, Chrome);
        self.orb(Vec3::Y * 0.506, Vec3::splat(0.772), ACRYLIC);
        self.hoop(Vec3::Y * 0.525, 0.821, Glow(0x04daef, 2)).scale.y = 0.231;
        self.hoop(Vec3::Y * 0.866, 0.329, Chrome);
        for i in 0..3 {
            self.orb(
                vec3(-0.11 + 0.11 * i as f32, 0.283, 0.484),
                Vec3::splat(0.063),
                Glow([0x65e517, 0x13d0ff, 0xff9e4b][i], 2),
            );
        }
        self.jet(0.867);
    }
    fn jet(&mut self, y: f32) {
        self.bubbles(Source::Jet, Vec3::Y * y, 12);
        self.bubbles(Source::Burst, Vec3::Y * y, 13);
    }
}
