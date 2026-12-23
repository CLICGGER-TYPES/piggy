//! Bake four small textures once per meal. In plate space the snout is on
//! the right, so every bite removes a suffix of each scanline.
use super::super::{SkinMask, render_image};
use gpui::{RenderImage, Window};
use image::{DynamicImage, RgbaImage};
use std::sync::Arc;

const SIDE: u32 = 160;
const PAD: u32 = 8;
const CREAM: [u8; 3] = [255, 249, 232];

pub(in crate::desktop_pet) struct Meal {
    pub seed: u64,
    pub times: [f32; 4],
    pub rows: Vec<Vec<crate::desktop_shape::Rectangle>>,
    pub images: Vec<Arc<RenderImage>>,
    pub contacts: [(f32, f32); 4],
}

impl Meal {
    pub fn new(window: &Window, emoji: &str, seed: u64) -> Option<Self> {
        let glyph = SkinMask::emoji(window, emoji).or_else(|| SkinMask::emoji(window, "🍎"))?;
        Some(Self::from_glyph(glyph, seed))
    }

    pub fn from_glyph(glyph: DynamicImage, seed: u64) -> Self {
        let batch = bake(glyph, seed);
        let mut rows = Vec::with_capacity(4);
        let images = batch
            .frames
            .into_iter()
            .map(|frame| {
                let src = DynamicImage::ImageRgba8(frame);
                rows.push(crate::desktop_shape::image_rows(&src, 256));
                render_image(src.into_rgba8())
            })
            .collect();
        Self {
            seed,
            rows,
            times: batch.times,
            contacts: batch.contacts,
            images,
        }
    }
}

// SplitMix64 keeps adjacent feed counters independent without sharing the
// pet's behavioural RNG. Use 24 bits so all samples fit exactly in f32.
struct Roll(u64);

impl Roll {
    fn signed(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 40) as f32 / 8_388_608.0 - 1.0
    }
}

struct Batch {
    times: [f32; 4],
    frames: [RgbaImage; 4],
    contacts: [(f32, f32); 4],
}

fn bake(glyph: DynamicImage, seed: u64) -> Batch {
    // Font backends disagree on bearings. Fit the ink, anchoring its bottom
    // to the plate even for wide glyphs like a slice of watermelon.
    let mut source = glyph.into_rgba8();
    let (mut left, mut top) = source.dimensions();
    let (mut right, mut bottom) = (0, 0);
    for (x, y, p) in source.enumerate_pixels() {
        if p[3] >= 16 {
            left = left.min(x);
            top = top.min(y);
            right = right.max(x + 1);
            bottom = bottom.max(y + 1);
        }
    }
    if right > left && bottom > top {
        source =
            image::imageops::crop_imm(&source, left, top, right - left, bottom - top).to_image();
    }
    let extent = SIDE - 2 * PAD;
    let glyph = DynamicImage::ImageRgba8(source)
        .resize(extent, extent, image::imageops::FilterType::Lanczos3)
        .into_rgba8();
    let mut food = RgbaImage::new(SIDE, SIDE);
    let base = SIDE - PAD - glyph.height();
    image::imageops::overlay(
        &mut food,
        &glyph,
        ((SIDE - glyph.width()) / 2).into(),
        base.into(),
    );

    let mut roll = Roll(seed);
    // Jitter around absolute beats avoids drifting into the wipe cue.
    let times = std::array::from_fn(|i| 1.67 + 0.70 * i as f32 + 0.038 * roll.signed());
    let mut contacts = [(0., 0.); 4];
    let frames = std::array::from_fn(|i| {
        if i > 0 {
            let edge = scallops(&mut roll, base as f32, glyph.height() as f32);
            bite(&mut food, &edge, 5 - i);
        }
        contacts[i] = contact(
            &food,
            base as f32 + glyph.height() as f32 * (0.54 + 0.08 * roll.signed()),
        );
        food.clone()
    });
    Batch {
        times,
        frames,
        contacts,
    }
}

// Choose an actual mouth-facing pixel near the centre, including on foods
// with holes or a narrow stem. Crumbs originate at this point on impact.
fn contact(food: &RgbaImage, y_target: f32) -> (f32, f32) {
    let mut best = f32::NEG_INFINITY;
    let mut point = (0.5, 0.5);
    for (x, y, p) in food.enumerate_pixels() {
        if p[3] >= 64 {
            let score = x as f32 - (y as f32 - y_target).abs() * 1.4;
            if score > best {
                best = score;
                point = (
                    (x as f32 + 0.5) / SIDE as f32,
                    (y as f32 + 0.5) / SIDE as f32,
                );
            }
        }
    }
    point
}

type Edge = [i32; SIDE as usize];

fn scallops(roll: &mut Roll, top: f32, height: f32) -> Edge {
    // tan(22 degrees) ≈ 0.404. The five overlapping circular arcs give
    // each tilted face its own tooth spacing, depth and radius.
    let slope = 0.40 * roll.signed();
    let pitch = height / 5.;
    let arcs: [_; 5] = std::array::from_fn(|i| {
        let centre = top + pitch * (i as f32 + 0.5 + 0.055 * roll.signed());
        let radius = pitch * (0.60 + 0.04 * roll.signed());
        (centre, radius, pitch * 0.055 * roll.signed())
    });
    std::array::from_fn(|y| {
        let y = y as f32 + 0.5;
        let mut depth = 0_f32;
        for (centre, radius, shift) in arcs {
            let d = y - centre;
            if d.abs() < radius {
                depth = depth.max((radius * radius - d * d).sqrt() + shift);
            }
        }
        (slope * (y - top - height * 0.5) - depth).round() as i32
    })
}

// Position the teeth by *visible area*, not texture width. A drumstick's
// skinny handle and an apple's round shoulder then last the same four beats.
fn bite(food: &mut RgbaImage, edge: &Edge, bites_left: usize) {
    let mut histogram = [0_usize; SIDE as usize * 3];
    let mut area = 0;
    for (x, y, p) in food.enumerate_pixels() {
        if p[3] >= 64 {
            histogram[((SIDE + x) as i32 - edge[y as usize]) as usize] += 1;
            area += 1;
        }
    }
    let mut remaining = area * (bites_left - 1) / bites_left;
    let mut cut = 0;
    for count in histogram {
        if remaining <= count / 2 {
            break;
        }
        remaining = remaining.saturating_sub(count);
        cut += 1;
    }
    for (x, y, p) in food.enumerate_pixels_mut() {
        let distance = cut + edge[y as usize] - (SIDE + x) as i32;
        if distance <= 0 {
            p.0 = [0; 4];
        } else if distance <= 5 && p[3] > 0 {
            p.0[..3].copy_from_slice(&CREAM);
        }
    }
}

#[cfg(test)]
mod tests;
