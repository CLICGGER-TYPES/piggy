use super::*;
const ROSE: u32 = 0xd9828b;
const MINT: u32 = 0x80c9bd;

pub(super) fn draw(m: &mut Model, k: Kind, state: PropState) {
    use Kind::*;
    let wood = if m.aero { Wood(0xc9e3da) } else { OAK };
    let fabric = if m.aero { MINT } else { ROSE };
    match k {
        CanopyBed => {
            m.block(vec3(0., 0.3, 0.), vec3(2.65, 0.42, 2.15), 0.13, wood);
            m.block(
                vec3(0., 0.55, 0.),
                vec3(2.35, 0.22, 1.92),
                0.13,
                Cloth(fabric),
            );
            m.block(
                vec3(0., 0.77, -0.67),
                vec3(2.25, 0.5, 0.5),
                0.18,
                Cloth(if m.aero { 0xe5f5ec } else { 0xf2d7b5 }),
            );
            for x in [-1.1, 1.1] {
                for z in [-0.82, 0.82] {
                    m.rod(vec3(x, 0.62, z), vec3(x, 2.65, z), 0.045, Brass);
                }
            }
            // Four connected rails make a rigid canopy frame rather than two
            // disconnected crossbars.
            for z in [-0.82, 0.82] {
                m.rod(vec3(-1.1, 2.65, z), vec3(1.1, 2.65, z), 0.055, Brass);
            }
            for x in [-1.1, 1.1] {
                m.rod(vec3(x, 2.65, -0.82), vec3(x, 2.65, 0.82), 0.055, Brass);
            }
            // Soft side curtains are made of pleated narrow cloth panels with
            // visible tie-backs, leaving the front and back open.
            for side in [-1., 1.] {
                let color = if m.aero { 0xc9e9e5 } else { 0xf4d6cc };
                for i in 0..7 {
                    let z = -0.7 + i as f32 * 0.22;
                    m.block(
                        vec3(side * 1.02, 1.72, z),
                        vec3(0.055, 1.55, 0.2),
                        0.045,
                        Cloth(color),
                    );
                }
                m.rod(
                    vec3(side * 1.08, 1.25, -0.72),
                    vec3(side * 1.08, 1.25, 0.72),
                    0.024,
                    Brass,
                );
                for z in [-0.54, 0.54] {
                    m.orb(
                        vec3(side * 1.08, 1.25, z),
                        Vec3::splat(0.065),
                        Cloth(0xf1cf7d),
                    );
                }
            }
            m.block(
                vec3(0., 2.58, 0.),
                vec3(2.28, 0.18, 0.12),
                0.11,
                Cloth(fabric),
            );
            for x in [-0.62, 0.62] {
                m.orb(vec3(x, 0.75, -0.38), vec3(0.5, 0.18, 0.34), Cloth(0xf4cf78));
                m.orb(vec3(x, 2.7, -0.85), Vec3::splat(0.14), Cloth(0xf4cf78));
            }
        }
        Nightstand => {
            m.block(vec3(0., 0.5, 0.), vec3(1.05, 0.92, 0.82), 0.09, wood);
            for y in [0.27, 0.55, 0.83] {
                m.block(
                    vec3(0., y, 0.425),
                    vec3(0.82, 0.22, 0.03),
                    0.045,
                    if m.aero { Pearl(0xe4f3e9) } else { WALNUT },
                );
                m.orb(vec3(0., y, 0.46), Vec3::splat(0.055), Brass);
            }
            m.block(vec3(0., 1.02, 0.), vec3(1.16, 0.12, 0.9), 0.06, WALNUT);
            m.drum(vec3(0., 1.14, 0.), 0.36, 0.06, Brass);
            m.rod(vec3(0., 1.17, 0.), vec3(0., 1.31, 0.), 0.055, Brass);
            m.orb(
                vec3(0., 1.43, 0.),
                vec3(0.28, 0.31, 0.28),
                Cloth(if m.aero { 0xc4ede4 } else { 0xffe6aa }),
            );
            m.orb(vec3(0., 1.43, 0.14), Vec3::splat(0.035), Glow(0xffd27a, 2));
        }
        Wardrobe => {
            m.block(vec3(0., 1.1, 0.), vec3(1.8, 2.18, 0.82), 0.13, wood);
            for x in [-0.44, 0.44] {
                m.block(
                    vec3(x, 1.13, 0.43),
                    vec3(0.84, 1.92, 0.035),
                    0.075,
                    if m.aero { Pearl(0xdcefe7) } else { OAK },
                );
                m.block(vec3(x, 1.14, 0.47), vec3(0.05, 0.25, 0.04), 0.02, Brass);
            }
            m.block(vec3(0., 2.28, 0.), vec3(1.94, 0.14, 0.96), 0.07, WALNUT);
            for x in [-0.67, 0.67] {
                m.block(vec3(x, 0.07, 0.), vec3(0.28, 0.14, 0.72), 0.08, WALNUT);
            }
            m.block(vec3(0., 0.38, 0.43), vec3(1.5, 0.04, 0.025), 0.02, Brass);
            // Framed raised panels, crown molding and a small crest give the
            // otherwise boxy double doors a deliberate furniture silhouette.
            for x in [-0.44, 0.44] {
                m.block(vec3(x, 1.13, 0.47), vec3(0.68, 1.48, 0.025), 0.055, wood);
                m.block(
                    vec3(x, 1.18, 0.50),
                    vec3(0.52, 1.27, 0.025),
                    0.07,
                    if m.aero {
                        Pearl(0xdcefe7)
                    } else {
                        Wood(0xd8aa73)
                    },
                );
                m.block(
                    vec3(x, 1.18, 0.52),
                    vec3(0.38, 1.11, 0.018),
                    0.055,
                    if m.aero {
                        Wood(0xb8d9ce)
                    } else {
                        Wood(0xc38d5a)
                    },
                );
            }
            m.block(
                vec3(0., 2.43, 0.),
                vec3(2.02, 0.12, 1.02),
                0.06,
                if m.aero {
                    Pearl(0xe4f3eb)
                } else {
                    Wood(0xd1a16e)
                },
            );
            m.taper(vec3(0., 2.57, 0.), 0.18, 0.1, 0.18, Brass);
        }
        Dresser | ChestDrawers => {
            let width = if k == Dresser { 1.65 } else { 1.32 };
            let height = if k == Dresser { 1.48 } else { 1.0 };
            m.block(
                vec3(0., height * 0.5, 0.),
                vec3(width, height, 0.82),
                0.11,
                wood,
            );
            let rows = if k == Dresser { 3 } else { 5 };
            for i in 0..rows {
                let y = 0.18 + i as f32 * (height - 0.23) / rows as f32;
                m.block(
                    vec3(0., y, 0.425),
                    vec3(width - 0.18, (height - 0.22) / rows as f32 - 0.035, 0.04),
                    0.06,
                    if m.aero { Pearl(0xe0f1e8) } else { OAK },
                );
                for x in [-0.3, 0.3] {
                    m.orb(vec3(x, y, 0.47), Vec3::splat(0.047), Brass);
                }
            }
            m.block(
                vec3(0., height + 0.08, 0.),
                vec3(width + 0.15, 0.14, 0.95),
                0.08,
                WALNUT,
            );
            if k == Dresser {
                let mirror_y = height + 0.73;
                m.rod(
                    vec3(0., height + 0.14, 0.),
                    vec3(0., mirror_y - 0.3, 0.),
                    0.04,
                    Brass,
                );
                m.orb(vec3(0., mirror_y, 0.08), vec3(0.48, 0.66, 0.08), Brass);
                m.orb(
                    vec3(0., mirror_y, 0.15),
                    vec3(0.39, 0.56, 0.045),
                    Glass(0xa9d8df, 115),
                );
                m.orb(
                    vec3(0., height + 0.29, 0.28),
                    vec3(0.3, 0.1, 0.16),
                    Cloth(0xf5d58b),
                );
                for x in [-0.74, 0.74] {
                    m.drum(vec3(x, height + 0.16, 0.05), 0.15, 0.05, Brass);
                    m.rod(
                        vec3(x, height + 0.18, 0.05),
                        vec3(x, height + 0.36, 0.05),
                        0.022,
                        Cloth(0x719e76),
                    );
                    m.orb(
                        vec3(x, height + 0.39, 0.05),
                        Vec3::splat(0.09),
                        Cloth(0xe78a78),
                    );
                }
            }
        }
        FoldingScreen => {
            for i in 0..4 {
                let x = -0.87 + i as f32 * 0.58;
                let angle = if i % 2 == 0 { -0.13 } else { 0.13 };
                m.block(vec3(x, 1.0, 0.), vec3(0.62, 1.95, 0.1), 0.07, wood)
                    .rotate_y(angle);
                m.block(
                    vec3(x, 1.04, 0.07),
                    vec3(0.47, 1.57, 0.035),
                    0.04,
                    Cloth(if i % 2 == 0 {
                        fabric
                    } else if m.aero {
                        0xdff2e8
                    } else {
                        0xf4d9b9
                    }),
                )
                .rotate_y(angle);
                m.block(vec3(x, 0.16, 0.), vec3(0.65, 0.12, 0.16), 0.05, Brass)
                    .rotate_y(angle);
            }
            m.orb(vec3(-0.88, 1.76, 0.1), Vec3::splat(0.12), Cloth(0xf4d17b));
        }
        CoatRack => {
            m.drum(vec3(0., 0.06, 0.), 0.5, 0.12, Brass);
            m.rod(Vec3::new(0., 0.1, 0.), Vec3::new(0., 1.92, 0.), 0.055, wood);
            for i in 0..6 {
                let a = i as f32 * TAU / 6.;
                let p = vec3(a.cos() * 0.5, 1.6, a.sin() * 0.5);
                m.rod(vec3(0., 1.72, 0.), p, 0.035, Brass);
                m.orb(p, Vec3::splat(0.07), Brass);
            }
            for (i, a) in [-2.2_f32, -0.2, 1.6].into_iter().enumerate() {
                let x = a.cos() * 0.33;
                let z = a.sin() * 0.33;
                let hook = vec3(x * 1.65, 1.3, z * 1.65);
                m.rod(vec3(x, 1.25, z), hook, 0.035, wood);
                let shoulder = vec3(hook.x, 1.18, hook.z);
                m.rod(hook, shoulder, 0.022, Brass);
                let hanger_color = [0xd97877, 0x76b7ae, 0xe6c477][i];
                // Visible hanger shoulders support a draped coat body.
                m.rod(shoulder, vec3(hook.x - 0.22, 0.94, hook.z), 0.025, Brass);
                m.rod(shoulder, vec3(hook.x + 0.22, 0.94, hook.z), 0.025, Brass);
                m.block(
                    vec3(hook.x, 0.68, hook.z),
                    vec3(0.47, 0.62, 0.12),
                    0.06,
                    Cloth(hanger_color),
                );
                m.block(
                    vec3(hook.x, 0.32, hook.z),
                    vec3(0.16, 0.13, 0.13),
                    0.035,
                    Cloth(hanger_color),
                );
            }
        }
        BedBench => {
            m.block(
                vec3(0., 0.39, 0.),
                vec3(1.95, 0.48, 0.72),
                0.16,
                Cloth(fabric),
            );
            m.block(vec3(0., 0.69, -0.24), vec3(2.05, 0.14, 0.77), 0.08, wood);
            for x in [-0.76, 0.76] {
                m.rod(vec3(x, 0.28, 0.), vec3(x, 0.04, 0.), 0.065, WALNUT);
            }
            for x in [-0.67, 0.67] {
                m.orb(
                    vec3(x, 0.4, 0.18),
                    Vec3::splat(0.09),
                    Cloth(if m.aero { 0xe4f5ed } else { 0xf4d8b9 }),
                );
            }
        }
        _ => {}
    }
    if state.triggered.is_some() { /* bedroom props remain physically stable */ }
}
