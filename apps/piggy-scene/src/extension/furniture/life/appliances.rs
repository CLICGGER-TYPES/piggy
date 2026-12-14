// Furniture models in the appliances group.
use super::*;

pub(super) fn washer(m: &mut Model, state: PropState) {
    m.block(
        vec3(0., 0.69, 0.),
        vec3(1.12, 1.32, 1.0),
        0.1,
        if m.aero {
            Pearl(0xe6f8f4)
        } else {
            Pearl(0xfff0d9)
        },
    );
    m.block(vec3(0., 1.35, 0.02), vec3(1.0, 0.12, 0.86), 0.06, Chrome);
    m.drum(
        vec3(0., 0.63, 0.52),
        0.72,
        0.08,
        if m.aero { Pearl(0x90d7d8) } else { Chrome },
    )
    .rotate_x(FRAC_PI_2);
    let mark = m.mark();
    m.drum(
        vec3(0., 0.63, 0.575),
        0.52,
        0.035,
        if state.off {
            Matte(DARK)
        } else {
            Glass(0x71c5d0, 105)
        },
    )
    .rotate_x(FRAC_PI_2);
    for x in [-0.36, 0.36] {
        m.orb(
            vec3(x, 1.37, 0.49),
            Vec3::splat(0.06),
            if state.off { Brass } else { Glow(0x71e4c8, 1) },
        );
    }
    for x in [-0.18, 0.18] {
        m.block(
            vec3(x, 0.92, 0.57),
            vec3(0.12, 0.025, 0.02),
            0.008,
            Pearl(0xf7ffff),
        );
    }
    if !state.off {
        m.animate_since(mark, Motion::WashCycle);
    }
}

pub(super) fn air_conditioner(m: &mut Model, state: PropState) {
    m.block(
        vec3(0., 2.2, 0.),
        vec3(1.38, 0.47, 0.47),
        0.13,
        if m.aero {
            Pearl(0xe7ffff)
        } else {
            Pearl(0xfff0dd)
        },
    );
    m.block(vec3(0., 2.01, 0.25), vec3(1.05, 0.06, 0.04), 0.025, Chrome);
    for i in 0..10 {
        let x = -0.43 + i as f32 * 0.095;
        m.rod(
            vec3(x, 2.03, 0.27),
            vec3(x, 1.94, 0.28),
            0.014,
            if m.aero { 0x72bec5 } else { 0xb9b2a2 },
        );
    }
    m.orb(
        vec3(0.48, 2.27, 0.26),
        Vec3::splat(0.04),
        if state.off {
            Matte(DARK)
        } else {
            Glow(0x79e0c1, 1)
        },
    );
    if !state.off {
        let mark = m.mark();
        m.glimmer(vec3(0., 1.78, 0.12));
        m.animate_since(mark, Motion::Airflow);
    }
}

pub(super) fn heater(m: &mut Model, state: PropState) {
    m.block(
        vec3(0., 0.69, 0.),
        vec3(0.9, 1.32, 0.36),
        0.16,
        if m.aero { Pearl(0xe3f9f4) } else { OAK },
    );
    for i in 0..7 {
        let y = 0.18 + i as f32 * 0.17;
        m.block(
            vec3(0., y, 0.2),
            vec3(0.68, 0.055, 0.03),
            0.025,
            if state.off {
                Pearl(0xd1c8b7)
            } else {
                Glow(0xffbd68, 1)
            },
        );
    }
    m.rod(
        vec3(-0.22, 1.38, 0.17),
        vec3(0.22, 1.38, 0.17),
        0.025,
        Brass,
    );
    if !state.off {
        m.light(vec3(0., 0.76, 0.18), 170.);
    }
}

pub(super) fn humidifier(m: &mut Model, state: PropState) {
    m.taper(
        vec3(0., 0.34, 0.),
        0.77,
        0.55,
        0.66,
        if m.aero {
            Pearl(0xe2ffff)
        } else {
            Glaze(0xf2e1c8)
        },
    );
    m.drum(vec3(0., 0.68, 0.), 0.58, 0.08, Chrome);
    m.taper(vec3(0., 0.92, 0.), 0.27, 0.17, 0.5, Glass(0xb8ebea, 95));
    m.orb(
        vec3(0., 1.16, 0.),
        Vec3::splat(0.09),
        if state.off {
            Pearl(0xa6a69d)
        } else {
            Glow(0x78dcd7, 1)
        },
    );
    if !state.off {
        let mark = m.mark();
        for i in 0..5 {
            m.orb(
                vec3((i as f32 - 2.) * 0.06, 1.38 + i as f32 * 0.12, 0.),
                Vec3::splat(0.1 - i as f32 * 0.012),
                Glass(0xe2ffff, 80),
            );
        }
        m.animate_since(mark, Motion::Steam);
    }
}

pub(super) fn vacuum_robot(m: &mut Model, state: PropState) {
    m.drum(
        Vec3::Y * 0.16,
        0.82,
        0.27,
        if m.aero {
            Pearl(0x7cbfc0)
        } else {
            Pearl(0xf0d9b5)
        },
    );
    m.drum(
        Vec3::Y * 0.3,
        0.68,
        0.035,
        if state.off {
            Pearl(0xbab4a9)
        } else {
            Glow(0x71d8c0, 1)
        },
    );
    m.drum(vec3(0., 0.33, 0.01), 0.44, 0.025, Chrome);
    m.orb(vec3(0.25, 0.31, 0.12), Vec3::splat(0.045), DARK);
    for x in [-0.46, 0.46] {
        m.rod(vec3(x, 0.1, 0.), vec3(x * 1.1, 0.08, 0.25), 0.025, Brass);
    }
    if !state.off {
        let mark = m.mark();
        m.animate_since(mark, Motion::Vacuum);
    }
}

pub(super) fn toaster(m: &mut Model, state: PropState) {
    m.block(
        vec3(0., 0.49, 0.),
        vec3(0.94, 0.67, 0.72),
        0.15,
        if m.aero { Chrome } else { Pearl(0xffefdb) },
    );
    m.block(vec3(-0.2, 0.86, 0.), vec3(0.12, 0.04, 0.44), 0.02, DARK);
    m.block(vec3(0.2, 0.86, 0.), vec3(0.12, 0.04, 0.44), 0.02, DARK);
    m.rod(vec3(0.45, 0.58, 0.1), vec3(0.58, 0.31, 0.1), 0.03, Brass);
    let mark = m.mark();
    m.block(
        vec3(-0.2, 0.93, 0.),
        vec3(0.1, 0.35, 0.31),
        0.04,
        Cloth(0xd9955f),
    );
    m.block(
        vec3(0.2, 0.93, 0.),
        vec3(0.1, 0.35, 0.31),
        0.04,
        Cloth(0xe5ad6d),
    );
    if !state.off {
        m.animate_since(mark, Motion::Toast);
    }
}
