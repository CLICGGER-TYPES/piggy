// Furniture models in the leisure group.
use super::*;

pub(super) fn hammock(m: &mut Model, state: PropState) {
    let trim = if m.aero { Chrome } else { OAK };
    for x in [-0.88, 0.88] {
        m.rod(vec3(x, 0.08, 0.), vec3(x * 0.72, 1.68, 0.), 0.1, trim);
        m.rod(
            vec3(x * 0.72, 0.9, -0.35),
            vec3(x * 0.72, 0.9, 0.35),
            0.045,
            trim,
        );
    }
    let sag = if state.triggered.is_some() {
        0.43
    } else {
        0.28
    };
    m.block(
        vec3(0., 0.93 - sag, 0.),
        vec3(1.58, 0.1, 0.72),
        0.2,
        Cloth(if m.aero { 0x76c9c1 } else { 0xe49b78 }),
    );
    for x in [-0.72, 0.72] {
        m.rod(
            vec3(x, 0.93 - sag, -0.38),
            vec3(x * 1.2, 0.93, -0.03),
            0.025,
            Brass,
        );
        m.rod(
            vec3(x, 0.93 - sag, 0.38),
            vec3(x * 1.2, 0.93, 0.03),
            0.025,
            Brass,
        );
    }
}

pub(super) fn telescope(m: &mut Model) {
    let trim = if m.aero { Chrome } else { Brass };
    m.rod(vec3(-0.46, 0.06, -0.35), vec3(0., 0.75, 0.), 0.06, trim);
    m.rod(vec3(0.46, 0.06, -0.35), vec3(0., 0.75, 0.), 0.06, trim);
    m.rod(vec3(0., 0.06, 0.47), vec3(0., 0.75, 0.), 0.06, trim);
    m.rod(
        vec3(0., 1.24, -0.48),
        vec3(0., 0.96, 0.48),
        0.18,
        if m.aero {
            Pearl(0x86c3c7)
        } else {
            Lacquer(0x475d75)
        },
    );
    m.drum(vec3(0., 1.24, -0.48), 0.26, 0.12, trim)
        .rotate_x(FRAC_PI_2);
    m.drum(vec3(0., 0.96, 0.48), 0.24, 0.11, Chrome)
        .rotate_x(FRAC_PI_2);
    m.rod(
        vec3(-0.25, 0.77, -0.01),
        vec3(0.25, 0.77, -0.01),
        0.045,
        trim,
    );
}

pub(super) fn exercise_bike(m: &mut Model, state: PropState) {
    let trim = if m.aero { Chrome } else { WALNUT };
    m.hoop(vec3(-0.4, 0.41, 0.), 0.82, trim);
    let mark = m.mark();
    m.hoop(vec3(0.48, 0.41, 0.), 0.82, trim);
    m.rod(vec3(-0.4, 0.41, 0.), vec3(0.48, 0.41, 0.), 0.07, trim);
    m.rod(vec3(-0.4, 0.41, 0.), vec3(0., 0.92, 0.), 0.065, trim);
    m.rod(vec3(0.48, 0.41, 0.), vec3(0., 0.92, 0.), 0.065, trim);
    m.rod(vec3(0., 0.92, 0.), vec3(0.28, 1.35, 0.), 0.055, trim);
    m.rod(vec3(0.28, 1.35, 0.), vec3(0.58, 1.35, 0.), 0.05, trim);
    m.block(
        vec3(-0.03, 0.98, 0.),
        vec3(0.44, 0.08, 0.26),
        0.045,
        Cloth(0x474d59),
    );
    m.rod(vec3(-0.01, 0.95, 0.), vec3(-0.15, 1.33, 0.), 0.06, trim);
    m.block(
        vec3(-0.28, 1.37, 0.),
        vec3(0.54, 0.07, 0.23),
        0.06,
        Cloth(0x393f4a),
    );
    if state.triggered.is_some() {
        m.animate_since(mark, Motion::Pedal);
    }
}

pub(super) fn picnic_basket(m: &mut Model) {
    m.block(
        vec3(0., 0.38, 0.),
        vec3(0.96, 0.62, 0.73),
        0.11,
        Cloth(if m.aero { 0x85bbaa } else { 0xb87b4d }),
    );
    for i in 0..8 {
        let x = -0.4 + i as f32 * 0.115;
        m.block(
            vec3(x, 0.39, 0.39),
            vec3(0.045, 0.53, 0.025),
            0.018,
            if i % 2 == 0 { HONEY } else { OAK },
        );
    }
    m.rod(vec3(-0.38, 0.66, 0.), vec3(-0.27, 1.05, 0.), 0.045, OAK);
    m.rod(vec3(0.38, 0.66, 0.), vec3(0.27, 1.05, 0.), 0.045, OAK);
    m.rod(vec3(-0.27, 1.05, 0.), vec3(0.27, 1.05, 0.), 0.045, OAK);
    m.block(
        vec3(0., 0.73, 0.03),
        vec3(1.0, 0.12, 0.77),
        0.1,
        Cloth(0xdfb47a),
    );
    m.orb(
        vec3(-0.21, 0.85, 0.02),
        vec3(0.18, 0.08, 0.14),
        Cloth(0xd96a59),
    );
    m.orb(
        vec3(0.19, 0.85, 0.02),
        vec3(0.18, 0.08, 0.14),
        Cloth(0xf0d489),
    );
}

pub(super) fn beanbag(m: &mut Model) {
    m.orb(
        vec3(0., 0.51, 0.),
        vec3(1.32, 0.93, 1.15),
        Cloth(if m.aero { 0x4db9b8 } else { 0xcf816b }),
    );
    m.orb(
        vec3(0., 0.86, -0.21),
        vec3(1.03, 0.75, 0.93),
        Cloth(if m.aero { 0x73d1c9 } else { 0xe6a17d }),
    );
    m.rod(
        vec3(-0.72, 0.29, 0.),
        vec3(-0.55, 0.43, 0.12),
        0.016,
        Cloth(WHITE),
    );
    m.rod(
        vec3(0.72, 0.29, 0.),
        vec3(0.55, 0.43, 0.12),
        0.016,
        Cloth(WHITE),
    );
    m.orb(
        vec3(0., 0.73, 0.57),
        vec3(0.44, 0.21, 0.05),
        Cloth(0xffd382),
    );
}

pub(super) fn swing(m: &mut Model, state: PropState) {
    let trim = if m.aero { Chrome } else { OAK };
    for x in [-0.76, 0.76] {
        m.rod(
            vec3(x, 0.05, -0.35),
            vec3(x * 0.78, 2.24, -0.35),
            0.085,
            trim,
        );
        m.rod(vec3(x, 0.05, 0.35), vec3(x * 0.78, 2.24, 0.35), 0.085, trim);
        m.rod(
            vec3(x * 0.78, 2.24, -0.35),
            vec3(x * 0.78, 2.24, 0.35),
            0.07,
            trim,
        );
    }
    for x in [-0.38, 0.38] {
        m.rod(vec3(x, 2.2, 0.), vec3(x, 1.2, 0.), 0.025, Brass);
    }
    let mark = m.mark();
    m.block(
        vec3(0., 1.16, 0.),
        vec3(0.95, 0.12, 0.58),
        0.09,
        Cloth(if m.aero { 0x77c9c5 } else { 0xe29774 }),
    );
    m.block(
        vec3(0., 1.35, -0.22),
        vec3(0.93, 0.51, 0.12),
        0.09,
        Cloth(if m.aero { 0x5caea9 } else { 0xc77a61 }),
    );
    if state.triggered.is_some() {
        m.animate_since(mark, Motion::Swing);
    }
}
