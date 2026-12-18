//! Extra catalog pieces, kept separate so the original room models stay stable.
use super::*;

const BLUE: u32 = 0x4aa9c5;
const CREAM: u32 = 0xffe9c5;
const DARK: u32 = 0x354454;

pub(super) fn draw(model: &mut Model, kind: Kind, state: PropState) {
    use Kind::*;
    let on = !state.off;
    match kind {
        Armchair => armchair(model),
        Pouf => pouf(model),
        Cabinet => cabinet(model, state),
        Easel => easel(model),
        FloorMirror => mirror(model),
        Fridge => fridge(model, state),
        Range => range(model, state),
        Sink => sink(model),
        Cupboard => cupboard(model),
        CoffeeCart => coffee_cart(model, state),
        Piano => piano(model, state),
        Tv => tv(model, state),
        RecordPlayer => record_player(model, state),
        Arcade => arcade(model, state),
        PlantStand => plant_stand(model),
        Cactus => cactus(model),
        Runner => runner(model),
        CheckRug => check_rug(model),
        CloudRug => cloud_rug(model),
        MoonLamp => moon_lamp(model, on),
        _ => {}
    }
}

fn armchair(m: &mut Model) {
    let fabric = if m.aero {
        Cloth(0xb98e98)
    } else {
        Cloth(0xc87558)
    };
    for x in [-0.48, 0.48] {
        for z in [-0.36, 0.36] {
            m.rod(
                vec3(x, 0.49, z),
                vec3(x * 1.12, 0.03, z * 1.08),
                0.105,
                WALNUT,
            );
        }
    }
    m.block(vec3(0., 0.49, 0.), vec3(1.2, 0.27, 1.02), 0.13, fabric);
    m.block(
        vec3(0., 0.68, 0.22),
        vec3(1.16, 0.18, 0.62),
        0.11,
        Cloth(if m.aero { 0xdfb8bb } else { 0xe79b77 }),
    );
    m.block(vec3(0., 0.94, -0.35), vec3(1.24, 0.91, 0.23), 0.09, fabric)
        .rotate_x(-0.1);
    for x in [-0.62, 0.62] {
        m.block(vec3(x, 0.69, 0.04), vec3(0.22, 0.25, 0.83), 0.105, fabric);
        m.block(vec3(x, 0.84, -0.02), vec3(0.24, 0.12, 0.78), 0.055, WALNUT);
    }
    m.pillow(
        vec3(0., 0.86, -0.02),
        0.4,
        if m.aero { 0xf5fbef } else { 0xffd282 },
        -0.15,
    );
}

fn pouf(m: &mut Model) {
    let color = if m.aero { 0x928baa } else { 0xdd9368 };
    m.drum(Vec3::Y * 0.28, 0.78, 0.52, Cloth(color));
    m.drum(
        Vec3::Y * 0.535,
        0.79,
        0.055,
        Cloth(if m.aero { 0xb7b6d5 } else { 0xf2bf88 }),
    );
    m.drum(Vec3::Y * 0.576, 0.59, 0.016, Cloth(CREAM));
    for a in 0..8 {
        let angle = a as f32 * TAU / 8.;
        let p = vec3(angle.cos() * 0.38, 0.28, angle.sin() * 0.38);
        m.orb(p, vec3(0.055, 0.07, 0.055), Brass);
    }
}

fn cabinet(m: &mut Model, state: PropState) {
    let wood = if m.aero { Pearl(0xe0dcd1) } else { OAK };
    m.block(vec3(0., 0.72, 0.), vec3(1.36, 1.32, 0.85), 0.07, wood);
    m.block(
        vec3(0., 1.4, 0.),
        vec3(1.48, 0.13, 0.96),
        0.055,
        if m.aero { Chrome } else { WALNUT },
    );
    let drawer_z = if state.off { 0.62 } else { 0.439 };
    for x in [-0.48, 0.48] {
        m.block(
            vec3(x, 0.7, drawer_z),
            vec3(0.57, 1.06, 0.035),
            0.025,
            if m.aero { Pearl(0xf7ffff) } else { HONEY },
        );
        for y in [0.37, 0.73, 1.09] {
            m.block(
                vec3(x, y, drawer_z + 0.029),
                vec3(0.35, 0.018, 0.014),
                0.006,
                Brass,
            );
            m.orb(
                vec3(x, y + 0.09, drawer_z + 0.051),
                Vec3::splat(0.045),
                Brass,
            );
        }
    }
    for x in [-0.52, 0.52] {
        m.block(vec3(x, 0.09, 0.), vec3(0.11, 0.18, 0.76), 0.025, WALNUT);
    }
}

fn easel(m: &mut Model) {
    let wood = if m.aero { Pearl(0xe6e2d6) } else { OAK };
    m.rod(
        vec3(-0.48, 1.38, -0.25),
        vec3(-0.61, 0.04, -0.04),
        0.075,
        wood,
    );
    m.rod(
        vec3(0.48, 1.38, -0.25),
        vec3(0.61, 0.04, -0.04),
        0.075,
        wood,
    );
    m.rod(vec3(0., 1.43, 0.34), vec3(0., 0.05, 0.62), 0.07, wood);
    m.block(vec3(0., 0.67, -0.02), vec3(0.94, 0.09, 0.62), 0.035, WALNUT);
    m.block(
        vec3(0., 1.0, 0.13),
        vec3(0.86, 0.9, 0.07),
        0.035,
        if m.aero {
            Pearl(0xfafff3)
        } else {
            Cloth(0xfff2d4)
        },
    )
    .rotate_x(-0.12);
    // A tiny sunset landscape makes the easel readable even at desktop scale.
    m.block(
        vec3(0., 1.02, 0.177),
        vec3(0.66, 0.29, 0.012),
        0.005,
        if m.aero { BLUE } else { 0x93c9d0 },
    )
    .rotate_x(-0.12);
    m.drum(
        vec3(0.13, 1.12, 0.195),
        0.19,
        0.014,
        if m.aero { 0xf9d565 } else { 0xffab65 },
    )
    .rotate_x(FRAC_PI_2);
    m.block(
        vec3(0., 0.88, 0.184),
        vec3(0.68, 0.16, 0.014),
        0.003,
        if m.aero { 0x78b67b } else { 0x70926d },
    )
    .rotate_x(-0.12);
    m.block(
        vec3(-0.22, 1.29, 0.19),
        vec3(0.17, 0.18, 0.015),
        0.003,
        if m.aero { 0x6ca28e } else { 0x659b80 },
    )
    .rotate_z(0.22);
}

fn mirror(m: &mut Model) {
    let frame = if m.aero { Chrome } else { WALNUT };
    m.block(vec3(0., 1.02, -0.04), vec3(0.88, 1.91, 0.13), 0.34, frame);
    m.block(
        vec3(0., 1.05, 0.035),
        vec3(0.69, 1.63, 0.035),
        0.27,
        Glass(
            if m.aero { 0xa9f1ed } else { 0xd9ebdc },
            if m.aero { 80 } else { 135 },
        ),
    );
    m.block(vec3(0., 0.09, -0.04), vec3(1.12, 0.11, 0.42), 0.05, OAK);
    m.block(vec3(-0.23, 0.3, 0.13), vec3(0.08, 0.29, 0.08), 0.03, Brass);
    m.block(
        vec3(-0.23, 0.51, 0.13),
        vec3(0.08, 0.18, 0.08),
        0.03,
        Cloth(0xe18e83),
    );
}

fn fridge(m: &mut Model, state: PropState) {
    let body = if m.aero {
        Pearl(0xe8e3c8)
    } else {
        Pearl(0xfff3dc)
    };
    m.block(vec3(0., 0.92, 0.), vec3(0.93, 1.78, 0.89), 0.105, body);
    m.block(vec3(0., 1.39, 0.46), vec3(0.87, 0.025, 0.035), 0.01, Chrome);
    m.block(
        vec3(0., 0.98, 0.469),
        vec3(0.87, 0.78, 0.025),
        0.025,
        if m.aero {
            Pearl(0xe1d9b9)
        } else {
            Pearl(0xfbe5c7)
        },
    );
    for y in [1.58, 0.93] {
        m.block(
            vec3(0.3, y, 0.498),
            vec3(0.05, 0.39, 0.045),
            0.022,
            if m.aero { Chrome } else { Brass },
        );
    }
    m.orb(
        vec3(-0.3, 1.58, 0.49),
        Vec3::splat(0.035),
        if state.off {
            Pearl(0x8d9588)
        } else {
            Glow(0x63c888, 1)
        },
    );
}

fn range(m: &mut Model, state: PropState) {
    let enamel = if m.aero {
        Pearl(0xe9e5d1)
    } else {
        Pearl(0xfff4df)
    };
    m.block(vec3(0., 0.48, 0.), vec3(1.4, 0.88, 0.96), 0.075, enamel);
    m.block(vec3(0., 0.98, 0.), vec3(1.5, 0.09, 1.02), 0.035, Chrome);
    m.block(vec3(0., 0.48, 0.492), vec3(1.28, 0.46, 0.035), 0.025, DARK);
    for x in [-0.4, -0.13, 0.13, 0.4] {
        let color = if state.off { Brass } else { Glow(0xffa95d, 1) };
        m.drum(vec3(x, 1.039, -0.27), 0.32, 0.025, color);
        m.orb(vec3(x, 0.66, 0.526), Vec3::splat(0.065), Brass);
    }
    m.block(
        vec3(0., 0.43, 0.516),
        vec3(0.84, 0.48, 0.025),
        0.025,
        Glass(0x54717c, 45),
    );
    m.block(vec3(0., 0.18, 0.534), vec3(0.5, 0.025, 0.02), 0.008, Brass);
}

fn sink(m: &mut Model) {
    let cabinet = if m.aero { Pearl(0xded8bd) } else { OAK };
    m.block(vec3(0., 0.42, 0.), vec3(1.38, 0.77, 0.91), 0.06, cabinet);
    m.block(
        vec3(0., 0.84, 0.),
        vec3(1.5, 0.13, 1.03),
        0.045,
        if m.aero { Chrome } else { Pearl(0xfff8ea) },
    );
    m.block(vec3(0., 0.92, 0.06), vec3(0.89, 0.055, 0.61), 0.16, DARK);
    m.block(
        vec3(0., 0.96, 0.06),
        vec3(0.77, 0.03, 0.49),
        0.15,
        if m.aero {
            Pearl(0xc8f0ec)
        } else {
            Glaze(0xc5dce0)
        },
    );
    m.rod(vec3(0., 1.03, -0.35), vec3(0., 1.37, -0.35), 0.055, Chrome);
    m.rod(vec3(0., 1.37, -0.35), vec3(0., 1.37, -0.02), 0.055, Chrome);
    m.rod(
        vec3(-0.13, 1.17, -0.35),
        vec3(0.13, 1.17, -0.35),
        0.038,
        Brass,
    );
    for x in [-0.5, 0.5] {
        m.block(
            vec3(x, 0.45, 0.47),
            vec3(0.34, 0.58, 0.025),
            0.018,
            if m.aero { Pearl(0xf7ffff) } else { HONEY },
        );
    }
}

fn cupboard(m: &mut Model) {
    let body = if m.aero { Pearl(0xe6e1c8) } else { OAK };
    m.block(vec3(0., 0.66, 0.), vec3(1.45, 1.22, 0.91), 0.065, body);
    m.block(
        vec3(0., 1.31, 0.),
        vec3(1.50, 0.13, 1.02),
        0.05,
        if m.aero { Chrome } else { HONEY },
    );
    for x in [-0.48, 0., 0.48] {
        m.block(
            vec3(x, 0.65, 0.475),
            vec3(0.43, 0.91, 0.035),
            0.025,
            if m.aero {
                Pearl(0xd9d4b9)
            } else {
                Pearl(0xf3d2a2)
            },
        );
        m.orb(vec3(x + 0.15, 0.7, 0.506), Vec3::splat(0.038), Brass);
    }
    for x in [-0.55, 0.55] {
        m.block(vec3(x, 0.08, 0.), vec3(0.11, 0.16, 0.75), 0.03, WALNUT);
    }
    // Tea canister and a small potted herb decorate the counter.
    m.taper(vec3(-0.38, 1.47, -0.1), 0.17, 0.19, 0.29, Glaze(0xe48c6d));
    m.drum(vec3(-0.38, 1.625, -0.1), 0.2, 0.025, Brass);
    m.plant(vec3(0.38, 1.38, -0.09), 0.34, true);
}

fn coffee_cart(m: &mut Model, state: PropState) {
    let wood = if m.aero { Pearl(0xe7e3d4) } else { OAK };
    for x in [-0.56, 0.56] {
        for z in [-0.32, 0.32] {
            m.rod(vec3(x, 0.78, z), vec3(x, 0.1, z), 0.07, wood);
            m.drum(vec3(x, 0.095, z), 0.17, 0.09, DARK)
                .rotate_x(FRAC_PI_2);
        }
    }
    m.block(
        vec3(0., 0.78, 0.),
        vec3(1.42, 0.12, 0.89),
        0.05,
        if m.aero { Chrome } else { HONEY },
    );
    m.block(vec3(0., 0.47, 0.), vec3(1.3, 0.42, 0.76), 0.035, wood);
    m.block(
        vec3(0., 0.52, 0.4),
        vec3(1.13, 0.25, 0.025),
        0.025,
        if m.aero {
            Pearl(0xefffff)
        } else {
            Cloth(0xe88971)
        },
    );
    for x in [-0.32, 0., 0.32] {
        m.block(vec3(x, 0.52, 0.42), vec3(0.035, 0.25, 0.018), 0.01, CREAM);
    }
    // Espresso machine, cup stack, and grinder.
    m.block(
        vec3(-0.24, 1.0, -0.12),
        vec3(0.52, 0.36, 0.42),
        0.065,
        if m.aero { Chrome } else { Glaze(0x658c91) },
    );
    m.block(vec3(-0.24, 1.04, 0.1), vec3(0.32, 0.12, 0.035), 0.015, DARK);
    m.orb(
        vec3(-0.24, 1.12, 0.126),
        Vec3::splat(0.04),
        if state.off {
            Pearl(0xa09a8a)
        } else {
            Glow(0xf5c75b, 1)
        },
    );
    m.rod(vec3(-0.12, 0.94, 0.12), vec3(0.02, 0.85, 0.3), 0.025, Brass);
    m.cup(vec3(0.25, 0.86, 0.06));
    m.drum(vec3(0.48, 0.94, -0.18), 0.23, 0.31, Glaze(0x659c8b));
    m.block(
        vec3(0.48, 1.13, -0.18),
        vec3(0.24, 0.08, 0.24),
        0.04,
        WALNUT,
    );
}

fn piano(m: &mut Model, state: PropState) {
    let shell = if m.aero {
        Pearl(0x324f5a)
    } else {
        Lacquer(0x633927)
    };
    for x in [-0.83, 0.83] {
        m.rod(vec3(x, 0.77, -0.15), vec3(x, 0.05, 0.12), 0.1, WALNUT);
    }
    m.block(vec3(0., 0.74, 0.), vec3(1.95, 0.6, 0.93), 0.09, shell);
    m.block(
        vec3(0., 0.87, 0.49),
        vec3(1.76, 0.2, 0.08),
        0.025,
        if m.aero { Pearl(0xc6c1b9) } else { HONEY },
    );
    m.block(vec3(0., 0.94, 0.21), vec3(1.6, 0.23, 0.54), 0.06, shell)
        .rotate_x(-0.12);
    m.block(
        vec3(0., 0.98, 0.51),
        vec3(1.76, 0.14, 0.22),
        0.025,
        Cloth(0xfff8e9),
    );
    for i in 0..14 {
        let x = -0.81 + i as f32 * 0.124;
        m.block(
            vec3(x, 1.06, 0.53),
            vec3(0.114, 0.035, 0.22),
            0.005,
            Pearl(0xfffdf1),
        );
        if i % 7 != 2 && i % 7 != 6 {
            m.block(
                vec3(x + 0.055, 1.083, 0.425),
                vec3(0.062, 0.04, 0.12),
                0.004,
                DARK,
            );
        }
    }
    m.rod(vec3(0., 1.1, 0.33), vec3(0., 1.68, 0.15), 0.045, Brass);
    m.block(
        vec3(0., 1.45, 0.16),
        vec3(0.68, 0.52, 0.045),
        0.025,
        Cloth(if m.aero { 0xb3afc0 } else { 0xe8c6a2 }),
    )
    .rotate_x(-0.12);
    if state.triggered.is_some() {
        let mark = m.mark();
        m.orb(vec3(0., 1.23, 0.5), Vec3::splat(0.045), Glow(0xffdc8c, 1));
        m.animate_since(mark, Motion::ClickPulse);
    }
}

fn tv(m: &mut Model, state: PropState) {
    let wood = if m.aero { Pearl(0xd5d0b8) } else { OAK };
    m.block(vec3(0., 0.45, 0.), vec3(1.82, 0.73, 0.84), 0.055, wood);
    for x in [-0.68, 0.68] {
        m.block(vec3(x, 0.08, 0.), vec3(0.12, 0.16, 0.66), 0.025, WALNUT);
    }
    for x in [-0.48, 0., 0.48] {
        m.block(
            vec3(x, 0.46, 0.43),
            vec3(0.38, 0.46, 0.03),
            0.02,
            if m.aero { Pearl(0xeaf5ec) } else { HONEY },
        );
    }
    m.block(
        vec3(0., 1.26, -0.12),
        vec3(1.64, 0.99, 0.12),
        0.09,
        if m.aero { Pearl(0xe7e1cb) } else { Matte(DARK) },
    );
    let screen = m.mark();
    m.block(
        vec3(0., 1.28, -0.049),
        vec3(1.48, 0.81, 0.025),
        0.055,
        if state.off {
            Matte(DARK)
        } else {
            Display(
                if m.aero {
                    Pattern::Phosphor
                } else if m.basement {
                    Pattern::Dusk
                } else {
                    Pattern::Aurora
                },
                2,
            )
        },
    );
    if !state.off {
        m.animate_since(screen, Motion::Screen);
    }
    m.rod(vec3(0., 0.82, -0.08), vec3(0., 0.75, 0.08), 0.075, Chrome);
    m.block(vec3(0., 0.7, 0.08), vec3(0.42, 0.06, 0.3), 0.025, DARK);
    m.orb(
        vec3(0.78, 0.51, 0.451),
        Vec3::splat(0.045),
        Glow(0x67decb, 1),
    );
}

fn record_player(m: &mut Model, state: PropState) {
    let base = if m.aero { Pearl(0x5c8c98) } else { OAK };
    m.block(vec3(0., 0.52, 0.), vec3(0.95, 0.35, 0.91), 0.075, base);
    m.block(
        vec3(0., 0.71, 0.),
        vec3(0.91, 0.06, 0.87),
        0.035,
        if m.aero { Pearl(0xdff9f3) } else { HONEY },
    );
    let record = m.mark();
    m.drum(vec3(-0.03, 0.755, -0.04), 0.64, 0.035, DARK);
    m.drum(
        vec3(-0.03, 0.779, -0.04),
        0.23,
        0.018,
        if m.aero { 0x45bac5 } else { 0xb54649 },
    );
    m.drum(vec3(-0.03, 0.792, -0.04), 0.075, 0.018, Brass);
    if !state.off {
        m.animate_since(record, Motion::Vinyl);
    }
    m.rod(
        vec3(0.31, 0.75, -0.33),
        vec3(0.2, 0.88, -0.17),
        0.035,
        Chrome,
    );
    m.rod(vec3(0.2, 0.88, -0.17), vec3(-0.02, 0.8, 0.06), 0.024, Brass);
    m.block(
        vec3(0.28, 0.76, 0.3),
        vec3(0.2, 0.025, 0.12),
        0.015,
        Cloth(0xee8d6c),
    );
}

fn arcade(m: &mut Model, state: PropState) {
    let cabinet = if m.aero {
        Pearl(0xd8d1b5)
    } else {
        Lacquer(0xb74e56)
    };
    m.block(vec3(0., 0.89, 0.), vec3(0.88, 1.68, 0.79), 0.07, cabinet);
    m.block(vec3(0., 1.27, 0.42), vec3(0.68, 0.75, 0.035), 0.035, DARK)
        .rotate_x(-0.18);
    let screen = m.mark();
    m.block(
        vec3(0., 1.28, 0.446),
        vec3(0.54, 0.58, 0.018),
        0.02,
        if state.off {
            Matte(DARK)
        } else {
            Display(
                if m.aero {
                    Pattern::Phosphor
                } else if m.basement {
                    Pattern::Dusk
                } else {
                    Pattern::Aurora
                },
                5,
            )
        },
    )
    .rotate_x(-0.18);
    if !state.off {
        m.animate_since(screen, Motion::Screen);
    }
    m.block(
        vec3(0., 1.79, 0.42),
        vec3(0.73, 0.2, 0.06),
        0.025,
        if state.off {
            Pearl(0x8b8377)
        } else if m.aero {
            Glow(0x75efff, 2)
        } else {
            Pearl(0xffd071)
        },
    );
    m.block(vec3(0., 0.81, 0.43), vec3(0.7, 0.2, 0.23), 0.04, DARK);
    m.orb(
        vec3(-0.2, 0.94, 0.56),
        Vec3::splat(0.085),
        Glow(if m.aero { 0x56dcf2 } else { 0xee6757 }, 2),
    );
    for x in [0.05, 0.23] {
        m.orb(
            vec3(x, 0.94, 0.56),
            Vec3::splat(0.052),
            Pearl(if x < 0.1 { 0xffdc59 } else { 0xf3f4e8 }),
        );
    }
    for x in [-0.3, 0.3] {
        m.block(vec3(x, 0.08, 0.), vec3(0.09, 0.15, 0.65), 0.025, Brass);
    }
    if state.triggered.is_some() {
        let mark = m.mark();
        m.orb(vec3(0.28, 0.88, 0.58), Vec3::splat(0.06), Glow(0xffd85b, 2));
        m.animate_since(mark, Motion::ClickPulse);
    }
}

fn plant_stand(m: &mut Model) {
    let metal = if m.aero { Chrome } else { Brass };
    for x in [-0.54, 0.54] {
        for z in [-0.31, 0.31] {
            m.rod(
                vec3(x * 0.72, 0.07, z * 0.72),
                vec3(x, 0.88, z),
                0.045,
                metal,
            );
        }
    }
    for y in [0.35, 0.86] {
        m.block(
            vec3(0., y, 0.),
            vec3(1.33, 0.09, 0.8),
            0.04,
            if m.aero { Pearl(0xbadfda) } else { OAK },
        );
    }
    for x in [-0.42, 0.42] {
        let y = if x < 0. { 0.42 } else { 0.92 };
        m.taper(
            vec3(x, y + 0.19, 0.),
            0.24,
            0.31,
            0.37,
            Glaze(if m.aero { 0x6ab9b4 } else { 0xdf8a66 }),
        );
        m.plant(
            vec3(x, y + 0.38, 0.),
            if x < 0. { 0.35 } else { 0.43 },
            x < 0.,
        );
    }
}

fn cactus(m: &mut Model) {
    let pot = if m.aero { 0x75bec6 } else { 0xe78b70 };
    m.drum(Vec3::Y * 0.19, 0.62, 0.36, Glaze(pot));
    m.taper(
        vec3(0., 0.43, 0.),
        0.57,
        0.44,
        0.22,
        Glaze(if m.aero { 0x9ddbd1 } else { 0xf6c28f }),
    );
    m.drum(
        vec3(0., 0.99, 0.),
        0.32,
        0.94,
        Cloth(if m.aero { 0x3b927d } else { 0x518b62 }),
    );
    m.orb(vec3(0., 1.46, 0.), vec3(0.32, 0.13, 0.32), Cloth(0x67ad70));
    m.rod(
        vec3(-0.12, 0.86, 0.),
        vec3(-0.39, 0.86, 0.),
        0.115,
        Cloth(0x568f65),
    );
    m.rod(
        vec3(-0.39, 0.86, 0.),
        vec3(-0.39, 1.15, 0.),
        0.115,
        Cloth(0x568f65),
    );
    m.rod(
        vec3(0.13, 1.06, 0.),
        vec3(0.38, 1.06, 0.),
        0.1,
        Cloth(0x568f65),
    );
    m.rod(
        vec3(0.38, 1.06, 0.),
        vec3(0.38, 1.3, 0.),
        0.1,
        Cloth(0x568f65),
    );
    for i in -2..=2 {
        m.rod(
            vec3(i as f32 * 0.045, 0.69, 0.17),
            vec3(i as f32 * 0.045, 0.82, 0.17),
            0.012,
            Pearl(0xd6df9a),
        );
    }
}

fn runner(m: &mut Model) {
    let base = if m.aero { 0x1689a9 } else { 0x9e4f43 };
    m.block(
        vec3(0., 0.025, 0.),
        vec3(1.43, 0.035, 2.86),
        0.23,
        Cloth(base),
    );
    m.block(
        vec3(0., 0.047, 0.),
        vec3(1.28, 0.012, 2.66),
        0.19,
        Map(0xffffff, Pattern::Runner),
    );
    for z in [-1.42, 1.42] {
        for x in [-0.54, -0.36, -0.18, 0., 0.18, 0.36, 0.54] {
            m.rod(
                vec3(x, 0.026, z),
                vec3(
                    x + if z < 0. { -0.05 } else { 0.05 },
                    0.026,
                    z + if z < 0. { -0.22 } else { 0.22 },
                ),
                0.025,
                Cloth(CREAM),
            );
        }
    }
}

fn check_rug(m: &mut Model) {
    let base = if m.aero { 0x2a96b0 } else { 0x9a554b };
    m.block(
        vec3(0., 0.025, 0.),
        vec3(2.32, 0.035, 1.82),
        0.22,
        Cloth(base),
    );
    m.block(
        vec3(0., 0.047, 0.),
        vec3(2.16, 0.012, 1.66),
        0.18,
        Map(
            0xffffff,
            if m.basement {
                Pattern::Tartan
            } else {
                Pattern::Checks
            },
        ),
    );
    for x in [-0.91, 0.91] {
        m.block(
            vec3(x, 0.055, 0.),
            vec3(0.025, 0.012, 1.43),
            0.01,
            Cloth(if m.aero { 0xbaf4e8 } else { 0xf3d6ae }),
        );
    }
}

fn cloud_rug(m: &mut Model) {
    let color = if m.aero { 0xb6edf1 } else { 0xd9cbe0 };
    // Overlapping shallow cushions create a soft scalloped cloud silhouette.
    m.orb(vec3(0., 0.027, 0.), vec3(1.1, 0.045, 1.17), Cloth(color));
    for (x, z, sx, sz) in [
        (-0.63, 0.02, 0.63, 0.62),
        (0.63, 0.02, 0.63, 0.62),
        (-0.31, -0.38, 0.7, 0.65),
        (0.31, -0.38, 0.7, 0.65),
        (0., 0.39, 0.63, 0.55),
    ] {
        m.orb(vec3(x, 0.03, z), vec3(sx, 0.05, sz), Cloth(color));
    }
    m.orb(
        vec3(0., 0.06, 0.),
        vec3(0.29, 0.018, 0.22),
        Cloth(if m.aero { 0xefffff } else { 0xfff4dd }),
    );
    for x in [-0.76, 0.76] {
        m.glimmer(vec3(x, 0.09, -0.32));
    }
}

fn moon_lamp(m: &mut Model, on: bool) {
    let metal = if m.aero { Chrome } else { Brass };
    m.drum(Vec3::Y * 0.11, 0.75, 0.18, metal);
    m.rod(
        vec3(0., 0.18, 0.),
        vec3(0., 1.25, 0.),
        0.09,
        if m.aero { Pearl(0xd7f5f1) } else { OAK },
    );
    m.block(
        vec3(0., 0.08, 0.),
        vec3(0.91, 0.13, 0.76),
        0.08,
        if m.aero { Chrome } else { WALNUT },
    );
    let moon = if on {
        Glow(0xffd982, 2)
    } else {
        Pearl(0xa79370)
    };
    m.drum(vec3(0., 1.49, 0.), 0.62, 0.13, moon)
        .rotate_x(FRAC_PI_2);
    // A light ivory inset leaves the warm crescent visible without the old dark badge.
    m.drum(vec3(0.13, 1.53, 0.09), 0.52, 0.132, Pearl(0xffefca))
        .rotate_x(FRAC_PI_2);
    m.orb(
        vec3(0.42, 1.75, 0.12),
        Vec3::splat(0.07),
        if on { Glow(0xfff0b3, 2) } else { Brass },
    );
    m.orb(
        vec3(-0.42, 1.61, 0.12),
        Vec3::splat(0.045),
        if on { Glow(0xffefc2, 2) } else { Brass },
    );
    if on {
        m.light(vec3(-0.15, 1.45, 0.12), 280.);
    }
}
