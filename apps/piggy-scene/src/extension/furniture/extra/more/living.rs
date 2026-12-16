use super::*;

pub(super) fn corner_sofa(m: &mut Model) {
    let a = if m.aero { 0x72c9c1 } else { 0xd48c68 };
    let b = if m.aero { 0xc5eee4 } else { 0xf2c99b };
    for (p, s) in [
        (vec3(-0.55, 0.38, 0.05), vec3(0.72, 0.34, 1.15)),
        (vec3(0.08, 0.38, 0.48), vec3(1.55, 0.34, 0.68)),
        (vec3(-0.55, 0.78, -0.42), vec3(0.72, 0.75, 0.2)),
        (vec3(0.08, 0.78, 0.84), vec3(1.55, 0.75, 0.2)),
    ] {
        m.block(p, s, 0.09, Cloth(a));
    }
    m.block(
        vec3(-0.55, 0.62, -0.18),
        vec3(0.72, 0.2, 0.68),
        0.08,
        Cloth(b),
    );
    m.block(
        vec3(0.08, 0.62, 0.48),
        vec3(1.55, 0.2, 0.68),
        0.08,
        Cloth(b),
    );
    // Low feet sit directly below the two intersecting seat rails.
    for (x, z) in [(-0.82, -0.38), (-0.82, 0.42), (0.65, 0.2), (-0.1, 0.82)] {
        m.block(
            vec3(x, 0.15, z),
            vec3(0.13, 0.3, 0.13),
            0.04,
            Wood(0x8b6246),
        );
    }
    for x in [-0.38, 0.12] {
        m.pillow(
            vec3(x, 0.87, 0.32),
            0.3,
            if m.aero { 0xfff5df } else { 0x77c9bd },
            -0.2,
        );
    }
}
pub(super) fn fireplace(m: &mut Model, state: PropState) {
    let stone = if m.aero {
        Pearl(0xd9eee9)
    } else {
        Wood(0xd3b998)
    };
    // Masonry jambs and lintel frame a real open firebox instead of hiding it.
    for x in [-0.62, 0.62] {
        m.block(vec3(x, 0.92, 0.), vec3(0.3, 1.56, 0.42), 0.06, stone);
    }
    m.block(vec3(0., 1.7, 0.), vec3(1.52, 0.28, 0.46), 0.06, stone);
    m.block(vec3(0., 0.25, 0.), vec3(1.5, 0.24, 0.46), 0.06, stone);
    m.block(
        vec3(0., 0.86, 0.2),
        vec3(0.92, 0.92, 0.04),
        0.035,
        Wood(0x302a31),
    );
    m.block(
        vec3(0., 0.17, 0.28),
        vec3(1.22, 0.12, 0.55),
        0.04,
        Wood(0x80583e),
    );
    // Two crossed logs rest on the hearth; layered flame tongues rise behind them.
    m.rod(
        vec3(-0.34, 0.42, 0.29),
        vec3(0.34, 0.42, 0.29),
        0.1,
        Wood(0x68442f),
    );
    m.rod(
        vec3(-0.24, 0.36, 0.3),
        vec3(0.26, 0.49, 0.3),
        0.08,
        Wood(0x86563a),
    );
    if !state.off {
        for (x, h) in [(-0.24, 0.58), (0., 0.79), (0.23, 0.62)] {
            m.orb(
                vec3(x, h, 0.25),
                vec3(0.26, h * 0.78, 0.15),
                Cloth(0xff762f),
            );
            m.orb(
                vec3(x, h + 0.07, 0.28),
                vec3(0.16, h * 0.48, 0.1),
                Cloth(0xffdc70),
            );
        }
    }
    for x in [-0.52, 0.52] {
        m.block(vec3(x, 1.12, 0.23), vec3(0.13, 0.44, 0.05), 0.02, Brass);
    }
}
