// Furniture models in the toys group.
use super::*;

pub(super) fn train_set(m: &mut Model, state: PropState) {
    m.drum(vec3(0., 0.12, 0.), 1.48, 0.12, Wood(0x8fb7a1));
    for i in 0..16 {
        let a = i as f32 * TAU / 16.;
        m.block(
            vec3(a.cos() * 0.65, 0.2, a.sin() * 0.65),
            vec3(0.19, 0.04, 0.06),
            0.018,
            Brass,
        )
        .rotate_y(a);
    }
    for i in 0..3 {
        let x = -0.42 + i as f32 * 0.42;
        let mark = m.mark();
        m.block(
            vec3(x, 0.36, 0.),
            vec3(0.35, 0.27, 0.25),
            0.07,
            Cloth([0xd46f5b, 0x4d93a1, 0xe3b759][i]),
        );
        m.orb(vec3(x - 0.1, 0.23, 0.14), Vec3::splat(0.075), DARK);
        m.orb(vec3(x + 0.1, 0.23, 0.14), Vec3::splat(0.075), DARK);
        if state.triggered.is_some() {
            m.animate_since(mark, Motion::TrainCar(i));
        }
    }
    m.taper(vec3(-0.48, 0.58, 0.), 0.2, 0.15, 0.23, Brass);
}

pub(super) fn building_blocks(m: &mut Model, state: PropState) {
    let colors = [0xde755b, 0x5b9ab0, 0xe7bc58, 0x76a875, 0x9a7bb4];
    let mark = m.mark();
    for (i, (x, z, sx, sz, h)) in [
        (-0.3, 0., 0.55, 0.58, 0.36),
        (0.3, 0., 0.55, 0.58, 0.36),
        (0., 0., 0.55, 0.58, 0.35),
        (-0.3, 0., 0.55, 0.58, 0.35),
        (0., 0., 0.65, 0.58, 0.32),
    ]
    .into_iter()
    .enumerate()
    {
        let y = match i {
            0 | 1 => 0.2,
            2 | 3 => 0.56,
            _ => 0.91,
        };
        m.block(vec3(x, y, z), vec3(sx, h, sz), 0.035, Cloth(colors[i]));
        m.block(
            vec3(x, y + h * 0.49, 0.29),
            vec3(0.12, 0.08, 0.04),
            0.025,
            Brass,
        );
    }
    m.block(vec3(0., 0.1, 0.), vec3(1.27, 0.12, 0.79), 0.04, OAK);
    if state.triggered.is_some() {
        m.animate_since(mark, Motion::ClickPulse);
    }
}

pub(super) fn toy_box(m: &mut Model, state: PropState) {
    m.block(
        vec3(0., 0.34, 0.),
        vec3(1.05, 0.64, 0.82),
        0.12,
        Cloth(if m.aero { 0x5fb3b9 } else { 0xe47e68 }),
    );
    let lid = m.mark();
    m.block(
        vec3(0., 0.69, 0.),
        vec3(1.1, 0.12, 0.88),
        0.09,
        if m.aero { Pearl(0xd5f5ee) } else { HONEY },
    );
    if state.triggered.is_some() {
        m.animate_since(lid, Motion::ToyBoxLid);
    }
    m.block(vec3(0., 0.47, 0.43), vec3(0.58, 0.14, 0.02), 0.025, Brass);
    m.orb(vec3(0., 0.95, 0.), vec3(0.42, 0.19, 0.34), Cloth(0x9b79ae));
    m.orb(vec3(0.26, 1.03, 0.), Vec3::splat(0.12), Cloth(0xeac48a));
    m.block(vec3(0.28, 1.04, 0.), vec3(0.27, 0.05, 0.08), 0.025, DARK);
}

pub(super) fn plush_pig(m: &mut Model, state: PropState) {
    m.block(
        vec3(0., 0.08, 0.),
        vec3(0.9, 0.15, 0.72),
        0.06,
        if m.aero { Pearl(0x75c2c3) } else { OAK },
    );
    let plush = m.mark();
    m.orb(
        vec3(0., 0.63, 0.),
        vec3(0.57, 0.52, 0.47),
        Cloth(if m.aero { 0xe9c9a5 } else { 0xe59b7c }),
    );
    for x in [-0.32, 0.32] {
        m.orb(vec3(x, 1.02, 0.), vec3(0.2, 0.29, 0.17), Cloth(0xe89e80));
    }
    m.orb(vec3(0., 0.53, 0.4), vec3(0.25, 0.18, 0.14), Cloth(0xf19391));
    for x in [-0.09, 0.09] {
        m.orb(vec3(x, 0.56, 0.51), Vec3::splat(0.035), DARK);
    }
    for x in [-0.25, 0.25] {
        m.orb(vec3(x, 0.77, 0.38), Vec3::splat(0.04), DARK);
    }
    m.orb(vec3(0.48, 0.53, -0.1), Vec3::splat(0.07), Cloth(0xe79c7b));
    if state.triggered.is_some() {
        m.animate_since(plush, Motion::ToyBounce);
    }
}

pub(super) fn kite(m: &mut Model, state: PropState) {
    let color = if m.aero { 0x64bed1 } else { 0xe98968 };
    m.rod(vec3(-0.48, 0.48, 0.), vec3(0.48, 1.42, 0.), 0.035, OAK);
    m.rod(vec3(0.48, 0.48, 0.), vec3(-0.48, 1.42, 0.), 0.035, OAK);
    m.block(
        vec3(0., 0.95, 0.),
        vec3(0.74, 0.74, 0.025),
        0.02,
        Cloth(color),
    )
    .rotate_z(FRAC_PI_4);
    m.block(
        vec3(0., 0.95, 0.02),
        vec3(0.08, 1.25, 0.012),
        0.01,
        Cloth(WHITE),
    )
    .rotate_z(FRAC_PI_4);
    for i in 0..4 {
        m.rod(
            vec3(0., 0.49 - i as f32 * 0.1, 0.),
            vec3(0.18 * (i as f32 % 2. - 0.5), 0.22 - i as f32 * 0.19, 0.),
            0.025,
            Cloth([0xffd367, 0x80c9b5, 0xb397cf, 0xe78370][i]),
        );
    }
    let mark = m.mark();
    m.rod(vec3(0., 0.47, 0.), vec3(0.2, 0.06, 0.), 0.015, Brass);
    if state.triggered.is_some() {
        m.animate_since(mark, Motion::KiteTail);
    }
}

pub(super) fn pinwheel(m: &mut Model, state: PropState) {
    let trim = if m.aero { Chrome } else { OAK };
    m.rod(vec3(0., 0.12, 0.), vec3(0., 1.34, 0.), 0.08, trim);
    let mark = m.mark();
    for i in 0..4 {
        let a = i as f32 * TAU / 4.;
        m.block(
            vec3(a.cos() * 0.24, 1.54 + a.sin() * 0.24, 0.),
            vec3(0.42, 0.2, 0.045),
            0.08,
            Cloth([0xf08770, 0xf2ca67, 0x71c5b4, 0x7da3d6][i]),
        )
        .rotate_z(a);
    }
    m.orb(vec3(0., 1.54, 0.07), Vec3::splat(0.09), Brass);
    if state.triggered.is_some() {
        m.animate_since(mark, Motion::Pinwheel);
    }
}
