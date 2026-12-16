use super::*;
pub(super) fn tent(m: &mut Model) {
    let cloth = if m.aero { 0x8bc9bf } else { 0xd98e70 };
    let frame = Wood(0x80593e);
    for z in [-0.68, 0.68] {
        m.rod(vec3(-0.86, 0.06, z), vec3(0., 1.32, z), 0.055, frame);
        m.rod(vec3(0., 1.32, z), vec3(0.86, 0.06, z), 0.055, frame);
    }
    m.rod(vec3(0., 1.32, -0.68), vec3(0., 1.32, 0.68), 0.045, frame);
    // Long local X axes run from the ridge to each eave, pitched in the XY section.
    let pitch = 0.993;
    let slope = 1.575;
    m.block(
        vec3(-0.43, 0.69, 0.),
        vec3(slope, 0.045, 1.36),
        0.025,
        Cloth(cloth),
    )
    .rotate_z(pitch);
    m.block(
        vec3(0.43, 0.69, 0.),
        vec3(slope, 0.045, 1.36),
        0.025,
        Cloth(if m.aero { 0xd4e9d8 } else { 0xf0cc9e }),
    )
    .rotate_z(-pitch);
    // Two short slanted entry strips tuck beneath the roof and leave a wide door.
    for x in [-0.68, 0.68] {
        m.block(
            vec3(x, 0.34, 0.62),
            vec3(0.34, 0.045, 0.05),
            0.015,
            Cloth(cloth),
        )
        .rotate_z(if x < 0. { pitch } else { -pitch });
        m.block(
            vec3(x, 0.47, 0.62),
            vec3(0.28, 0.04, 0.045),
            0.015,
            Cloth(if m.aero { 0xd4e9d8 } else { 0xf0cc9e }),
        )
        .rotate_z(if x < 0. { pitch } else { -pitch });
    }
    m.block(
        vec3(0., 0.07, 0.),
        vec3(1.7, 0.08, 1.38),
        0.035,
        Cloth(0x806349),
    );
    m.block(
        vec3(0., 0.13, -0.08),
        vec3(1.22, 0.035, 0.98),
        0.06,
        Cloth(0xe8dfca),
    );
    m.pillow(
        vec3(0., 0.2, -0.45),
        0.3,
        if m.aero { 0xeaf8ef } else { 0xf4d8af },
        0.,
    );
}
pub(super) fn yoga_mat(m: &mut Model) {
    let c = if m.aero { 0x72bdb4 } else { 0xc9866f };
    m.block(vec3(0., 0.035, 0.), vec3(0.74, 0.07, 1.38), 0.07, Cloth(c));
    m.block(
        vec3(0., 0.076, 0.),
        vec3(0.62, 0.018, 1.24),
        0.055,
        Cloth(if m.aero { 0x9fd7ca } else { 0xe0ab89 }),
    );
    for x in [-0.24, 0.24] {
        for z in [-0.48, 0.48] {
            m.orb(vec3(x, 0.09, z), Vec3::splat(0.035), Pearl(0xf4e7ca));
        }
    }
    m.rod(
        vec3(-0.34, 0.11, 0.),
        vec3(0.34, 0.11, 0.),
        0.012,
        Cloth(0xf2dfb8),
    );
}
