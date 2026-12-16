// Furniture models in the decor group.
use super::*;

pub(super) fn vase(m: &mut Model) {
    m.drum(
        Vec3::Y * 0.16,
        0.56,
        0.28,
        Glaze(if m.aero { 0x61b8b5 } else { 0xe79775 }),
    );
    m.taper(
        vec3(0., 0.48, 0.),
        0.52,
        0.25,
        0.42,
        Glaze(if m.aero { 0x72c6c0 } else { 0xf2c08c }),
    );
    m.drum(vec3(0., 0.7, 0.), 0.28, 0.035, Glaze(WHITE));
    for i in 0usize..5 {
        let a = i as f32 * TAU / 5.;
        let end = vec3(a.cos() * 0.28, 1.13 + (i % 2) as f32 * 0.08, a.sin() * 0.28);
        m.rod(vec3(0., 0.72, 0.), end, 0.024, GREEN);
        m.orb(
            end,
            vec3(0.14, 0.1, 0.12),
            Cloth([0xe87577, 0xffc86c, 0xa989cf, 0x75bb97, 0xf0a2b0][i]),
        );
        m.orb(end + Vec3::Y * 0.02, Vec3::splat(0.035), Brass);
    }
}

pub(super) fn photo_frame(m: &mut Model) {
    m.block(
        vec3(0., 0.48, 0.),
        vec3(0.8, 0.96, 0.1),
        0.06,
        if m.aero { Chrome } else { Brass },
    );
    m.block(
        vec3(0., 0.49, 0.06),
        vec3(0.66, 0.8, 0.025),
        0.025,
        Cloth(0xeee2c9),
    );
    m.block(
        vec3(0., 0.58, 0.078),
        vec3(0.54, 0.48, 0.012),
        0.01,
        if m.aero { 0x82cbd2 } else { 0xe7ad87 },
    );
    m.orb(vec3(0.12, 0.57, 0.09), Vec3::splat(0.11), Glaze(0xffd67a));
    m.block(
        vec3(0., 0.28, 0.09),
        vec3(0.53, 0.1, 0.018),
        0.025,
        Cloth(0x72a27b),
    );
    m.block(vec3(0., 0.04, -0.16), vec3(0.68, 0.07, 0.4), 0.025, OAK);
    m.rod(vec3(0., 0.23, -0.16), vec3(0., 0.48, -0.03), 0.035, Brass);
}

pub(super) fn sculpture(m: &mut Model) {
    m.block(
        vec3(0., 0.08, 0.),
        vec3(0.88, 0.16, 0.72),
        0.07,
        if m.aero { Pearl(0x75bfc0) } else { Brass },
    );
    m.block(
        vec3(0., 0.2, 0.),
        vec3(0.7, 0.1, 0.54),
        0.04,
        if m.aero { Pearl(0xc4ebe4) } else { WALNUT },
    );
    m.orb(
        vec3(0., 0.65, 0.),
        vec3(0.52, 0.47, 0.4),
        Glaze(if m.aero { 0xffd77b } else { 0xe4aa69 }),
    );
    m.orb(
        vec3(0., 0.98, 0.02),
        vec3(0.39, 0.35, 0.37),
        Glaze(0xf1c07e),
    );
    for x in [-0.23, 0.23] {
        m.orb(vec3(x, 1.23, 0.02), vec3(0.14, 0.18, 0.13), Glaze(0xe99479));
    }
    m.orb(
        vec3(0., 0.92, 0.32),
        vec3(0.18, 0.12, 0.09),
        Glaze(0xf0958c),
    );
    for x in [-0.12, 0.12] {
        m.orb(vec3(x, 1.02, 0.31), Vec3::splat(0.025), DARK);
    }
}

pub(super) fn book_stack(m: &mut Model) {
    for i in 0usize..5 {
        let y = 0.11 + i as f32 * 0.15;
        let lean = if i.is_multiple_of(2) { 0.04 } else { -0.035 };
        m.block(
            vec3(lean, y, 0.),
            vec3(0.82 - i as f32 * 0.05, 0.14, 0.57),
            0.025,
            Cloth([0xd47058, 0x4e8491, 0xe6b659, 0x6a9e74, 0x9878a7][i]),
        );
        m.block(
            vec3(lean, y, 0.293),
            vec3(0.55, 0.018, 0.01),
            0.005,
            Pearl(0xf7e5c7),
        );
    }
    m.orb(vec3(0.12, 0.92, 0.), Vec3::splat(0.14), Glaze(0xe5a374));
}

pub(super) fn wall_shelf(m: &mut Model) {
    m.block(
        vec3(0., 1.58, 0.26),
        vec3(1.45, 0.12, 0.56),
        0.035,
        if m.aero { Pearl(0xd6efeb) } else { OAK },
    );
    for x in [-0.62, 0.62] {
        m.block(vec3(x, 1.3, 0.08), vec3(0.09, 0.56, 0.13), 0.025, Brass);
    }
    for x in [-0.42, -0.12, 0.18] {
        m.block(
            vec3(x, 1.78, 0.28),
            vec3(0.22, 0.31, 0.2),
            0.025,
            Cloth(if x < 0. { 0x4a8890 } else { 0xd9846b }),
        );
        m.block(
            vec3(x, 1.72, 0.39),
            vec3(0.16, 0.025, 0.01),
            0.006,
            Pearl(0xf8ebce),
        );
    }
    m.taper(vec3(0.49, 1.76, 0.28), 0.22, 0.28, 0.32, Glaze(0x8ebc7c));
    m.plant(vec3(0.49, 1.91, 0.28), 0.28, true);
}

pub(super) fn terrarium(m: &mut Model) {
    m.block(
        vec3(0., 0.46, 0.),
        vec3(1.0, 0.08, 0.72),
        0.06,
        if m.aero { Chrome } else { WALNUT },
    );
    m.block(
        vec3(0., 0.82, 0.),
        vec3(0.9, 0.66, 0.62),
        0.11,
        Glass(0xaee7df, 64),
    );
    m.block(
        vec3(0., 0.57, 0.),
        vec3(0.78, 0.08, 0.49),
        0.025,
        Cloth(0x876542),
    );
    for x in [-0.25, 0., 0.25] {
        m.plant(
            vec3(x, 0.61, if x == 0. { 0.03 } else { -0.05 }),
            if x == 0. { 0.4 } else { 0.28 },
            true,
        );
    }
    m.orb(vec3(0.3, 0.62, 0.1), Vec3::splat(0.1), Pearl(0xe1c59c));
    m.orb(vec3(-0.3, 0.62, 0.08), Vec3::splat(0.08), Pearl(0x8295aa));
}
