//! Stage-local logical pixels. GPUI already converts pointer positions for panel zoom.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spot {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

// The transparent rim on the 320 × 192 sprites overlaps the neighbouring rim.
const DX: f32 = 104. * 0.475;
const DY: f32 = 62. * 0.475;

pub(super) fn big_spot(index: usize) -> Spot {
    let (r, c) = ((index / 3) as f32, (index % 3) as f32);
    Spot {
        x: 204. + (r - c) * DX,
        y: 127. + (r + c) * DY,
        width: 104.,
        height: 62.,
    }
}

pub(super) fn small_spot(index: usize) -> Spot {
    Spot {
        x: 68. + (index % 2) as f32 * 128.,
        y: 57. + (index / 2) as f32 * 68.,
        width: 116.,
        height: 48.,
    }
}

pub(super) fn plot_at(x: f32, y: f32) -> Option<usize> {
    (0..18).find(|&i| {
        let p = big_spot(i);
        (x - p.x).abs() / DX + (y - p.y).abs() / DY <= 1.00001
    })
}

pub(super) fn crop_art(crop: &str, stage: u8) -> String {
    let phase = match stage {
        0 => return "seed.webp".into(),
        1 => "seedling",
        2 => "growing",
        3 | 4 => "flowering",
        5 => "ripe",
        _ => return "withered.webp".into(),
    };
    format!("crop-{crop}-{phase}.webp")
}

pub(super) fn background(big: bool, hour: u32, rain: bool) -> String {
    let size = if big { "big" } else { "small" };
    let tod = match hour {
        5..=7 => "dawn",
        8..=16 => "day",
        17..=18 => "dusk",
        _ => "night",
    };
    let sky = if rain { "rain" } else { "sunny" };
    format!("bg-{size}-{tod}-{sky}.webp")
}

#[cfg(test)]
mod tests {
    use super::*;
    use piggy_core::farm::CROPS;
    use std::path::Path;

    fn exists(name: &str) {
        assert!(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../assets/extensions/farm")
                .join(name)
                .is_file(),
            "{name}"
        );
    }

    #[test]
    fn all_crops_use_their_own_four_live_sprites_between_seed_and_wilt() {
        assert_eq!(CROPS.len(), 29);
        for crop in CROPS {
            let k = crop.key;
            for (stage, name) in [
                "seed.webp".to_string(),
                format!("crop-{k}-seedling.webp"),
                format!("crop-{k}-growing.webp"),
                format!("crop-{k}-flowering.webp"),
                format!("crop-{k}-flowering.webp"),
                format!("crop-{k}-ripe.webp"),
                "withered.webp".to_string(),
            ]
            .into_iter()
            .enumerate()
            {
                assert_eq!(crop_art(k, stage as u8), name);
                exists(&name);
            }
        }
    }

    #[test]
    fn both_fields_have_all_weather_and_daylight_variants() {
        for big in [false, true] {
            for hour in [0, 6, 12, 18] {
                for rain in [false, true] {
                    exists(&background(big, hour, rain));
                }
            }
        }
    }

    #[test]
    fn diamonds_fill_the_stage_and_hit_at_every_edge() {
        for i in 0..18 {
            let p = big_spot(i);
            assert!(p.x >= 52. && p.x <= 504. && p.y > 80. && p.y + 31. < 458.);
            for (dx, dy) in [
                (0., 0.),
                (-0.99, 0.),
                (0.99, 0.),
                (0., -0.99),
                (0., 0.99),
                (0.5, -0.49),
                (-0.5, 0.49),
            ] {
                assert_eq!(plot_at(p.x + dx * DX, p.y + dy * DY), Some(i));
            }
            if i % 3 < 2 {
                assert_eq!(plot_at(p.x - DX * 0.51, p.y + DY * 0.51), Some(i + 1));
            }
            if i < 15 {
                assert_eq!(plot_at(p.x + DX * 0.51, p.y + DY * 0.51), Some(i + 3));
            }
        }
        assert_eq!(plot_at(0., 0.), None);
        assert_eq!(plot_at(160., 100.), None);
    }
}
