use super::*;
pub(super) fn sky_mobile(m: &mut Model, state: PropState) {
    let mark = m.mark();
    m.rod(vec3(0., 1.85, 0.), vec3(0., 1.55, 0.), 0.025, Brass);
    m.rod(
        vec3(-0.48, 1.52, 0.),
        vec3(0.48, 1.52, 0.),
        0.025,
        Wood(0x896847),
    );
    for (i, x) in [-0.42, -0.14, 0.16, 0.43].into_iter().enumerate() {
        m.rod(
            vec3(x, 1.52, 0.),
            vec3(x, 1.04 - (i % 2) as f32 * 0.18, 0.),
            0.015,
            Brass,
        );
    }
    for (x, y, c) in [
        (-0.42, 0.95, 0xf0d9b9),
        (-0.14, 0.78, 0x8fc4cf),
        (0.16, 0.95, 0xe2b8bf),
        (0.43, 0.78, 0xf0d9b9),
    ] {
        m.orb(vec3(x, y, 0.), vec3(0.27, 0.16, 0.18), Cloth(c));
        m.orb(
            vec3(x - 0.07, y + 0.06, 0.12),
            Vec3::splat(0.025),
            Pearl(0xfff8e6),
        );
        m.orb(
            vec3(x + 0.08, y + 0.06, 0.12),
            Vec3::splat(0.025),
            Pearl(0xfff8e6),
        );
        m.block(
            vec3(x, y - 0.06, 0.13),
            vec3(0.12, 0.025, 0.04),
            0.015,
            Cloth(0x86aeb0),
        );
    }
    if state.triggered.is_some() {
        m.animate_since(mark, Motion::ClickPulse);
    }
}
pub(super) fn disco_ball(m: &mut Model, state: PropState) {
    m.rod(vec3(0., 1.78, 0.), vec3(0., 1.3, 0.), 0.025, Chrome);
    m.orb(vec3(0., 0.95, 0.), Vec3::splat(0.96), Chrome);
    for y in [0.52, 0.66, 0.8, 0.94, 1.08, 1.22, 1.36] {
        let r = (0.48f32.powi(2) - (y - 0.95) * (y - 0.95)).max(0.).sqrt();
        for i in 0..8 {
            let a = i as f32 * TAU / 8.;
            m.block(
                vec3(a.cos() * r, y, a.sin() * r),
                vec3(0.105, 0.09, 0.035),
                0.012,
                if state.off {
                    Chrome
                } else {
                    Pearl([0x9de5e4, 0xffd37d, 0xec9bd1, 0xa9c9ff][i % 4])
                },
            )
            .rotate_y(a);
        }
    }
}
pub(super) fn snow_globe(m: &mut Model) {
    m.drum(
        vec3(0., 0.24, 0.),
        0.9,
        0.32,
        Wood(if m.aero { 0x9dbeb4 } else { 0xb77e58 }),
    );
    m.orb(
        vec3(0., 0.95, 0.),
        vec3(1.15, 1.1, 1.15),
        Glass(0xc6e7e7, 110),
    );
    m.orb(vec3(0., 0.47, 0.), vec3(0.82, 0.13, 0.82), Cloth(0xf2ead3));
    m.rod(vec3(0., 0.56, 0.), vec3(0., 1.1, 0.), 0.09, Wood(0x805c45));
    m.orb(vec3(0., 1.13, 0.), vec3(0.4, 0.36, 0.4), Cloth(0xe8d18f));
    for (x, y) in [(-0.2, 0.72), (0.19, 0.55), (-0.1, 0.94), (0.25, 0.84)] {
        m.orb(vec3(x, y, 0.12), Vec3::splat(0.025), Pearl(0xffffff));
    }
}
pub(super) fn ship_model(m: &mut Model) {
    m.block(
        vec3(0., 0.42, 0.),
        vec3(1.2, 0.12, 0.42),
        0.04,
        Wood(0x825b40),
    );
    m.block(
        vec3(0., 0.47, 0.),
        vec3(1., 0.13, 0.3),
        0.05,
        Wood(if m.aero { 0xb0cfc4 } else { 0xc19366 }),
    );
    for x in [-0.36, 0., 0.36] {
        m.rod(
            vec3(x, 0.55, 0.),
            vec3(x, 1.35 - (x.abs() * 0.4), 0.),
            0.06,
            Wood(0x805b43),
        );
        let top = 1.35 - (x.abs() * 0.4);
        m.rod(
            vec3(x, top, 0.),
            vec3(x + 0.34, top, 0.),
            0.025,
            Wood(0x805b43),
        );
        m.rod(
            vec3(x, 0.62, 0.),
            vec3(x + 0.34, 0.62, 0.),
            0.025,
            Wood(0x805b43),
        );
        m.block(
            vec3(x + 0.17, 0.98, 0.),
            vec3(0.34, 0.52, 0.035),
            0.03,
            Cloth(if x == 0. { 0xe7dfc7 } else { 0xd7b785 }),
        )
        .rotate_z(if x < 0. { -0.12 } else { 0.12 });
    }
    m.rod(vec3(-0.58, 0.38, 0.), vec3(0.58, 0.38, 0.), 0.035, Brass);
    m.orb(
        vec3(0.58, 0.56, 0.),
        vec3(0.18, 0.12, 0.07),
        Cloth(0xd46c59),
    );
}
pub(super) fn harp(m: &mut Model) {
    let wood = Wood(if m.aero { 0xb5d2c9 } else { 0x9f6f49 });
    m.block(vec3(-0.31, 0.55, 0.02), vec3(0.36, 0.94, 0.18), 0.11, wood);
    m.rod(vec3(-0.42, 0.12, 0.), vec3(-0.28, 1.5, 0.), 0.11, wood);
    m.rod(vec3(-0.28, 1.5, 0.), vec3(0.32, 1.66, 0.), 0.09, wood);
    m.rod(vec3(0.32, 1.66, 0.), vec3(0.44, 0.28, 0.), 0.08, wood);
    m.block(vec3(0., 0.12, 0.), vec3(0.88, 0.15, 0.38), 0.07, wood);
    for i in 0..10 {
        let t = i as f32 / 9.;
        let x = -0.22 + t * 0.55;
        let y = 1.42 - t * 0.95;
        m.rod(vec3(x, 0.28, 0.13), vec3(x + 0.17, y, 0.13), 0.012, Brass);
    }
    m.orb(vec3(-0.32, 0.65, 0.13), vec3(0.12, 0.2, 0.035), Brass);
}
pub(super) fn synthesizer(m: &mut Model, state: PropState) {
    m.block(
        vec3(0., 0.82, 0.),
        vec3(1.38, 0.22, 0.58),
        0.07,
        Wood(if m.aero { 0x536f79 } else { 0x554b54 }),
    );
    for i in 0..12 {
        let x = -0.58 + i as f32 * 0.105;
        m.block(
            vec3(x, 0.96, 0.22),
            vec3(0.09, 0.08, 0.28),
            0.012,
            if i % 7 == 1 || i % 7 == 4 {
                Wood(0x30343c)
            } else {
                Pearl(0xfff6df)
            },
        );
    }
    for x in [-0.48, -0.27, 0.27, 0.48] {
        m.orb(vec3(x, 0.97, -0.16), Vec3::splat(0.065), Brass);
    }
    for x in [-0.42, -0.14, 0.14, 0.42] {
        m.rod(vec3(x, 0.71, -0.22), vec3(x, 0.08, -0.22), 0.04, Chrome);
    }
    if !state.off {
        m.orb(
            vec3(0., 0.98, -0.23),
            vec3(0.12, 0.02, 0.025),
            Cloth(0x62d6c5),
        );
    }
}
