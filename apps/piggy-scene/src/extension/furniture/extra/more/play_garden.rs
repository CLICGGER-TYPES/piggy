use super::*;
pub(super) fn claw_machine(m: &mut Model, state: PropState) {
    m.block(
        vec3(0., 0.52, 0.),
        vec3(0.96, 1.02, 0.78),
        0.08,
        Wood(if m.aero { 0x6ab9b8 } else { 0xd87565 }),
    );
    // Tall clear cabinet with a four-post frame and a bright marquee.
    m.block(
        vec3(0., 1.13, 0.),
        vec3(0.88, 1.22, 0.68),
        0.035,
        Glass(0xa8e3e4, 105),
    );
    for x in [-0.43, 0.43] {
        for z in [-0.34, 0.34] {
            m.rod(vec3(x, 0.59, z), vec3(x, 1.78, z), 0.035, Chrome);
        }
    }
    m.block(
        vec3(0., 1.86, 0.),
        vec3(0.98, 0.22, 0.78),
        0.04,
        Wood(if m.aero { 0x4fbec3 } else { 0xdb735f }),
    );
    m.block(
        vec3(0., 1.87, 0.405),
        vec3(0.72, 0.12, 0.025),
        0.025,
        Cloth(if state.off { 0x788890 } else { 0xffd45f }),
    );
    for x in [-0.28, -0.09, 0.1, 0.29] {
        m.orb(
            vec3(x, 1.88, 0.43),
            Vec3::splat(0.035),
            Cloth([0xe76d74, 0x68cbd0, 0xf0b951, 0xa68bd0][((x * 100.) as i32 + 30) as usize % 4]),
        );
    }
    for (i, (x, z, c)) in [
        (-0.25, -0.08, 0xef9c6b),
        (0., 0.1, 0x77abc0),
        (0.25, -0.08, 0xeacb73),
        (-0.13, 0.2, 0x9b83bd),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 0.93 + (i % 2) as f32 * 0.16;
        m.orb(vec3(x, y, z), vec3(0.29, 0.27, 0.27), Cloth(c));
        // Ears, snout and dark bead eyes make each prize read as a plush toy.
        for ex in [-0.08, 0.08] {
            m.orb(
                vec3(x + ex, y + 0.17, z + 0.08),
                vec3(0.09, 0.12, 0.075),
                Cloth(c),
            );
        }
        m.orb(
            vec3(x, y - 0.035, z + 0.14),
            vec3(0.07, 0.05, 0.035),
            Cloth(0xf4d4b2),
        );
        for ex in [-0.045, 0.045] {
            m.orb(
                vec3(x + ex, y + 0.025, z + 0.17),
                Vec3::splat(0.035),
                Wood(0x30333b),
            );
        }
    }
    m.rod(vec3(0., 1.76, -0.1), vec3(0., 1.37, -0.1), 0.025, Chrome);
    m.rod(
        vec3(-0.12, 1.38, -0.1),
        vec3(0.12, 1.38, -0.1),
        0.02,
        Chrome,
    );
    for x in [-0.12, -0.04, 0.04, 0.12] {
        m.rod(vec3(x, 1.38, -0.1), vec3(x, 1.25, -0.1), 0.012, Chrome);
    }
    for x in [-0.12, 0., 0.12] {
        m.rod(vec3(x, 1.25, -0.1), vec3(x, 1.19, -0.1), 0.018, Chrome);
    }
    m.block(
        vec3(0., 0.12, 0.),
        vec3(1.02, 0.12, 0.84),
        0.055,
        Wood(0x37434b),
    );
    m.block(
        vec3(0., 0.55, 0.405),
        vec3(0.6, 0.28, 0.025),
        0.035,
        Glass(if state.off { 0x59686d } else { 0x72c6d0 }, 170),
    );
    m.orb(vec3(0.35, 0.55, 0.42), vec3(0.1, 0.13, 0.06), Brass);
    m.block(
        vec3(0.2, 0.6, 0.44),
        vec3(0.24, 0.11, 0.035),
        0.025,
        Wood(0x384751),
    );
    m.orb(vec3(0.32, 0.69, 0.46), Vec3::splat(0.055), Cloth(0xdf4d61));
    m.orb(vec3(0.11, 0.69, 0.46), Vec3::splat(0.045), Cloth(0x4bbfc3));
}
pub(super) fn foosball(m: &mut Model) {
    m.block(
        vec3(0., 0.56, 0.),
        vec3(1.35, 0.18, 0.86),
        0.08,
        Wood(if m.aero { 0x63aaa1 } else { 0x956743 }),
    );
    m.block(
        vec3(0., 0.67, 0.),
        vec3(1.18, 0.045, 0.7),
        0.02,
        Cloth(0x6caa79),
    );
    for x in [-0.48, 0.48] {
        for z in [-0.3, 0.3] {
            m.rod(vec3(x, 0.48, z), vec3(x, 0.06, z), 0.055, Wood(0x684b38));
        }
    }
    for x in [-0.42, -0.14, 0.14, 0.42] {
        m.rod(vec3(x, 0.78, -0.57), vec3(x, 0.78, 0.57), 0.025, Chrome);
        for z in [-0.2, 0., 0.2] {
            m.orb(
                vec3(x, 0.76, z),
                vec3(0.055, 0.14, 0.055),
                Cloth(if x < 0. { 0xe17b64 } else { 0x4e7fa2 }),
            );
        }
    }
    m.orb(vec3(0., 0.72, 0.), Vec3::splat(0.07), Pearl(0xfff4d8));
}
pub(super) fn gazebo(m: &mut Model) {
    let wood = if m.aero {
        Wood(0xa8c9bf)
    } else {
        Wood(0x986745)
    };
    for x in [-0.9, 0.9] {
        for z in [-0.9, 0.9] {
            m.rod(vec3(x, 0.06, z), vec3(x, 1.92, z), 0.085, wood);
            m.block(vec3(x, 0.07, z), vec3(0.2, 0.12, 0.2), 0.04, Wood(0x80583d));
        }
    }
    m.block(vec3(0., 1.87, 0.), vec3(2.12, 0.16, 2.12), 0.07, wood);
    for x in [-0.75, 0., 0.75] {
        m.block(
            vec3(x, 1.99, 0.),
            vec3(0.13, 0.11, 1.85),
            0.04,
            Wood(0x80583d),
        );
    }
    m.block(
        vec3(0., 2.06, 0.),
        vec3(0.22, 0.1, 2.0),
        0.04,
        Wood(0x80583d),
    );
    m.block(
        vec3(0., 0.52, 0.72),
        vec3(1.52, 0.12, 0.34),
        0.05,
        Wood(0x80583d),
    );
    for x in [-0.58, 0.58] {
        m.rod(vec3(x, 0.48, 0.58), vec3(x, 0.08, 0.58), 0.055, wood);
    }
    m.block(
        vec3(0., 0.59, 0.7),
        vec3(1.25, 0.035, 0.22),
        0.02,
        Cloth(if m.aero { 0xcce8dc } else { 0xe8c99f }),
    );
}
pub(super) fn bbq_grill(m: &mut Model, state: PropState) {
    let c = if m.aero { 0x536f77 } else { 0x55464a };
    m.drum(vec3(0., 0.78, 0.), 0.78, 0.48, Wood(c));
    m.drum(vec3(0., 1.04, 0.), 0.82, 0.08, Chrome);
    for x in [-0.36, 0.36] {
        m.rod(vec3(x, 0.7, 0.), vec3(x, 0.06, 0.), 0.055, Chrome);
        m.rod(vec3(x, 0.24, -0.33), vec3(x, 0.24, 0.33), 0.04, Chrome);
    }
    m.block(vec3(0., 1.34, -0.08), vec3(0.84, 0.1, 0.58), 0.06, Wood(c))
        .rotate_x(-0.18);
    m.rod(
        vec3(-0.3, 1.25, -0.28),
        vec3(-0.3, 1.1, -0.22),
        0.025,
        Chrome,
    );
    for x in [-0.22, 0., 0.22] {
        m.orb(
            vec3(x, 1.12, 0.06),
            vec3(0.09, 0.04, 0.16),
            Cloth(if state.off { 0x976d50 } else { 0xde8550 }),
        );
    }
}
