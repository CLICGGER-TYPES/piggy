use super::*;
pub(super) fn rocking_horse(m: &mut Model, state: PropState) {
    let mark = m.mark();
    let wood = Wood(if m.aero { 0xc3d9c8 } else { 0xb98251 });
    for (x, y) in [
        (-0.55, 0.12),
        (-0.4, 0.06),
        (-0.2, 0.025),
        (0., 0.),
        (0.2, 0.025),
        (0.4, 0.06),
        (0.55, 0.12),
    ] {
        m.rod(
            vec3(x, y, 0.),
            vec3(x + 0.18, y + 0.015, 0.),
            0.055,
            Wood(0x895d3e),
        );
    }
    m.orb(vec3(0., 0.62, 0.), vec3(0.86, 0.52, 0.48), wood);
    m.orb(vec3(0.34, 0.78, 0.), vec3(0.38, 0.48, 0.34), wood);
    m.rod(vec3(0.28, 0.68, 0.), vec3(0.48, 1.08, 0.), 0.21, wood);
    m.orb(vec3(0.5, 1.14, 0.), vec3(0.42, 0.38, 0.38), wood);
    for x in [0.39, 0.56] {
        m.rod(vec3(x, 1.25, 0.), vec3(x + 0.02, 1.42, 0.), 0.07, wood);
    }
    m.orb(vec3(0.68, 1.13, 0.02), vec3(0.17, 0.11, 0.12), wood);
    for x in [0.47, 0.61] {
        m.orb(vec3(x, 1.18, 0.19), Vec3::splat(0.025), Wood(0x393536));
    }
    for x in [-0.24, 0.16] {
        m.rod(vec3(x, 0.56, 0.), vec3(x, 0.18, 0.), 0.055, wood);
    }
    m.block(
        vec3(0.08, 0.91, 0.02),
        vec3(0.4, 0.09, 0.34),
        0.08,
        Cloth(if m.aero { 0x58b8b4 } else { 0xc96857 }),
    );
    m.rod(vec3(0.03, 0.8, 0.18), vec3(0.58, 0.8, 0.18), 0.025, Brass);
    if state.triggered.is_some() {
        m.animate_since(mark, Motion::ClickPulse);
    }
}
pub(super) fn dollhouse(m: &mut Model) {
    let wall = if m.aero {
        Pearl(0xdaf0e9)
    } else {
        Wood(0xe2c49c)
    };
    m.block(vec3(0., 0.68, 0.), vec3(1.08, 1.2, 0.48), 0.05, wall);
    m.block(
        vec3(-0.27, 1.62, 0.),
        vec3(0.88, 0.12, 0.62),
        0.035,
        Wood(0x9c6948),
    )
    .rotate_z(0.66);
    m.block(
        vec3(0.27, 1.62, 0.),
        vec3(0.88, 0.12, 0.62),
        0.035,
        Wood(0x9c6948),
    )
    .rotate_z(-0.66);
    m.block(
        vec3(0., 0.69, 0.25),
        vec3(1.0, 0.06, 0.035),
        0.025,
        Wood(0x9b7756),
    );
    for (x, y, c) in [
        (-0.27, 0.88, 0xdf9f8a),
        (0.27, 0.88, 0x92b5ad),
        (-0.27, 1.43, 0xe6c878),
        (0.27, 1.43, 0xb49ac3),
    ] {
        m.block(vec3(x, y, 0.05), vec3(0.37, 0.39, 0.045), 0.025, Cloth(c));
        m.block(
            vec3(x, y, 0.08),
            vec3(0.29, 0.31, 0.02),
            0.02,
            Glass(c, 110),
        );
        m.block(
            vec3(x, y - 0.2, 0.1),
            vec3(0.34, 0.035, 0.025),
            0.015,
            Wood(0x9b7756),
        );
    }
    m.block(
        vec3(0., 1.13, 0.25),
        vec3(0.07, 0.92, 0.035),
        0.02,
        Wood(0x9b7756),
    );
    m.block(
        vec3(0., 1.13, -0.05),
        vec3(0.98, 0.045, 0.4),
        0.02,
        Wood(0x9b7756),
    );
}
pub(super) fn water_dispenser(m: &mut Model, state: PropState) {
    let c = if m.aero {
        Pearl(0xe3f3ee)
    } else {
        Wood(0xe4d6bc)
    };
    m.block(vec3(0., 0.48, 0.), vec3(0.52, 0.88, 0.48), 0.07, c);
    m.orb(
        vec3(0., 1.29, 0.),
        vec3(0.62, 0.72, 0.62),
        Glass(if state.off { 0x8db9c5 } else { 0x75c8d1 }, 150),
    );
    m.block(
        vec3(0., 0.92, 0.27),
        vec3(0.38, 0.2, 0.04),
        0.04,
        Wood(0x566770),
    );
    for x in [-0.11, 0.11] {
        m.rod(
            vec3(x, 0.9, 0.3),
            vec3(x, 0.72, 0.3),
            0.025,
            if x < 0. {
                Cloth(0x72b5d1)
            } else {
                Cloth(0xe57d68)
            },
        );
    }
    m.block(
        vec3(0., 0.05, 0.),
        vec3(0.6, 0.1, 0.56),
        0.04,
        Wood(0x71838a),
    );
}
pub(super) fn air_purifier(m: &mut Model, state: PropState) {
    m.block(
        vec3(0., 0.08, 0.),
        vec3(0.54, 0.16, 0.5),
        0.08,
        Wood(0x75888a),
    );
    m.block(
        vec3(0., 0.275, 0.),
        vec3(0.27, 0.25, 0.27),
        0.055,
        Wood(0x9caaa4),
    );
    m.orb(
        vec3(0., 0.68, 0.),
        vec3(0.38, 0.58, 0.36),
        Pearl(if m.aero { 0xdff0eb } else { 0xe9dfcf }),
    );
    m.block(
        vec3(0., 0.3, 0.19),
        vec3(0.42, 0.12, 0.025),
        0.07,
        Wood(0x55666a),
    );
    for y in [0.44, 0.52, 0.6, 0.68, 0.76, 0.84, 0.92] {
        m.block(
            vec3(0., y, 0.19),
            vec3(0.3, 0.025, 0.018),
            0.012,
            Wood(0x91aaa7),
        );
    }
    m.orb(
        vec3(0., 1.04, 0.),
        Vec3::splat(0.14),
        Cloth(if state.off { 0x899b9d } else { 0x61cbc1 }),
    );
}
