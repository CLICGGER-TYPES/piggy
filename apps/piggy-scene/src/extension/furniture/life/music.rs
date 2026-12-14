// Furniture models in the music group.
use super::*;

pub(super) fn guitar(m: &mut Model, state: PropState) {
    let wood = if m.aero {
        Pearl(0x72b9c4)
    } else {
        Glaze(0xce8c59)
    };
    m.orb(vec3(0., 0.54, 0.), vec3(0.57, 0.5, 0.2), wood);
    m.orb(vec3(0., 0.73, 0.), vec3(0.42, 0.33, 0.21), wood);
    m.block(vec3(0., 1.27, 0.), vec3(0.15, 1.0, 0.15), 0.04, WOOD)
        .rotate_z(-0.2);
    m.block(
        vec3(0., 1.79, 0.),
        vec3(0.23, 0.4, 0.17),
        0.055,
        if m.aero { Chrome } else { WALNUT },
    )
    .rotate_z(-0.2);
    m.orb(
        vec3(0., 0.59, 0.12),
        Vec3::splat(0.15),
        if state.triggered.is_some() {
            Glow(0xffd779, 1)
        } else {
            Brass
        },
    );
    for x in [-0.06, -0.02, 0.02, 0.06] {
        m.rod(vec3(x, 0.55, 0.12), vec3(x, 1.91, 0.12), 0.009, Chrome);
    }
    for i in 0..5 {
        let y = 0.98 + i as f32 * 0.13;
        m.block(vec3(0., y, 0.1), vec3(0.19, 0.015, 0.018), 0.003, Brass)
            .rotate_z(-0.2);
    }
    let mark = m.mark();
    m.orb(vec3(0., 0.59, 0.2), Vec3::splat(0.07), Glow(0xffd779, 1));
    m.animate_since(mark, Motion::ClickPulse);
}

pub(super) fn drum_kit(m: &mut Model, state: PropState) {
    m.drum(
        vec3(0., 0.51, 0.),
        0.88,
        0.77,
        Cloth(if m.aero { 0x54a9b1 } else { 0xc76658 }),
    );
    m.drum(vec3(-0.58, 0.61, 0.), 0.42, 0.64, Chrome);
    m.drum(vec3(0.58, 0.61, 0.), 0.42, 0.64, Chrome);
    m.drum(vec3(0., 1.02, -0.43), 0.34, 0.57, Cloth(0xebc37b));
    for x in [-0.53, 0.53] {
        m.rod(vec3(x, 0.95, 0.), vec3(x, 0.1, 0.), 0.035, Brass);
    }
    for x in [-0.33, 0.33] {
        m.rod(vec3(x, 1.37, 0.), vec3(x, 1.95, 0.), 0.035, Brass);
        m.drum(vec3(x, 1.95, 0.), 0.4, 0.025, Brass);
    }
    if state.triggered.is_some() {
        let mark = m.mark();
        m.orb(vec3(0., 1.25, 0.), Vec3::splat(0.12), Glow(0xffda8b, 1));
        m.animate_since(mark, Motion::ClickPulse);
    }
}

pub(super) fn speaker(m: &mut Model, state: PropState) {
    for x in [-0.37, 0.37] {
        m.block(
            vec3(x, 0.63, 0.),
            vec3(0.58, 1.2, 0.57),
            0.1,
            if m.aero {
                Pearl(0x4a7783)
            } else {
                Cloth(0x534d4c)
            },
        );
        m.orb(vec3(x, 0.39, 0.3), vec3(0.39, 0.43, 0.08), DARK);
        m.orb(
            vec3(x, 0.86, 0.3),
            vec3(0.26, 0.28, 0.08),
            if state.off {
                Pearl(0x9a9388)
            } else {
                Glow(0x68d6d5, 1)
            },
        );
        m.orb(
            vec3(x, 0.86, 0.35),
            vec3(0.14, 0.16, 0.04),
            if state.off {
                Matte(DARK)
            } else {
                Pearl(0x4b8f9a)
            },
        );
    }
    m.block(vec3(0., 0.13, 0.), vec3(1.55, 0.11, 0.74), 0.04, WOOD);
}

pub(super) fn radio(m: &mut Model, state: PropState) {
    m.block(
        vec3(0., 0.5, 0.),
        vec3(1.1, 0.79, 0.65),
        0.13,
        if m.aero {
            Pearl(0x4d9da6)
        } else {
            Lacquer(0xb66550)
        },
    );
    m.block(
        vec3(0., 0.54, 0.34),
        vec3(0.71, 0.43, 0.025),
        0.05,
        Cloth(0x344b4c),
    );
    for i in 0..7 {
        let x = -0.27 + i as f32 * 0.09;
        m.block(
            vec3(x, 0.53, 0.36),
            vec3(0.025, 0.3, 0.015),
            0.005,
            Cloth(if i % 2 == 0 { 0xd6c39a } else { 0x647b78 }),
        );
    }
    for x in [-0.38, 0.38] {
        m.drum(vec3(x, 0.52, 0.38), 0.15, 0.035, Brass)
            .rotate_x(FRAC_PI_2);
    }
    m.rod(
        vec3(-0.35, 0.93, -0.1),
        vec3(-0.58, 1.35, -0.1),
        0.025,
        Chrome,
    );
    if !state.off {
        let mark = m.mark();
        m.orb(vec3(0.4, 0.97, 0.1), Vec3::splat(0.08), Glow(0x8cf4d2, 1));
        m.animate_since(mark, Motion::SoundPulse);
    }
}

pub(super) fn projector(m: &mut Model, state: PropState) {
    m.block(
        vec3(0., 0.56, 0.),
        vec3(0.84, 0.38, 0.74),
        0.13,
        if m.aero {
            Pearl(0xe3ffff)
        } else {
            Pearl(0xfff0d8)
        },
    );
    m.block(vec3(0., 0.68, 0.3), vec3(0.36, 0.23, 0.1), 0.08, DARK);
    m.orb(
        vec3(0., 0.68, 0.36),
        Vec3::splat(0.13),
        if state.off {
            Pearl(0x8b8a83)
        } else {
            Glow(0xa9eeff, 2)
        },
    );
    for x in [-0.23, 0.23] {
        m.block(vec3(x, 0.34, 0.), vec3(0.11, 0.1, 0.48), 0.03, Chrome);
    }
    if !state.off {
        m.light(vec3(0., 0.68, 0.6), 250.);
    }
}

pub(super) fn microphone(m: &mut Model, state: PropState) {
    let trim = if m.aero { Chrome } else { Brass };
    m.drum(Vec3::Y * 0.09, 0.64, 0.16, trim);
    m.rod(vec3(0., 0.18, 0.), vec3(0., 1.02, 0.), 0.045, trim);
    m.rod(vec3(-0.2, 1.02, 0.), vec3(0.2, 1.02, 0.), 0.035, trim);
    m.rod(vec3(0., 1.03, 0.), vec3(0., 1.73, 0.), 0.04, trim);
    m.orb(
        vec3(0., 1.82, 0.),
        vec3(0.18, 0.29, 0.18),
        if state.triggered.is_some() {
            Glow(0xffd785, 1)
        } else {
            Matte(DARK)
        },
    );
    for y in [1.78, 1.85, 1.92] {
        m.rod(vec3(-0.07, y, 0.04), vec3(0.07, y, 0.04), 0.012, Chrome);
    }
    if state.triggered.is_some() {
        let mark = m.mark();
        m.orb(vec3(0.24, 1.6, 0.), Vec3::splat(0.06), Glow(0xffca70, 1));
        m.animate_since(mark, Motion::SoundPulse);
    }
}
