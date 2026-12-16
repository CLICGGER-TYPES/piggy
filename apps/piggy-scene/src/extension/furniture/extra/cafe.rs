use super::*;

pub(super) fn draw(m: &mut Model, k: Kind, state: PropState, mood: Mood) {
    use Kind::*;
    let wood = if m.aero { Wood(0xc4e0d9) } else { OAK };
    let accent = if m.aero { 0x6abdb5 } else { 0xc9785d };
    match k {
        DiningTable => {
            m.block(vec3(0., 0.83, 0.), vec3(2.65, 0.18, 2.05), 0.11, wood);
            m.block(
                vec3(0., 0.94, 0.),
                vec3(2.45, 0.055, 1.85),
                0.06,
                if m.aero { Pearl(0xe8f6ee) } else { WALNUT },
            );
            for x in [-1.08, 1.08] {
                for z in [-0.76, 0.76] {
                    m.rod(
                        vec3(x, 0.77, z),
                        vec3(x * 1.1, 0.04, z * 1.08),
                        0.075,
                        WALNUT,
                    );
                }
            }
            for x in [-0.72, 0., 0.72] {
                m.block(vec3(x, 0.99, 0.), vec3(0.34, 0.025, 1.2), 0.022, Brass);
            }
            m.orb(vec3(0., 1.15, 0.), vec3(0.18, 0.2, 0.18), Cloth(0xedcf83));
        }
        BarCounter => {
            m.block(vec3(0., 0.62, 0.), vec3(2.55, 1.12, 0.85), 0.09, wood);
            m.block(vec3(0., 1.24, 0.), vec3(2.8, 0.16, 1.02), 0.09, WALNUT);
            m.block(
                vec3(0., 0.75, 0.44),
                vec3(2.05, 0.4, 0.035),
                0.05,
                if m.aero {
                    Pearl(0xe0f4ec)
                } else {
                    Cloth(0xdbc49b)
                },
            );
            for x in [-0.72, -0.24, 0.24, 0.72] {
                m.block(
                    vec3(x, 0.75, 0.47),
                    vec3(0.2, 0.13, 0.025),
                    0.035,
                    Cloth(accent),
                );
            }
            for x in [-1.04, 1.04] {
                m.block(vec3(x, 0.64, -0.44), vec3(0.06, 0.92, 0.08), 0.035, Brass);
            }
        }
        BarStool => {
            m.drum(Vec3::ZERO, 0.62, 0.12, Brass);
            m.rod(
                Vec3::new(0., 0.12, 0.),
                Vec3::new(0., 0.72, 0.),
                0.055,
                Brass,
            );
            m.drum(vec3(0., 0.74, 0.), 0.55, 0.15, Cloth(accent));
            m.rod(vec3(0., 0.42, 0.), vec3(0.31, 0.42, 0.), 0.035, Brass);
            for i in 0..4 {
                let a = i as f32 * TAU / 4.;
                m.rod(
                    vec3(0., 0.69, 0.),
                    vec3(a.cos() * 0.25, 1.3, a.sin() * 0.25),
                    0.04,
                    wood,
                );
            }
            m.block(vec3(0., 1.28, 0.), vec3(0.58, 0.13, 0.58), 0.1, wood);
        }
        DessertCase => {
            m.block(vec3(0., 0.14, 0.), vec3(1.75, 0.22, 0.92), 0.08, wood);
            m.block(
                vec3(0., 0.98, 0.),
                vec3(1.6, 1.48, 0.75),
                0.07,
                Glass(0xaddde2, 120),
            );
            for y in [0.55, 1.12] {
                m.block(vec3(0., y, -0.08), vec3(1.52, 0.055, 0.48), 0.025, Chrome);
            }
            for (i, x) in [-0.5, 0., 0.5].into_iter().enumerate() {
                for y in [0.77, 1.36] {
                    let c = [0xe7847c, 0xf2ce81, 0x9fbd9b][i];
                    m.block(
                        vec3(x, y, 0.28),
                        vec3(0.28, 0.12, 0.2),
                        0.035,
                        Cloth(0xfff0d4),
                    );
                    m.orb(vec3(x, y + 0.19, 0.28), vec3(0.19, 0.13, 0.17), Cloth(c));
                    m.orb(vec3(x, y + 0.29, 0.28), Vec3::splat(0.045), Cloth(0xfff0d4));
                    m.block(
                        vec3(x, y + 0.12, 0.28),
                        vec3(0.29, 0.055, 0.205),
                        0.02,
                        Cloth([0x8b544f, 0xb07b47, 0x926f54][i]),
                    );
                }
            }
            m.block(vec3(0., 1.8, 0.), vec3(1.72, 0.12, 0.86), 0.06, wood);
        }
        EspressoMachine => {
            m.block(
                vec3(0., 0.62, 0.),
                vec3(1.22, 1.1, 0.8),
                0.12,
                if m.aero { Pearl(0xd8f0e9) } else { Chrome },
            );
            m.block(vec3(0., 1.19, 0.42), vec3(0.82, 0.18, 0.04), 0.06, Brass);
            // Twin brew groups, pressure gauges and a front-mounted steam wand
            // distinguish the espresso machine from a generic white cabinet.
            for x in [-0.32, 0.32] {
                m.orb(vec3(x, 1.36, 0.36), vec3(0.13, 0.13, 0.035), Brass);
                m.orb(
                    vec3(x, 1.36, 0.405),
                    vec3(0.095, 0.095, 0.022),
                    Glass(0xf4ead3, 130),
                );
                m.rod(vec3(x, 0.85, 0.42), vec3(x, 0.55, 0.42), 0.035, Brass);
                m.rod(
                    vec3(x - 0.12, 0.55, 0.42),
                    vec3(x + 0.12, 0.55, 0.42),
                    0.025,
                    Chrome,
                );
                m.drum(vec3(x, 0.52, 0.42), 0.12, 0.035, Chrome);
            }
            m.orb(vec3(-0.43, 1.08, 0.43), vec3(0.15, 0.15, 0.035), Brass);
            m.orb(
                vec3(-0.43, 1.08, 0.47),
                vec3(0.11, 0.11, 0.018),
                Glass(0xf4ead3, 130),
            );
            m.rod(vec3(0.48, 0.92, 0.4), vec3(0.59, 0.55, 0.4), 0.025, Chrome);
            m.orb(vec3(0.6, 0.48, 0.4), vec3(0.06, 0.16, 0.06), Chrome);
            m.orb(
                vec3(0., 1.35, -0.08),
                vec3(0.23, 0.13, 0.21),
                Wood(0xd7d4c9),
            );
            m.orb(
                vec3(0., 1.44, -0.08),
                vec3(0.12, 0.035, 0.12),
                Cloth(0x654836),
            );
            for x in [-0.28, 0.28] {
                m.orb(
                    vec3(x, 1.36, 0.34),
                    Vec3::splat(0.035),
                    Glow(
                        if mood == Mood::Night {
                            0x77d9f3
                        } else {
                            0xe8bc70
                        },
                        1,
                    ),
                );
            }
            m.block(vec3(0., 0.45, 0.43), vec3(0.9, 0.06, 0.42), 0.035, Chrome);
            m.block(vec3(-0.4, 1.6, 0.), vec3(0.12, 0.65, 0.12), 0.055, Chrome);
            m.rod(vec3(-0.4, 1.9, 0.), vec3(-0.23, 1.9, 0.), 0.025, Chrome);
            if state.triggered.is_some() {
                m.orb(vec3(0., 0.54, 0.38), Vec3::splat(0.045), Glow(0xffe7a0, 2));
            }
        }
        BakeryOven => {
            m.block(
                vec3(0., 0.82, 0.),
                vec3(1.48, 1.55, 0.94),
                0.12,
                if m.aero { Pearl(0xdcefe8) } else { Chrome },
            );
            m.block(
                vec3(0., 0.72, 0.49),
                vec3(1.12, 0.78, 0.04),
                0.08,
                Glass(0x495a61, 190),
            );
            m.block(
                vec3(0., 1.37, 0.49),
                vec3(1.12, 0.28, 0.04),
                0.06,
                Glass(0xffbc6b, 150),
            );
            m.block(
                vec3(0., 1.03, 0.54),
                vec3(0.78, 0.055, 0.035),
                0.025,
                Chrome,
            );
            for x in [-0.52, -0.25, 0., 0.25, 0.52] {
                m.orb(vec3(x, 1.62, 0.49), Vec3::splat(0.05), Brass);
            }
            m.block(vec3(0., 0.04, 0.), vec3(1.2, 0.1, 0.82), 0.04, WALNUT);
            m.orb(vec3(0., 0.51, 0.56), Vec3::splat(0.07), Glow(0xffa54b, 2));
        }
        TeaCart => {
            for x in [-0.62, 0.62] {
                m.rod(vec3(x, 0.12, -0.35), vec3(x, 1.12, -0.35), 0.05, wood);
                m.rod(vec3(x, 0.12, 0.35), vec3(x, 1.12, 0.35), 0.05, wood);
            }
            m.block(vec3(0., 0.42, 0.), vec3(1.42, 0.11, 0.88), 0.08, wood);
            m.block(
                vec3(0., 1.08, 0.),
                vec3(1.55, 0.14, 0.98),
                0.07,
                if m.aero { Pearl(0xe5f4ed) } else { WALNUT },
            );
            for x in [-0.48, 0.48] {
                m.drum(vec3(x, 0.1, 0.), 0.21, 0.16, Chrome);
            }
            m.block(vec3(0., 0.64, 0.), vec3(0.85, 0.08, 0.56), 0.04, Brass);
            m.taper(vec3(-0.28, 1.34, 0.), 0.22, 0.12, 0.28, Cloth(accent));
            m.orb(vec3(-0.28, 1.52, 0.), Vec3::splat(0.08), Brass);
            for x in [0.12, 0.42] {
                m.drum(vec3(x, 1.25, 0.08), 0.18, 0.1, Cloth(0xf2dfbd));
                m.orb(vec3(x, 1.32, 0.08), Vec3::splat(0.04), Cloth(0x9b6e51));
            }
        }
        MenuBoard => {
            m.block(vec3(0., 1.12, 0.), vec3(1.35, 1.35, 0.13), 0.11, WALNUT);
            m.block(
                vec3(0., 1.14, 0.08),
                vec3(1.12, 1.08, 0.035),
                0.07,
                Cloth(if m.aero { 0x425c66 } else { 0x34454a }),
            );
            for y in [0.82, 1.08, 1.34, 1.58] {
                m.block(
                    vec3(0., y, 0.11),
                    vec3(0.7, 0.035, 0.018),
                    0.014,
                    Cloth([0xf2d982, 0xd9eee0, 0xe9a58d, 0xf2d982][((y * 10.) as usize) % 4]),
                );
            }
            m.rod(vec3(-0.38, 0.52, 0.), vec3(-0.38, 0.12, 0.), 0.045, wood);
            m.rod(vec3(0.38, 0.52, 0.), vec3(0.38, 0.12, 0.), 0.045, wood);
            m.block(vec3(0., 0.06, 0.), vec3(1.05, 0.12, 0.38), 0.06, wood);
            m.orb(vec3(0.48, 1.67, 0.12), Vec3::splat(0.08), Cloth(0xe58575));
        }
        _ => {}
    }
}
