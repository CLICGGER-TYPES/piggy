use super::*;
pub(super) fn neon_sign(m: &mut Model, state: PropState, _mood: Mood) {
    let glow = if state.off {
        0x53636b
    } else if m.aero {
        0x5ce1d4
    } else {
        0xff8ca8
    };
    m.block(
        vec3(0., 0.9, 0.06),
        vec3(0.94, 0.72, 0.055),
        0.08,
        Wood(if m.aero { 0x344e58 } else { 0x59434d }),
    );
    m.block(
        vec3(0., 0.9, 0.095),
        vec3(0.83, 0.61, 0.025),
        0.06,
        Wood(0x25343d),
    );
    // Continuous framed neon outline with a bold connected symbol.
    for (x, y) in [(-0.36, 0.9), (0.36, 0.9)] {
        m.rod(
            vec3(x, 0.64, 0.13),
            vec3(x, y + 0.27, 0.13),
            0.035,
            Cloth(glow),
        );
    }
    m.rod(
        vec3(-0.36, 1.17, 0.13),
        vec3(0.36, 1.17, 0.13),
        0.035,
        Cloth(glow),
    );
    m.rod(
        vec3(-0.36, 0.64, 0.13),
        vec3(0.36, 0.64, 0.13),
        0.035,
        Cloth(glow),
    );
    m.rod(
        vec3(-0.24, 0.78, 0.135),
        vec3(0., 1.05, 0.135),
        0.045,
        Cloth(glow),
    );
    m.rod(
        vec3(0., 1.05, 0.135),
        vec3(0.24, 0.78, 0.135),
        0.045,
        Cloth(glow),
    );
    m.rod(
        vec3(-0.18, 0.9, 0.14),
        vec3(0.18, 0.9, 0.14),
        0.035,
        Cloth(glow),
    );
    if !state.off {
        m.orb(vec3(0., 1.36, 0.06), Vec3::splat(0.035), Cloth(glow));
    }
}
pub(super) fn sauna_bench(m: &mut Model) {
    let c = Wood(if m.aero { 0xb0cfc4 } else { 0xb77d4e });
    m.block(vec3(0., 0.52, 0.), vec3(1.05, 0.13, 0.52), 0.05, c);
    for x in [-0.42, 0.42] {
        for z in [-0.18, 0.18] {
            m.rod(vec3(x, 0.46, z), vec3(x, 0.08, z), 0.055, c);
        }
    }
    for z in [-0.17, 0., 0.17] {
        m.block(
            vec3(0., 0.62, z),
            vec3(0.94, 0.035, 0.07),
            0.015,
            Wood(if m.aero { 0xcce0d7 } else { 0xd19a68 }),
        );
    }
    for x in [-0.3, 0.3] {
        m.block(vec3(x, 0.1, 0.), vec3(0.1, 0.05, 0.58), 0.025, c);
    }
}
pub(super) fn bath_cabinet(m: &mut Model, state: PropState) {
    let c = if m.aero {
        Pearl(0xd9efeb)
    } else {
        Wood(0xc4a47d)
    };
    m.block(vec3(0., 0.77, 0.12), vec3(1.12, 1.2, 0.18), 0.07, c);
    m.block(
        vec3(0., 1.36, 0.24),
        vec3(0.92, 0.48, 0.025),
        0.12,
        Glass(if m.aero { 0xc6e7e2 } else { 0xe2d8c6 }, 140),
    );
    m.block(
        vec3(0., 0.67, 0.25),
        vec3(1.25, 0.12, 0.3),
        0.06,
        Wood(if m.aero { 0xb7d6cf } else { 0x9b7755 }),
    );
    m.orb(vec3(0., 0.75, 0.34), vec3(0.38, 0.1, 0.22), Pearl(0xf3fbf5));
    m.block(vec3(0., 0.32, 0.2), vec3(1.08, 0.49, 0.18), 0.04, c);
    for x in [-0.27, 0.27] {
        m.block(
            vec3(x, 0.34, 0.3),
            vec3(0.48, 0.34, 0.035),
            0.035,
            Glass(if state.off { 0xc1d7d2 } else { 0xe8f4ef }, 135),
        );
        m.block(vec3(x, 0.35, 0.33), vec3(0.06, 0.06, 0.025), 0.015, Brass);
    }
}
pub(super) fn tapestry(m: &mut Model) {
    let c = if m.aero { 0x80b9b5 } else { 0xc17d67 };
    m.block(
        vec3(0., 0.88, 0.06),
        vec3(0.98, 1.18, 0.035),
        0.035,
        Cloth(c),
    );
    m.rod(
        vec3(-0.57, 1.52, 0.06),
        vec3(0.57, 1.52, 0.06),
        0.055,
        Wood(0x805b43),
    );
    for x in [-0.35, -0.12, 0.12, 0.35] {
        m.rod(
            vec3(x, 0.35, 0.08),
            vec3(x * 0.92, 0.12, 0.08),
            0.025,
            Cloth(if m.aero { 0xd9e9ce } else { 0xe7b99a }),
        );
    }
    m.orb(
        vec3(0., 0.94, 0.095),
        vec3(0.28, 0.42, 0.025),
        Cloth(if m.aero { 0x52938b } else { 0x80567d }),
    );
    m.orb(
        vec3(0., 0.94, 0.12),
        vec3(0.12, 0.3, 0.025),
        Cloth(0xe8c581),
    );
}
pub(super) fn bulletin_board(m: &mut Model) {
    m.block(
        vec3(0., 0.9, 0.1),
        vec3(1.25, 1.08, 0.09),
        0.07,
        Wood(0x805b43),
    );
    m.block(
        vec3(0., 0.9, 0.16),
        vec3(1.12, 0.94, 0.035),
        0.045,
        Cloth(if m.aero { 0xc59575 } else { 0xb78361 }),
    );
    for (x, y, c) in [
        (-0.34, 1.18, 0x8cbac0),
        (0.02, 1.2, 0xe5c673),
        (0.34, 1.12, 0xd99186),
        (-0.24, 0.66, 0x8eb28d),
        (0.29, 0.68, 0xb69bc6),
    ] {
        m.block(vec3(x, y, 0.19), vec3(0.32, 0.26, 0.02), 0.025, Cloth(c));
        m.orb(vec3(x, y + 0.09, 0.21), Vec3::splat(0.035), Brass);
    }
    m.block(
        vec3(0.42, 0.45, 0.2),
        vec3(0.18, 0.07, 0.04),
        0.02,
        Wood(0xb58a5a),
    );
}
