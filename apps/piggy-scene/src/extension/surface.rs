//! Reusable rounded profiles and deterministic sRGB surface maps.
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
    Oak,
    Fabric,
    Grass,
    Stone,
    Paper,
    River,
    Carpet,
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
        River | Carpet | Grass => 1024,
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
