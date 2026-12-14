// Furniture models in the ceiling group.
use super::*;

pub(super) fn ceiling_lamp(m: &mut Model, state: PropState, _mood: Mood) {
    let frame = if state.off {
        Matte(0x444750)
    } else {
        Pearl(if m.aero { 0xffe8bd } else { 0xffcf8d })
    };
    m.rod(
        vec3(0., 0., 0.),
        vec3(0., -0.45, 0.),
        0.08,
        if m.aero { Chrome } else { Brass },
    );
    // Leave the centre open so the emissive diffuser remains visible from
    // the overhead/isometric camera instead of hiding behind its casing.
    m.block(vec3(0., -0.51, -0.32), vec3(1.12, 0.11, 0.12), 0.11, frame);
    m.block(vec3(0., -0.51, 0.32), vec3(1.12, 0.11, 0.12), 0.08, frame);
    for x in [-0.5, 0.5] {
        m.block(vec3(x, -0.51, 0.), vec3(0.12, 0.11, 0.52), 0.07, frame);
    }
    m.block(
        vec3(0., -0.55, 0.),
        vec3(0.82, 0.035, 0.48),
        0.075,
        if state.off {
            Matte(0x494b52)
        } else {
            Glow(0xffd77b, 2)
        },
    );
    if !state.off {
        m.light(vec3(0., -0.64, 0.), 620.);
    }
}

pub(super) fn chandelier(m: &mut Model, state: PropState, _mood: Mood) {
    let metal = if m.aero { Chrome } else { Brass };
    m.rod(vec3(0., 0., 0.), vec3(0., -0.56, 0.), 0.07, metal);
    m.rod(vec3(-0.72, -0.66, 0.), vec3(0.72, -0.66, 0.), 0.045, metal);
    for x in [-0.65, -0.32, 0., 0.32, 0.65] {
        m.rod(vec3(x, -0.66, 0.), vec3(x, -0.91, 0.), 0.035, metal);
        m.orb(
            vec3(x, -0.99, 0.),
            Vec3::splat(0.15),
            if state.off {
                Pearl(0x87775e)
            } else {
                Glow(0xffcf6e, 2)
            },
        );
        if !state.off {
            m.light(vec3(x, -1.05, 0.), 180.);
        }
    }
    m.orb(vec3(0., -0.62, 0.), Vec3::splat(0.19), metal);
}

pub(super) fn pendant_lamp(m: &mut Model, state: PropState, _mood: Mood) {
    let metal = if m.aero { Chrome } else { Brass };
    m.rod(vec3(0., 0., 0.), vec3(0., -0.92, 0.), 0.035, metal);
    m.taper(
        vec3(0., -1.05, 0.),
        0.89,
        0.23,
        0.42,
        if state.off {
            Cloth(0x9c8d76)
        } else {
            Cloth(if m.aero { 0x8de3df } else { 0xffdc98 })
        },
    );
    m.drum(
        vec3(0., -1.31, 0.),
        0.24,
        0.07,
        if state.off {
            Pearl(0x80745f)
        } else {
            Glow(0xffdfa1, 2)
        },
    );
    if !state.off {
        m.light(vec3(0., -1.36, 0.), 310.);
    }
}

pub(super) fn ceiling_fan(m: &mut Model, state: PropState) {
    let metal = if m.aero { Chrome } else { OAK };
    m.rod(vec3(0., 0., 0.), vec3(0., -0.47, 0.), 0.07, metal);
    let mark = m.mark();
    m.orb(
        vec3(0., -0.57, 0.),
        Vec3::splat(0.16),
        if state.off {
            Pearl(0x958d7b)
        } else {
            Glow(0xffe1a2, 1)
        },
    );
    for i in 0..4 {
        let a = i as f32 * TAU / 4.;
        m.block(
            vec3(a.cos() * 0.55, -0.59, a.sin() * 0.55),
            vec3(0.95, 0.07, 0.2),
            0.06,
            if m.aero { Pearl(0xb7e6e2) } else { HONEY },
        )
        .rotate_y(a);
    }
    if !state.off {
        m.animate_since(mark, Motion::CeilingFan);
        m.light(vec3(0., -0.74, 0.), 260.);
    }
}

pub(super) fn paper_lantern(m: &mut Model, state: PropState, _mood: Mood) {
    m.rod(vec3(0., 0., 0.), vec3(0., -0.43, 0.), 0.035, Brass);
    m.orb(
        vec3(0., -0.86, 0.),
        vec3(0.78, 0.76, 0.72),
        Cloth(if state.off {
            0xa39a8c
        } else if m.aero {
            0xb8f2e9
        } else {
            0xf6b07e
        }),
    );
    for y in [-0.72, -0.86, -1.0] {
        m.hoop(vec3(0., y, 0.), 1.45, if m.aero { Chrome } else { Brass })
            .rotate_x(FRAC_PI_2);
    }
    if !state.off {
        m.light(vec3(0., -0.88, 0.), 300.);
    }
}

pub(super) fn star_projector(m: &mut Model, state: PropState) {
    m.block(
        vec3(0., -0.15, 0.),
        vec3(0.72, 0.42, 0.72),
        0.18,
        if m.aero {
            Pearl(0x315d6c)
        } else {
            Glaze(0x68738d)
        },
    );
    m.orb(
        vec3(0., -0.38, 0.),
        vec3(0.48, 0.25, 0.48),
        if state.off {
            Pearl(0x8b8174)
        } else {
            Display(Pattern::Stars, 2)
        },
    );
    if !state.off {
        m.light(vec3(0., -0.47, 0.), 190.);
    }
    for i in 0..8 {
        let a = i as f32 * TAU / 8.;
        m.orb(
            vec3(a.cos() * 0.34, -0.44, a.sin() * 0.34),
            Vec3::splat(0.025),
            Glow(0xd8f8ff, 1),
        );
    }
}
