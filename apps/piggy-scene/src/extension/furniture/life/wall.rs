// Furniture models in the wall group.
use super::*;

pub(super) fn painting(m: &mut Model) {
    if m.aero {
        m.block(
            vec3(0., 1.82, 0.04),
            vec3(1.6, 1.16, 0.09),
            0.045,
            Matte(0xece9e2),
        );
        m.block(
            vec3(0., 1.82, 0.10),
            vec3(1.45, 1., 0.02),
            0.01,
            Matte(0x899ebe),
        );
        for (x, y, w) in [(-0.3, 1.81, 0.47), (0., 1.94, 0.58), (0.32, 1.81, 0.42)] {
            m.orb_no_shadow(vec3(x, y, 0.14), vec3(w, w * 0.8, 0.15), Matte(0xf6f4f1));
        }
        return;
    }
    let frame = WALNUT;
    m.block(vec3(0., 1.82, 0.04), vec3(1.6, 1.16, 0.09), 0.08, frame);
    m.block(
        vec3(0., 1.82, 0.10),
        vec3(1.42, 0.98, 0.018),
        0.025,
        Cloth(0xeacfa7),
    );
    m.block(
        vec3(0., 2.02, 0.115),
        vec3(1.39, 0.51, 0.012),
        0.01,
        0x9ac9d0,
    );
    m.orb(vec3(0.38, 2.1, 0.13), Vec3::splat(0.15), Glaze(0xf6d478));
    m.block(
        vec3(-0.35, 1.79, 0.13),
        vec3(0.74, 0.25, 0.012),
        0.02,
        Cloth(0x739c73),
    );
    m.block(
        vec3(0.31, 1.73, 0.13),
        vec3(0.66, 0.3, 0.012),
        0.02,
        Cloth(0x526e68),
    );
    m.rod_no_shadow(vec3(-0.5, 2.35, 0.13), vec3(0.5, 2.35, 0.13), 0.025, Brass);
}

pub(super) fn pig_portrait(m: &mut Model) {
    m.block(
        vec3(0., 1.8, 0.),
        vec3(1.12, 1.31, 0.11),
        0.29,
        if m.aero { Chrome } else { Brass },
    );
    m.block(
        vec3(0., 1.8, 0.07),
        vec3(0.91, 1.1, 0.02),
        0.23,
        Cloth(if m.aero { 0x9cd8d1 } else { 0xf0d6b0 }),
    );
    m.orb(
        vec3(0., 1.76, 0.105),
        vec3(0.49, 0.56, 0.09),
        Cloth(if m.aero { 0xf1ce9b } else { 0xd79571 }),
    );
    for x in [-0.29, 0.29] {
        m.orb(vec3(x, 2.12, 0.105), vec3(0.2, 0.27, 0.08), Cloth(0xe7a180));
    }
    for x in [-0.16, 0.16] {
        m.orb(vec3(x, 1.87, 0.18), Vec3::splat(0.035), DARK);
    }
    m.orb(
        vec3(0., 1.69, 0.19),
        vec3(0.2, 0.13, 0.055),
        Glaze(0xf09a92),
    );
    m.orb(vec3(-0.07, 1.69, 0.225), Vec3::splat(0.022), DARK);
    m.orb(vec3(0.07, 1.69, 0.225), Vec3::splat(0.022), DARK);
}

pub(super) fn wall_clock(m: &mut Model, state: PropState) {
    let trim = if m.aero { Pearl(0xe5ffff) } else { WALNUT };
    m.drum(vec3(0., 1.83, 0.06), 0.83, 0.13, trim)
        .rotate_x(FRAC_PI_2);
    m.drum(vec3(0., 1.83, 0.16), 0.68, 0.018, Glaze(0xfff1d7))
        .rotate_x(FRAC_PI_2);
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        m.orb(
            vec3(a.cos() * 0.27, 1.83 + a.sin() * 0.27, 0.175),
            Vec3::splat(0.028),
            Brass,
        );
    }
    let mark = m.mark();
    m.rod_no_shadow(vec3(0., 1.83, 0.2), vec3(0.02, 2.1, 0.2), 0.026, DARK);
    m.rod_no_shadow(vec3(0., 1.83, 0.21), vec3(0.27, 1.8, 0.21), 0.018, BRICK);
    m.animate_since(mark, Motion::ClockHand);
    if state.triggered.is_some() {
        let mark = m.mark();
        m.orb(vec3(0.52, 2.19, 0.14), Vec3::splat(0.07), Glow(0xffd782, 1));
        m.animate_since(mark, Motion::ClickPulse);
    }
}

pub(super) fn curtains(m: &mut Model, state: PropState) {
    let trim = if m.aero { Chrome } else { Brass };
    m.rod(vec3(-1.1, 2.55, 0.), vec3(1.1, 2.55, 0.), 0.045, trim);
    let spread = if state.off { 0.91 } else { 0.47 };
    for side in [-1., 1.] {
        for fold in 0..4 {
            let x = side * (spread + fold as f32 * 0.12);
            m.block(
                vec3(x, 1.68, 0.),
                vec3(0.13, 1.66, 0.045),
                0.035,
                Cloth(if m.aero { 0x79c8c8 } else { 0xc88168 }),
            );
            m.block(vec3(x, 2.52, 0.035), vec3(0.12, 0.08, 0.04), 0.025, trim);
        }
    }
    m.block(
        vec3(0., 1.68, -0.05),
        vec3(0.72, 1.53, 0.012),
        0.01,
        Glass(0xa9dce3, 80),
    );
    m.orb(
        vec3(0., 2.29, 0.1),
        Vec3::splat(0.13),
        Glow(if state.off { 0xffd26d } else { 0x8bd3e3 }, 1),
    );
}

pub(super) fn hanging_planter(m: &mut Model, state: PropState) {
    let trim = if m.aero { Chrome } else { Brass };
    for x in [-0.35, 0., 0.35] {
        m.rod_no_shadow(vec3(x, 2.35, 0.12), vec3(x * 0.62, 1.4, 0.18), 0.025, trim);
    }
    m.taper(
        vec3(0., 1.1, 0.3),
        0.73,
        0.43,
        0.55,
        Glaze(if m.aero { 0x72bfc0 } else { 0xdf9870 }),
    );
    m.drum(
        vec3(0., 1.36, 0.3),
        0.73,
        0.06,
        Glaze(if m.aero { 0x9dded5 } else { 0xf2c48e }),
    );
    m.drum(vec3(0., 1.4, 0.3), 0.62, 0.025, Cloth(0x594333));
    m.plant(vec3(0., 1.4, 0.34), 0.82, false);
    if state.triggered.is_some() {
        let mark = m.mark();
        for x in [-0.3, 0.3] {
            m.orb(vec3(x, 1.72, 0.33), Vec3::splat(0.045), Glow(0x9eff9a, 1));
        }
        m.animate_since(mark, Motion::ClickPulse);
    }
}

pub(super) fn wind_chime(m: &mut Model, state: PropState) {
    let trim = if m.aero { Chrome } else { Brass };
    m.block(vec3(0., 2.36, 0.), vec3(0.76, 0.08, 0.14), 0.035, trim);
    m.rod(vec3(0., 2.5, 0.), vec3(0., 2.83, 0.), 0.028, trim);
    for i in 0..5 {
        let x = (i as f32 - 2.) * 0.15;
        m.rod(
            vec3(x, 2.33, 0.),
            vec3(x, 1.54 + (i % 3) as f32 * 0.11, 0.),
            0.02,
            if m.aero { Pearl(0x9ed9d7) } else { Brass },
        );
    }
    let mark = m.mark();
    m.orb(
        vec3(0., 1.39, 0.),
        Vec3::splat(0.13),
        if state.triggered.is_some() {
            Glow(0xffd985, 1)
        } else {
            Brass
        },
    );
    m.animate_since(mark, Motion::Chime);
}
