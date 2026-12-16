use super::*;
pub(super) fn bonsai(m: &mut Model) {
    m.drum(
        vec3(0., 0.14, 0.),
        0.62,
        0.24,
        Wood(if m.aero { 0xd5e4da } else { 0xb87955 }),
    );
    m.drum(vec3(0., 0.28, 0.), 0.48, 0.06, Cloth(0x80604a));
    m.rod(vec3(0., 0.32, 0.), vec3(0., 1.12, 0.), 0.08, Wood(0x74533d));
    for (x, y, z) in [(-0.25, 0.78, 0.), (0.24, 0.9, 0.02), (-0.03, 1.13, 0.)] {
        m.rod(
            vec3(0., 0.62, 0.),
            vec3(x, y - 0.12, z),
            0.08,
            Wood(0x74533d),
        );
    }
    for (p, s) in [
        (vec3(0., 0.68, 0.), vec3(0.5, 0.22, 0.35)),
        (vec3(-0.25, 0.92, 0.), vec3(0.35, 0.21, 0.31)),
        (vec3(0.24, 1.05, 0.02), vec3(0.34, 0.2, 0.3)),
        (vec3(-0.03, 1.29, 0.), vec3(0.28, 0.2, 0.26)),
    ] {
        m.orb(p, s, Cloth(if m.aero { 0x6da88e } else { 0x4f8060 }));
    }
    for x in [-0.1, 0.12] {
        m.orb(vec3(x, 1.35, 0.12), Vec3::splat(0.035), Cloth(0x88ba77));
    }
}
pub(super) fn cherry_tree(m: &mut Model) {
    m.drum(
        vec3(0., 0.12, 0.),
        0.82,
        0.22,
        Wood(if m.aero { 0xe3eee6 } else { 0xb47a54 }),
    );
    m.drum(vec3(0., 0.25, 0.), 0.66, 0.08, Cloth(0x725740));
    m.rod(vec3(0., 0.28, 0.), vec3(0., 1.5, 0.), 0.13, Wood(0x846043));
    let branches: [(f32, f32, f32); 11] = [
        (-0.55, 1.42, -0.08),
        (-0.39, 1.62, 0.12),
        (-0.2, 1.38, 0.22),
        (-0.1, 1.78, -0.12),
        (0.12, 1.92, 0.06),
        (0.34, 1.75, 0.16),
        (0.54, 1.53, -0.06),
        (0.28, 1.42, -0.2),
        (-0.42, 1.85, -0.1),
        (0.5, 1.83, -0.14),
        (-0.58, 1.62, 0.18),
    ];
    for (x, y, z) in branches {
        let end_y: f32 = (y - 0.15).max(1.02);
        m.rod(vec3(0., 1.08, 0.), vec3(x, end_y, z), 0.09, Wood(0xa07654));
    }
    // Dense overlapping flower clusters give the canopy a full, rounded silhouette.
    let blossom = Cloth(if m.aero { 0xe7b7c6 } else { 0xf2a0ad });
    for (x, y, z, s) in [
        (-0.55, 1.42, -0.08, 0.5),
        (-0.39, 1.62, 0.12, 0.54),
        (-0.2, 1.38, 0.22, 0.5),
        (-0.1, 1.78, -0.12, 0.54),
        (0.12, 1.92, 0.06, 0.56),
        (0.34, 1.75, 0.16, 0.53),
        (0.54, 1.53, -0.06, 0.5),
        (0.28, 1.42, -0.2, 0.48),
        (-0.42, 1.85, -0.1, 0.49),
        (0.0, 1.56, 0.0, 0.58),
        (0.5, 1.83, -0.14, 0.48),
        (-0.58, 1.62, 0.18, 0.47),
    ] {
        m.orb(vec3(x, y, z), vec3(s, s * 0.72, s * 0.78), blossom);
    }
    for (x, y, z) in [(-0.34, 1.5, 0.3), (0.27, 1.8, 0.3), (0.02, 2.02, 0.2)] {
        m.orb(vec3(x, y, z), Vec3::splat(0.045), Cloth(0xffe4a5));
    }
}
pub(super) fn star_rug(m: &mut Model) {
    let base = Cloth(if m.aero { 0x80bfc0 } else { 0xb48c9d });
    let inset = Cloth(if m.aero { 0x9ad4cf } else { 0xd8b5a2 });
    m.orb(vec3(0., 0.055, 0.), vec3(2.25, 0.025, 2.05), base);
    m.orb(vec3(0., 0.075, 0.), vec3(1.9, 0.018, 1.72), inset);
    // Five broad rays and a raised center read as a star from above.
    for i in 0..5 {
        let a = i as f32 * TAU / 5.;
        let p = vec3(a.cos() * 0.38, 0.1, a.sin() * 0.38);
        m.block(p, vec3(0.68, 0.025, 0.2), 0.055, Cloth(0xffe5a1))
            .rotate_y(-a);
    }
    m.orb(vec3(0., 0.115, 0.), vec3(0.34, 0.025, 0.3), Cloth(0xffe5a1));
    // Crescent moon: two overlapping flattened discs create a visible cutout.
    m.orb(
        vec3(-0.53, 0.105, 0.38),
        vec3(0.18, 0.025, 0.18),
        Cloth(0xffe5a1),
    );
    m.orb(vec3(-0.46, 0.12, 0.42), vec3(0.16, 0.03, 0.17), inset);
    for (x, z) in [(-0.55, -0.42), (0.55, -0.42), (0.55, 0.42)] {
        m.orb(vec3(x, 0.105, z), Vec3::splat(0.055), Cloth(0xfff2c0));
    }
}
