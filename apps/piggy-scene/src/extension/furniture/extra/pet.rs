use super::*;

const PINK: u32 = 0xe98e9a;
const AQUA: u32 = 0x73c9c7;
const CREAM: u32 = 0xffe8c9;
const DARK: u32 = 0x354454;

pub(super) fn draw(m: &mut Model, k: Kind, state: PropState) {
    use Kind::*;
    let pale = if m.aero { 0xd9f5ee } else { CREAM };
    let accent = if m.aero { AQUA } else { PINK };
    match k {
        PigBed => {
            m.block(
                vec3(0., 0.12, 0.),
                vec3(1.8, 0.2, 1.55),
                0.28,
                Cloth(accent),
            );
            m.orb(vec3(0., 0.24, 0.), vec3(0.76, 0.18, 0.62), Cloth(pale));
            m.block(
                vec3(0., 0.38, 0.62),
                vec3(1.62, 0.38, 0.3),
                0.16,
                Cloth(accent),
            );
            m.block(
                vec3(-0.76, 0.36, 0.),
                vec3(0.28, 0.34, 1.12),
                0.14,
                Cloth(accent),
            );
            m.block(
                vec3(0.76, 0.36, 0.),
                vec3(0.28, 0.34, 1.12),
                0.14,
                Cloth(accent),
            );
            m.orb(vec3(0., 0.43, -0.53), vec3(0.95, 0.54, 0.44), Cloth(accent));
            for x in [-0.22, 0.22] {
                m.orb(vec3(x, 0.55, -0.3), Vec3::splat(0.055), Cloth(DARK));
            }
            m.orb(vec3(0., 0.43, -0.24), vec3(0.22, 0.15, 0.1), Cloth(PINK));
            for x in [-0.06, 0.06] {
                m.orb(vec3(x, 0.43, -0.19), Vec3::splat(0.027), Cloth(0x9e5960));
            }
            for x in [-0.4, 0.4] {
                m.orb(vec3(x, 0.64, -0.34), vec3(0.18, 0.26, 0.12), Cloth(PINK));
            }
        }
        AutoFeeder => {
            m.block(
                vec3(0., 0.62, 0.),
                vec3(0.85, 1.08, 0.78),
                0.16,
                if m.aero { Pearl(pale) } else { OAK },
            );
            m.block(vec3(0., 1.27, 0.), vec3(0.69, 0.28, 0.64), 0.1, Chrome);
            m.block(
                vec3(0., 0.78, 0.405),
                vec3(0.52, 0.39, 0.025),
                0.08,
                Glass(0xa7d8cf, 170),
            );
            m.drum(vec3(0., 0.13, 0.19), 0.8, 0.16, Chrome);
            m.block(vec3(0., 0.25, 0.19), vec3(0.58, 0.1, 0.45), 0.08, Brass);
            for x in [-0.22, 0., 0.22] {
                m.orb(vec3(x, 0.35, 0.2), Vec3::splat(0.045), Cloth(0xd7b679));
            }
            if state.triggered.is_some() {
                m.orb(vec3(0., 1.03, 0.43), Vec3::splat(0.06), Glow(0x57edc9, 2));
            }
        }
        WaterFountain => {
            m.drum(
                vec3(0., 0.09, 0.),
                1.12,
                0.18,
                if m.aero { Pearl(pale) } else { Chrome },
            );
            m.drum(Vec3::Y * 0.15, 0.75, 0.12, Chrome);
            m.taper(
                vec3(0., 0.45, 0.),
                0.15,
                0.25,
                0.47,
                if m.aero { Glass(0x74d8ec, 150) } else { Chrome },
            );
            m.rod(vec3(0., 0.66, 0.), vec3(0., 0.86, 0.), 0.13, Chrome);
            m.drum(vec3(0., 0.91, 0.), 0.62, 0.1, Brass);
            m.orb(vec3(0., 0.95, 0.), Vec3::splat(0.13), Glow(0x63dfff, 2));
            for i in 0..6 {
                let a = i as f32 * TAU / 6.;
                m.orb(
                    vec3(a.cos() * 0.4, 0.28, a.sin() * 0.4),
                    Vec3::splat(0.055),
                    Cloth(0x57cde0),
                );
            }
        }
        SnackTower => {
            m.drum(vec3(0., 0.12, 0.), 0.75, 0.24, OAK);
            m.rod(vec3(0., 0.23, 0.), vec3(0., 1.38, 0.), 0.045, Brass);
            for i in 0..3 {
                let y = 0.36 + i as f32 * 0.38;
                let radius = 0.58 - i as f32 * 0.09;
                m.drum(vec3(0., y, 0.), radius, 0.12, Brass);
                m.drum(
                    vec3(0., y + 0.08, 0.),
                    radius * 0.92,
                    0.28,
                    if m.aero {
                        Glass(0xbbe7de, 120)
                    } else {
                        Glass(0xf3cb86, 150)
                    },
                );
                m.drum(
                    vec3(0., y + 0.24, 0.),
                    radius * 0.95,
                    0.055,
                    if m.aero { Pearl(pale) } else { Wood(0xd4a56e) },
                );
                for j in 0..3 {
                    let a = j as f32 * TAU / 3. + i as f32 * 0.4;
                    m.orb(
                        vec3(a.cos() * radius * 0.3, y + 0.1, a.sin() * radius * 0.3),
                        Vec3::splat(0.09),
                        Cloth([0xd77b59, 0xe6bd67, 0x76a77c][(i + j) % 3]),
                    );
                }
            }
            m.taper(vec3(0., 1.32, 0.), 0.18, 0.32, 0.23, Brass);
        }
        MudSpa => {
            let tub = if m.aero { Pearl(AQUA) } else { OAK };
            m.drum(vec3(0., 0.42, 0.), 0.95, 0.78, tub);
            m.drum(
                vec3(0., 0.78, 0.),
                0.82,
                0.09,
                Cloth(if m.aero { 0x9bceb9 } else { 0x80614e }),
            );
            for i in 0..14 {
                let a = i as f32 * TAU / 14.;
                m.block(
                    vec3(a.cos() * 0.425, 0.43, a.sin() * 0.425),
                    vec3(0.1, 0.72, 0.09),
                    0.035,
                    if m.aero {
                        Pearl(0xa7d9d0)
                    } else {
                        Wood(0x9b6744)
                    },
                )
                .rotate_y(-a);
            }
            for y in [0.18, 0.65] {
                m.drum(vec3(0., y, 0.), 0.98, 0.055, Brass);
            }
            m.orb(
                vec3(0., 0.81, 0.),
                vec3(0.76, 0.045, 0.72),
                Cloth(if m.aero { 0x91dcd1 } else { 0x846451 }),
            );
            for (i, (x, z, size)) in [
                (-0.48, -0.25, 0.11),
                (-0.2, 0.1, 0.08),
                (0.12, -0.28, 0.12),
                (0.42, 0.1, 0.09),
                (0.03, 0.34, 0.07),
            ]
            .into_iter()
            .enumerate()
            {
                let mark = m.mark();
                m.orb(
                    vec3(x, 0.88 + (i % 2) as f32 * 0.06, z),
                    Vec3::splat(size),
                    Glow(0xd5f5d0, 1),
                );
                if state.triggered.is_some() {
                    m.animate_since(mark, Motion::ClickPulse);
                }
            }
            m.block(vec3(0., 0.3, 0.48), vec3(0.48, 0.16, 0.045), 0.04, Brass);
        }
        PigSlide => {
            let tower = if m.aero { Pearl(pale) } else { OAK };
            let ramp = if m.aero {
                Glass(0x72cddc, 185)
            } else {
                Cloth(0xe48276)
            };
            m.block(vec3(-0.82, 0.72, -0.2), vec3(0.46, 1.42, 0.52), 0.1, tower);
            m.block(vec3(-0.82, 1.44, -0.2), vec3(0.72, 0.14, 0.78), 0.07, Brass);
            let slide = m.mark();
            m.block(vec3(0.18, 0.9, 0.12), vec3(2.04, 0.15, 0.72), 0.09, ramp)
                .rotate_z(-0.66);
            for z in [-0.18, 0.42] {
                m.rod(vec3(-0.63, 1.52, z), vec3(0.99, 0.27, z), 0.06, Brass);
            }
            m.block(
                vec3(1.18, 0.18, 0.12),
                vec3(0.64, 0.16, 0.82),
                0.11,
                Cloth(accent),
            );
            for z in [0.24, 0.52] {
                m.rod(vec3(-0.82, 0.18, z), vec3(-0.82, 1.42, z), 0.04, Brass);
            }
            for y in [0.35, 0.62, 0.89, 1.16] {
                m.rod(vec3(-0.82, y, 0.24), vec3(-0.82, y, 0.52), 0.035, Brass);
            }
            if state.triggered.is_some() {
                m.animate_since(slide, Motion::ClickPulse);
            }
        }
        ScratchPost => {
            m.block(
                vec3(0., 0.12, 0.),
                vec3(1.2, 0.2, 0.7),
                0.09,
                if m.aero { Pearl(pale) } else { WALNUT },
            );
            // A single sisal-wrapped pillar is unmistakably a scratch post.
            for i in 0..9 {
                let y = 0.3 + i as f32 * 0.17;
                m.block(
                    vec3(0., y, 0.),
                    vec3(0.48, 0.18, 0.48),
                    0.08,
                    if i % 2 == 0 {
                        Cloth(0xc89b71)
                    } else {
                        Cloth(0xe0c39d)
                    },
                );
            }
            m.block(
                vec3(0., 1.72, 0.),
                vec3(0.88, 0.17, 0.68),
                0.12,
                Cloth(accent),
            );
            m.orb(vec3(0., 1.96, 0.), Vec3::splat(0.19), Cloth(PINK));
            for x in [-0.11, 0.11] {
                m.rod(
                    vec3(x, 2.05, 0.),
                    vec3(x * 1.2, 2.22, 0.),
                    0.045,
                    Cloth(PINK),
                );
            }
            m.orb(
                vec3(0., 1.95, 0.18),
                vec3(0.12, 0.08, 0.05),
                Cloth(0xf4c8a6),
            );
        }
        TrophyCase => {
            m.block(vec3(0., 0.12, 0.), vec3(1.7, 0.22, 0.68), 0.07, WALNUT);
            m.block(
                vec3(0., 0.91, 0.),
                vec3(1.55, 1.42, 0.11),
                0.04,
                Glass(0xa6d7e2, 110),
            );
            for x in [-0.72, 0.72] {
                m.rod(vec3(x, 0.2, 0.), vec3(x, 1.63, 0.), 0.055, Brass);
            }
            for y in [0.55, 1.0, 1.45] {
                m.block(vec3(0., y, 0.), vec3(1.45, 0.07, 0.5), 0.035, OAK);
            }
            for (i, x) in [-0.42, 0., 0.42].into_iter().enumerate() {
                let y = [0.79, 1.24, 1.69][i];
                m.taper(vec3(x, y, 0.), 0.12, 0.18, 0.12, Brass);
                m.rod(vec3(x, y + 0.07, 0.), vec3(x, y + 0.2, 0.), 0.04, Brass);
                m.taper(vec3(x, y + 0.25, 0.), 0.18, 0.12, 0.16, Brass);
                for side in [-1., 1.] {
                    m.rod(
                        vec3(x, y + 0.31, 0.),
                        vec3(x + side * 0.13, y + 0.43, 0.),
                        0.035,
                        Brass,
                    );
                }
                m.orb(
                    vec3(x, y + 0.47, 0.),
                    Vec3::splat(0.055),
                    Cloth([0xeac86e, 0x7cb8ad, 0xe38c83][i]),
                );
            }
        }
        _ => {}
    }
}
