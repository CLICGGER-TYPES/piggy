use super::*;
pub(super) fn drawing_table(m: &mut Model) {
    let wood = if m.aero {
        Pearl(0xe5f6ef)
    } else {
        Wood(0xb98253)
    };
    m.block(vec3(0., 0.78, 0.), vec3(1.35, 0.13, 0.92), 0.06, wood);
    for x in [-0.53, 0.53] {
        for z in [-0.34, 0.34] {
            m.rod(vec3(x, 0.72, z), vec3(x, 0.08, z), 0.07, Wood(0x82583d));
        }
    }
    m.block(
        vec3(0., 0.94, -0.15),
        vec3(0.86, 0.035, 0.62),
        0.025,
        Cloth(0xf8f0dc),
    )
    .rotate_x(-0.12);
    m.block(
        vec3(-0.32, 0.99, -0.23),
        vec3(0.22, 0.025, 0.3),
        0.01,
        Cloth(0x6caeb5),
    )
    .rotate_y(0.15);
    for x in [-0.48, 0.48] {
        m.block(vec3(x, 0.88, 0.25), vec3(0.12, 0.13, 0.08), 0.025, Brass);
    }
}
pub(super) fn gaming_desk(m: &mut Model, state: PropState) {
    let c = if m.aero { 0x3d6471 } else { 0x59475b };
    m.block(
        vec3(0., 0.78, 0.),
        vec3(1.55, 0.12, 0.76),
        0.06,
        Wood(if m.aero { 0xd9eee5 } else { 0x9b704e }),
    );
    for x in [-0.61, 0.61] {
        m.rod(vec3(x, 0.71, -0.24), vec3(x, 0.08, -0.24), 0.06, Brass);
    }
    for x in [-0.4, 0.4] {
        m.rod(vec3(x, 0.84, -0.24), vec3(x, 1.02, -0.24), 0.045, Chrome);
        m.block(vec3(x, 1.29, -0.24), vec3(0.55, 0.45, 0.08), 0.045, Wood(c));
        m.block(
            vec3(x, 1.3, -0.19),
            vec3(0.46, 0.34, 0.025),
            0.015,
            Cloth(if state.off { 0x334550 } else { 0x55c9d5 }),
        );
    }
    m.block(
        vec3(0., 0.91, 0.05),
        vec3(0.55, 0.08, 0.32),
        0.035,
        Wood(0x3d414b),
    );
    for x in [-0.15, 0.15] {
        m.rod(
            vec3(x, 0.95, 0.07),
            vec3(x, 1.0, 0.07),
            0.025,
            Cloth(0x68d6dc),
        );
    }
    m.block(
        vec3(0., 0.57, 0.38),
        vec3(0.55, 0.09, 0.55),
        0.1,
        Cloth(if m.aero { 0x6ac2bf } else { 0xb96658 }),
    );
    m.block(
        vec3(0., 0.89, 0.61),
        vec3(0.55, 0.55, 0.12),
        0.08,
        Cloth(if m.aero { 0x6ac2bf } else { 0xb96658 }),
    );
}
pub(super) fn kitchen_island(m: &mut Model) {
    let base = if m.aero {
        Pearl(0xe6f2ed)
    } else {
        Wood(0xd6b68c)
    };
    m.block(vec3(0., 0.58, 0.), vec3(1.25, 1.02, 0.88), 0.07, base);
    m.block(
        vec3(0., 1.12, 0.),
        vec3(1.48, 0.16, 1.02),
        0.06,
        if m.aero {
            Pearl(0xf6fffc)
        } else {
            Wood(0x806147)
        },
    );
    for x in [-0.38, 0.38] {
        m.block(
            vec3(x, 0.58, 0.45),
            vec3(0.48, 0.38, 0.025),
            0.035,
            Wood(if m.aero { 0xb9d8d2 } else { 0xc99b69 }),
        );
        m.block(vec3(x, 0.58, 0.48), vec3(0.08, 0.035, 0.035), 0.015, Brass);
    }
    m.drum(vec3(0., 1.23, -0.14), 0.26, 0.035, Brass);
    m.block(
        vec3(0.42, 1.25, -0.31),
        vec3(0.34, 0.08, 0.2),
        0.04,
        Cloth(0x76aa7b),
    );
}
pub(super) fn microwave_rack(m: &mut Model, state: PropState) {
    let wood = if m.aero {
        Pearl(0xd9eee9)
    } else {
        Wood(0xb68a61)
    };
    for y in [0.16, 0.78, 1.4] {
        m.block(vec3(0., y, 0.), vec3(0.82, 0.07, 0.52), 0.035, wood);
    }
    for x in [-0.36, 0.36] {
        m.rod(
            vec3(x, 0.05, -0.2),
            vec3(x, 1.55, -0.2),
            0.045,
            Wood(0x805c42),
        );
    }
    m.block(
        vec3(0., 1.08, 0.),
        vec3(0.64, 0.48, 0.42),
        0.055,
        Wood(0x566570),
    );
    m.block(
        vec3(0., 1.1, 0.218),
        vec3(0.48, 0.32, 0.025),
        0.025,
        Glass(if state.off { 0x64737a } else { 0x79b7c0 }, 150),
    );
    m.block(vec3(0.22, 1.11, 0.24), vec3(0.055, 0.08, 0.02), 0.01, Brass);
    m.orb(
        vec3(-0.2, 0.26, 0.),
        vec3(0.16, 0.14, 0.16),
        Cloth(0xe4a65b),
    );
    m.orb(
        vec3(0.13, 0.26, 0.),
        vec3(0.14, 0.14, 0.14),
        Cloth(0x7eaa7c),
    );
}
