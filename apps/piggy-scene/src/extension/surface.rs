//! Reusable rounded profiles and deterministic sRGB surface maps.
use super::Mood;
use bevy::{
    mesh::Indices,
    prelude::*,
    render::render_resource::{Extent3d, PrimitiveTopology, TextureDimension, TextureFormat},
};
use std::f32::consts::TAU;

pub fn rgb(value: u32) -> Color {
    Color::srgb_u8((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

/// Sample the six faces of a box projected onto a smaller box dilated by
/// a sphere. Duplicate vertices at UV seams retain the same smooth normal.
pub fn bevel(size: Vec3, radius: f32) -> Mesh {
    let half = size * 0.5;
    let r = radius.min(half.min_element() * 0.98);
    let inner = half - Vec3::splat(r);
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    for n in [
        Vec3::Y,
        Vec3::NEG_Y,
        Vec3::X,
        Vec3::NEG_X,
        Vec3::Z,
        Vec3::NEG_Z,
    ] {
        let u = if n.x == 0. { Vec3::X } else { Vec3::Z };
        let v = n.cross(u);
        let a = u.dot(half);
        let b = v.abs().dot(half);
        let steps = |l: f32| [-l, -l + r * 0.42, -l + r, l - r, l - r * 0.42, l];
        let offset = positions.len() as u32;
        for (j, y) in steps(b).into_iter().enumerate() {
            for (i, x) in steps(a).into_iter().enumerate() {
                let p = n * half + u * x + v * y;
                let q = p.clamp(-inner, inner);
                let normal = (p - q).normalize();
                positions.push((q + normal * r).to_array());
                normals.push(normal.to_array());
                uvs.push([0.5 + x / (2. * a), 0.5 - y / (2. * b)]);
                if i < 5 && j < 5 {
                    let k = offset + (j * 6 + i) as u32;
                    indices.extend([k, k + 1, k + 7, k, k + 7, k + 6]);
                }
            }
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(indices))
}

#[derive(Copy, Clone, Hash, PartialEq, Eq)]
pub enum Pattern {
    Horizon(Mood),
    Panorama(Mood),
    Surf,
    Iridescence,
    Reef,
    Aurora,
    Earth,
    Lagoon,
    Oak,
    Fabric,
    Grass,
    Stone,
    Paper,
    River,
    Carpet,
    Runner,
    Checks,
    Shadow,
    Sunbeam,
    Sky,
    Dusk,
    Stars,
    Mist,
    Peach,
    Lavender,
    Mint,
    Ring,
}

fn noise(x: u32, y: u32) -> f32 {
    let a = x.wrapping_mul(3219229) ^ y.wrapping_mul(95127421);
    let b = (a ^ (a >> 15)).wrapping_mul(0x85ebca6b);
    ((b ^ (b >> 13)) & 255) as f32 / 255.
}
fn mix(a: u32, b: u32, f: f32) -> Vec3 {
    let color = |v: u32| vec3((v >> 16) as f32, ((v >> 8) & 255) as f32, (v & 255) as f32);
    color(a).lerp(color(b), f.clamp(0., 1.))
}
pub fn texture(pattern: Pattern) -> Image {
    use Pattern::*;
    let dim = match pattern {
        River | Carpet | Runner | Checks | Grass | Lagoon | Panorama(_) => 1024,
        Shadow | Ring => 128,
        _ => 512,
    };
    let mut pixels = Vec::with_capacity((dim * dim * 4) as usize);
    for j in 0..dim {
        for i in 0..dim {
            let x = i as f32 / dim as f32;
            let y = j as f32 / dim as f32;
            let p = vec2(x - 0.5, y - 0.5) * 2.;
            let d = p.length();
            let grain = noise(i, j) - 0.5;
            let weave = (((i + j / 3) % 4) as f32 - 1.5) * 5. + grain * 15.;
            let mut alpha = 1.;
            let color = match pattern {
                Horizon(mood) | Panorama(mood) => {
                    let (top, mid, low) = match mood {
                        Mood::Day => (0x12aafa, 0x65d9ff, 0xe0f7ff),
                        Mood::Sunset => (0x6659e2, 0x61edea, 0xff9282),
                        Mood::Night => (0x051443, 0x103c84, 0x1dc4dd),
                    };
                    let mut col = mix(top, mid, y * 2.).lerp(
                        mix(mid, low, (y - 0.46) * 2.),
                        ((y - 0.4) * 8.).clamp(0., 1.),
                    );
                    let wave = 0.44 + 0.16 * (x * 7.6 + y).sin();
                    if mood != Mood::Day {
                        col += mix(0x175988, 0x11d599, x)
                            * (1. - (y - wave).abs() * 2.8).max(0.).powi(3);
                        if matches!(pattern, Panorama(_)) && noise(i / 2, j / 2) > 0.999 {
                            col = Vec3::splat(255.);
                        }
                    }
                    if matches!(pattern, Panorama(_)) {
                        let hills = if mood == Mood::Night {
                            [0x116782, 0x075678, 0x06445c]
                        } else {
                            [0x61d781, 0x9dee26, 0x45c919]
                        };
                        for (k, c) in hills.into_iter().enumerate() {
                            let f = k as f32;
                            let edge = 0.623
                                + 0.086 * f
                                + 0.093 * (x * 8. + f * 2.).sin()
                                + 0.033 * (x * 17. + f * 4.).sin();
                            if y > edge {
                                col = mix(c, 0x00492e, (y - edge) * 1.72) + Vec3::splat(grain * 9.);
                            }
                        }
                    } else {
                        let rim = (1. - (y - 0.55).abs() * 3.7).max(0.);
                        col += Vec3::splat(rim.powi(3) * 22.);
                        let arc = ((p.y - 0.534 - p.x * 0.31 + (p.x * 3.).sin() * 0.18).abs()
                            * 19.)
                            .min(1.);
                        col += Vec3::splat((1. - arc) * 56.);
                    }
                    col + Vec3::splat(grain * 2.)
                }
                Surf => {
                    alpha = if d > 1. { 0. } else { 1. };
                    let u = p.y + 0.205 * (p.x * 4. + 0.52).sin();
                    if (d - 0.92).abs() < 0.014
                        || (d - 0.968).abs() < 0.009
                        || (u + 0.21).abs() < 0.023
                    {
                        Vec3::splat(255.)
                    } else if u < -0.21 || (d - 0.878).abs() < 0.026 {
                        mix(0x59c92c, 0xd5ff29, x)
                    } else {
                        mix(0x038be8, 0x07eff3, x * 0.62 + y * 0.54)
                            + Vec3::splat((1. - (u - 0.08).abs() * 5.).max(0.) * 88.)
                    }
                }
                Iridescence => {
                    let a = p.y.atan2(p.x);
                    let rainbow =
                        vec3(a.sin(), (a + 2.1).sin(), (a + 4.2).sin()) * 87. + Vec3::splat(163.);
                    let rim = (1. - (d - 0.925).abs() * 19.).max(0.);
                    let sheen = (1. - (d - 0.853).abs() * 6.).max(0.);
                    let glint = (1. - (d - 0.745).abs() * 10.).max(0.)
                        * (1. - (a + 2.28).abs() * 1.88).max(0.);
                    let spot = (1. - (p - vec2(-0.096, -0.735)).length() * 11.).clamp(0., 1.);
                    alpha = (rim * 0.91 + sheen * 0.39 + glint * 2.8 + spot * 2.2).min(1.);
                    rainbow.lerp(
                        Vec3::splat(255.),
                        (glint * 5. + spot * 6. + rim * 0.37).min(1.),
                    )
                }
                Reef | Aurora => {
                    let u = y - 0.51 - 0.22 * (x * 6.01).sin() + 0.04 * (x * 13.).cos();
                    if pattern == Reef {
                        mix(0x04f1f7, 0x0055b0, y)
                            + Vec3::splat(((x * 37. + y * 9.).sin() + 1.).powi(4) * 2.8 * (1. - y))
                    } else {
                        mix(0x191a7c, 0x04beee, y)
                            + mix(0x22ea29, 0x11eddd, x) * (1. - u.abs() * 3.5).max(0.).powi(2)
                            + Vec3::splat((1. - (u + 0.17 * x).abs() * 36.).max(0.) * 131.)
                    }
                }
                Earth => {
                    // Wrapped equirectangular land masses, ice caps and graticule.
                    let mut land = !(0.072..=0.91).contains(&y);
                    for (cx, cy, rx, ry) in [
                        (0.207, 0.325, 0.126, 0.132),
                        (0.283, 0.469, 0.051, 0.087),
                        (0.327, 0.614, 0.065, 0.124),
                        (0.312, 0.72, 0.036, 0.128),
                        (0.532, 0.529, 0.089, 0.132),
                        (0.564, 0.625, 0.047, 0.113),
                        (0.659, 0.309, 0.185, 0.115),
                        (0.795, 0.38, 0.057, 0.112),
                        (0.702, 0.436, 0.046, 0.092),
                        (0.856, 0.647, 0.062, 0.071),
                        (0.359, 0.194, 0.041, 0.062),
                        (0.497, 0.363, 0.041, 0.061),
                    ] {
                        let q = vec2((x - cx) / rx, (y - cy) / ry);
                        land |= q.length()
                            < 0.94
                                + 0.1 * (x * 271. + y * 158.).sin()
                                + 0.15 * (x * 103. - y * 57.).cos();
                    }
                    let grid =
                        ((x * TAU * 12.).sin().abs().min((y * TAU * 6.).sin().abs()) < 0.055) as u8;
                    mix(
                        if land { 0xb2fc23 } else { 0x20e9ff },
                        if land { 0x00b759 } else { 0x0054d6 },
                        y,
                    ) + Vec3::splat(grid as f32 * 48.)
                }
                Lagoon => {
                    let u = x * 249. + (y * 117.).sin() * 2.;
                    let w = y * 296. + (u * 0.29).sin() * 2.6 + u.sin() * 0.66;
                    let gleam = (0.5 + 0.5 * (w * 2.).sin()).powi(13) * (u.sin() + 0.32).max(0.);
                    let caustic = (1. - (u.sin() + (w * 0.61).sin()).abs() * 4.).max(0.);
                    mix(
                        0x009eee,
                        0x39ffe3,
                        0.51 + 0.12 * w.sin() + 0.25 * (x * 51. + y * 21.).sin() + grain * 0.028,
                    ) + Vec3::splat(gleam * 74. + caustic * 25.)
                }
                Oak => {
                    let knot = ((x - 0.68).powi(2) * 20. + (y - 0.44).powi(2)).sqrt();
                    let line = y * 94. + (x * 9. + y * 6.).sin() * 1.7 + (-knot * 7.).exp() * 18.;
                    Vec3::splat(
                        229. + grain * 12.
                            + line.sin() * 7.
                            + (line * 4.7).cos() * 3.
                            + (line * 0.23).cos() * 8.
                            - (1. - knot * 6.).max(0.) * 24.,
                    )
                }
                Fabric => Vec3::splat(237. + weave + (j % 3) as f32 * 3.),
                Grass => Vec3::splat(
                    211. + grain * 24.
                        + (x * 22. + (y * 17.).sin()).sin() * 11.
                        + noise(i / 5, j / 8) * 17.
                        + (y * 55. + x * 6.).cos() * 6.,
                ),
                Stone => Vec3::splat(
                    230. + grain * 21.
                        + noise(i / 12, j / 10) * 9.
                        + (x * 19. + y * 13.).cos() * 7.,
                ),
                Paper => {
                    let local = (vec2(x * 18., y * 9.).fract() - 0.5).abs();
                    let flower = (local.x + local.y * 1.15 - 0.24).abs() < 0.043;
                    Vec3::splat(if flower { 226. } else { 248. } + grain * 6.)
                }
                River => {
                    let u = x * 51. + y * 8.;
                    let w = y * 93. + (u * 0.38).sin() * 1.9 + u.sin() * 0.6;
                    let sun = ((w * 3.8).cos() * 0.5 + 0.5).powi(17) * (u.sin() + 0.2).max(0.);
                    mix(
                        0x2087ac,
                        0x83e7d2,
                        0.48 + 0.19 * w.sin() + 0.14 * (x * 25. + y * 8.).sin() + grain * 0.055,
                    ) + Vec3::splat(sun * 54.)
                }
                Carpet => {
                    if d > 1.0 {
                        alpha = 0.;
                    }
                    let a = p.y.atan2(p.x);
                    let scallop = (a * 20.).cos();
                    let diamond =
                        ((a / TAU * 32.).fract().abs() - 0.5).abs() + ((d - 0.813) * 5.).abs();
                    let col = if d > 0.98 {
                        0xbe7250
                    } else if d > 0.94 || (d - 0.715).abs() < 0.014 || (d - 0.91).abs() < 0.012 {
                        0xffe5bb
                    } else if diamond < 0.24 {
                        0xffd48b
                    } else if d > 0.735 {
                        0x428387
                    } else if (d - 0.63 - scallop * 0.024).abs() < 0.012
                        || (d - 0.38 - (a * 8.).cos() * 0.09).abs() < 0.018
                    {
                        0xffe3b4
                    } else if d < 0.15 {
                        0xd68858
                    } else {
                        0x62a19a
                    };
                    mix(col, col, 0.) + Vec3::splat(weave + (d * 460.).sin() * 4.)
                }
                Runner => {
                    let edge = x.min(1. - x).min(y.min(1. - y));
                    let diamond =
                        (((x * 10.).fract() - 0.5).abs() + ((y * 18.).fract() - 0.5).abs()) < 0.24;
                    let border = edge < 0.045 || (edge - 0.085).abs() < 0.009;
                    let col = if border {
                        0xf6d49a
                    } else if diamond {
                        0xeaa96f
                    } else if (x * 8.).fract() < 0.08 {
                        0x4c8884
                    } else {
                        0x397b7d
                    };
                    mix(col, col, 0.) + Vec3::splat(weave * 0.7 + grain * 4.)
                }
                Checks => {
                    let cx = (x * 8.).floor() as u32;
                    let cy = (y * 6.).floor() as u32;
                    let check = if (cx + cy).is_multiple_of(2) {
                        0xe7a975
                    } else {
                        0x628e89
                    };
                    let line = (x * 8.).fract() < 0.035 || (y * 6.).fract() < 0.035;
                    let col = if line { 0xffe1b5 } else { check };
                    mix(col, col, 0.) + Vec3::splat(weave * 0.55 + grain * 3.)
                }
                Shadow => {
                    alpha = (1. - d * d).max(0.).powi(2);
                    Vec3::splat(255.)
                }
                Ring => {
                    alpha = (1. - (d - 0.83).abs() * 11.).max(0.);
                    Vec3::splat(255.)
                }
                Sunbeam => {
                    let dx = (x - 0.5 + (y - 0.5) * 0.31).abs();
                    let edge = (0.34 - dx)
                        .min(0.48 - p.y.abs() * 0.5)
                        .min((dx - 0.116).abs() - 0.009)
                        .min((y - 0.48).abs() - 0.014);
                    alpha = (edge * 48.).clamp(0., 1.) * (1. - y * 0.63);
                    Vec3::splat(255.)
                }
                Sky | Dusk | Stars => {
                    let (top, low) = match pattern {
                        Sky => (0x80d5ff, 0xfff6cd),
                        Dusk => (0xf38181, 0xffce7a),
                        _ => (0x24376d, 0x7d81c2),
                    };
                    let mut color = mix(top, low, y);
                    if y > 0.79 + 0.035 * (x * 15.).sin() + 0.078 * (x * 6.).cos() {
                        color *= vec3(0.56, 0.78, 0.86)
                    }
                    if pattern == Stars && noise(i / 3, j / 3) > 0.997 {
                        color = Vec3::splat(255.)
                    }
                    color
                }
                Mist | Peach | Lavender | Mint => {
                    let (a, b) = match pattern {
                        Mist => (0xffe5bc, 0x9ec8c3),
                        Peach => (0xffdbac, 0xbe7588),
                        Lavender => (0x626898, 0x202442),
                        _ => (0xffefc2, 0x7dbfbb),
                    };
                    mix(a, b, (d * 2.27).powf(1.48)) + Vec3::splat(grain * 2.)
                }
            };
            pixels.extend([
                color.x as u8,
                color.y as u8,
                color.z as u8,
                (alpha * 255.) as u8,
            ]);
        }
    }
    Image::new(
        Extent3d {
            width: dim,
            height: dim,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        default(),
    )
}
