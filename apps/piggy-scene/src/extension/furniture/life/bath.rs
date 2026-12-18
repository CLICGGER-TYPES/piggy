// Furniture models in the bath group.
use super::*;

pub(super) fn shower(m: &mut Model, state: PropState) {
    let trim = if m.aero { Chrome } else { Brass };
    m.block(
        vec3(0., 1.3, -0.4),
        vec3(1.18, 2.55, 0.1),
        0.045,
        if m.aero {
            Pearl(0xf4f2ea)
        } else {
            Glaze(0xf1dfc3)
        },
    );
    for x in [-0.53, 0.53] {
        m.rod(vec3(x, 0.04, -0.36), vec3(x, 2.58, -0.36), 0.05, trim);
    }
    m.rod(
        vec3(-0.53, 2.42, -0.36),
        vec3(0.53, 2.42, -0.36),
        0.045,
        trim,
    );
    // The riser bends forward so the spray sits above the pig's head and name.
    m.rod(vec3(0., 2.51, -0.36), vec3(0., 2.51, -0.18), 0.055, trim);
    m.rod(vec3(0., 2.51, -0.18), vec3(0., 2.51, 0.43), 0.055, trim);
    m.rod(vec3(0., 2.51, 0.43), vec3(0., 2.39, 0.51), 0.055, trim);
    m.drum(vec3(0., 2.37, 0.51), 0.38, 0.09, trim);
    for i in 0..9 {
        let a = i as f32 * TAU / 9.;
        m.orb(
            vec3(a.cos() * 0.13, 2.315, 0.51 + a.sin() * 0.13),
            Vec3::splat(0.026),
            Pearl(0xe9ffff),
        );
    }
    m.block(
        vec3(0., 0.07, 0.),
        vec3(1.38, 0.14, 1.14),
        0.065,
        if m.aero {
            Pearl(0xf4f2ea)
        } else {
            Glaze(0xc9dfdc)
        },
    );
    if state.running {
        for (i, x) in [-0.42, -0.15, 0.15, 0.42].into_iter().enumerate() {
            let mark = m.mark();
            m.rod(
                vec3(x, 2.28, 0.47),
                vec3(x * 1.04, 0.66, 0.52 + (i % 2) as f32 * 0.08),
                0.065,
                if i % 2 == 0 {
                    Glow(0x56d8f2, 1)
                } else {
                    Pearl(0xf2ffff)
                },
            );
            m.animate_since(mark, Motion::ShowerStream(i));
        }
        for i in 0..20 {
            let f = i as f32;
            let x = ((f * 0.618).fract() - 0.5) * 0.76;
            let z = 0.38 + (f * 1.71).sin().abs() * 0.27;
            let mark = m.mark();
            m.orb(
                vec3(x, 2.22 - (f % 3.) * 0.08, z),
                vec3(0.075, 0.11, 0.075),
                Pearl(if i % 3 == 0 { 0xf4ffff } else { 0x7de5f5 }),
            );
            m.animate_since(mark, Motion::ShowerDrop(i));
        }
        for i in 0..12 {
            let a = i as f32 * TAU / 12.;
            let radius = 0.38 + (i % 3) as f32 * 0.035;
            let mark = m.mark();
            m.orb(
                vec3(a.cos() * radius, 0.2, 0.36 + a.sin() * radius),
                vec3(0.18, 0.11, 0.16),
                Pearl(0xf7ffff),
            );
            m.animate_since(mark, Motion::ShowerFoam(i));
        }
    }
    m.drum(vec3(0., 0.15, 0.4), 0.13, 0.08, trim);
}

pub(super) fn bathtub(m: &mut Model) {
    let shell = if m.aero {
        Pearl(0xf8f7f1)
    } else {
        Glaze(0xfff1dc)
    };
    m.block(vec3(0., 0.28, 0.), vec3(1.75, 0.48, 1.18), 0.17, shell);
    m.block(vec3(0., 0.52, 0.), vec3(1.62, 0.12, 1.06), 0.13, shell);
    m.block(
        vec3(0., 0.585, 0.02),
        vec3(1.35, 0.05, 0.77),
        0.18,
        if m.aero {
            Display(Pattern::Lagoon, 1)
        } else {
            Glaze(0x92cdd3)
        },
    );
    if m.aero {
        m.colored_light(vec3(0., 0.84, 0.), 660., 0x6be7ff);
    }
    for x in [-0.64, 0.64] {
        m.block(vec3(x, 0.08, 0.), vec3(0.1, 0.16, 0.82), 0.03, Brass);
    }
    m.rod(
        vec3(-0.48, 0.55, -0.48),
        vec3(-0.48, 0.85, -0.48),
        0.045,
        Chrome,
    );
    m.rod(
        vec3(-0.48, 0.85, -0.48),
        vec3(-0.18, 0.85, -0.48),
        0.045,
        Chrome,
    );
    m.block(vec3(0.48, 0.63, -0.48), vec3(0.34, 0.04, 0.12), 0.02, Brass);
    for (x, z, size) in [
        (-0.51, -0.14, 0.18),
        (-0.39, -0.18, 0.13),
        (0.46, 0.21, 0.16),
        (0.35, 0.24, 0.1),
    ] {
        m.orb(vec3(x, 0.615, z), Vec3::splat(size), Pearl(0xf9ffff));
    }
}

pub(super) fn toilet(m: &mut Model) {
    let porcelain = if m.aero {
        Pearl(0xf0ffff)
    } else {
        Pearl(0xfff4de)
    };
    m.block(
        vec3(0., 0.85, -0.3),
        vec3(0.72, 0.92, 0.35),
        0.12,
        porcelain,
    );
    m.block(vec3(0., 0.14, 0.), vec3(0.7, 0.2, 0.68), 0.17, porcelain);
    m.orb(vec3(0., 0.43, 0.04), vec3(0.68, 0.32, 0.7), porcelain);
    m.orb(
        vec3(0., 0.55, 0.04),
        vec3(0.54, 0.16, 0.57),
        if m.aero { Chrome } else { OAK },
    );
    m.orb(vec3(0., 0.58, 0.04), vec3(0.44, 0.11, 0.47), porcelain);
    m.block(
        vec3(0.28, 0.96, -0.11),
        vec3(0.035, 0.16, 0.03),
        0.012,
        Chrome,
    );
}

pub(super) fn vanity(m: &mut Model) {
    m.block(
        vec3(0., 0.49, 0.),
        vec3(1.42, 0.88, 0.92),
        0.06,
        if m.aero { Pearl(0xdff5f1) } else { OAK },
    );
    m.block(
        vec3(0., 0.97, 0.),
        vec3(1.55, 0.12, 1.03),
        0.07,
        if m.aero { Chrome } else { Pearl(0xfff6e6) },
    );
    m.orb(
        vec3(0., 1.04, 0.02),
        vec3(0.82, 0.12, 0.58),
        Pearl(0xb6e6e4),
    );
    m.block(vec3(0., 1.83, -0.42), vec3(0.94, 1.29, 0.07), 0.16, Brass);
    m.block(
        vec3(0., 1.83, -0.36),
        vec3(0.79, 1.12, 0.025),
        0.13,
        Glass(0xc3f6f5, 95),
    );
    m.rod(vec3(0., 1.1, -0.32), vec3(0., 1.39, -0.32), 0.04, Chrome);
    m.rod(vec3(0., 1.39, -0.32), vec3(0.16, 1.39, -0.12), 0.04, Chrome);
    m.orb(vec3(-0.46, 1.07, 0.28), Vec3::splat(0.1), Glaze(0xe9977e));
    m.taper(vec3(0.48, 1.11, -0.1), 0.11, 0.15, 0.23, Glaze(0x75b98a));
}

pub(super) fn towel_rail(m: &mut Model) {
    let trim = if m.aero { Chrome } else { Brass };
    for x in [-0.58, 0.58] {
        m.block(vec3(x, 1.61, -0.13), vec3(0.12, 0.17, 0.1), 0.035, trim);
    }
    m.rod(
        vec3(-0.61, 1.63, -0.065),
        vec3(0.61, 1.63, -0.065),
        0.055,
        trim,
    );
    for x in [-0.36, 0., 0.36] {
        m.block(
            vec3(x, 1.12, 0.),
            vec3(0.38, 0.93, 0.055),
            0.07,
            Cloth(if (x * 10.) as i32 == 0 {
                0xb8dfe1
            } else {
                0xf8e5ca
            }),
        );
        m.block(
            vec3(x, 0.72, 0.04),
            vec3(0.37, 0.07, 0.06),
            0.03,
            Cloth(0x80b9bb),
        );
    }
}

pub(super) fn hamper(m: &mut Model) {
    m.block(
        vec3(0., 0.36, 0.),
        vec3(0.95, 0.69, 0.83),
        0.12,
        if m.aero { Pearl(0x86bfb5) } else { OAK },
    );
    for i in 0..7 {
        let x = -0.36 + i as f32 * 0.12;
        m.block(
            vec3(x, 0.34, 0.43),
            vec3(0.045, 0.53, 0.025),
            0.02,
            if m.aero { Pearl(0xd1ece0) } else { HONEY },
        );
    }
    m.block(
        vec3(0., 0.74, 0.),
        vec3(1.0, 0.1, 0.88),
        0.08,
        Cloth(0xf0d7b2),
    );
    m.orb(
        vec3(0.08, 0.84, 0.02),
        vec3(0.36, 0.13, 0.27),
        Cloth(0xaed9db),
    );
    m.orb(
        vec3(-0.19, 0.82, 0.05),
        vec3(0.24, 0.13, 0.2),
        Cloth(0xe79584),
    );
}
