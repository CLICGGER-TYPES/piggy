//! Original farm scene geometry and plot art selection.

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Spot {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

/// Mirrors the extension's 3×6 staggered diamond placement. Percentages are
/// relative to the field bounds; the half-cell offset is the original
/// `translate((row-col)*50%, (row+col)*50%)` expressed as coordinates.
pub(super) fn big_spot(index: usize) -> Spot {
    let row = (index / 3) as f32;
    let col = (index % 3) as f32;
    let width = 0.136;
    let height = width * 0.6 * 1.5;
    Spot {
        left: 0.34 + (row - col) * width * 0.5,
        top: 0.25 + (row + col) * height * 0.5,
        width,
        height,
    }
}

pub(super) fn crop_art(crop: &str, stage: u8, ripe: bool, withered: bool) -> String {
    if withered {
        return "withered.webp".into();
    }
    let phase = if ripe {
        "ripe"
    } else {
        match stage {
            0 => "seedling",
            1 => "growing",
            _ => "flowering",
        }
    };
    format!("crop-{crop}-{phase}.webp")
}
/// The bounding boxes overlap. Test the visible diamond in canvas space.
pub(super) fn plot_at(x: f32, y: f32) -> Option<usize> {
    (0..18).find(|&i| {
        let p = big_spot(i);
        let dx = ((x / 900. - p.left) / p.width - 0.5).abs();
        let dy = ((y / 600. - p.top) / p.height - 0.5).abs();
        dx + dy <= 0.5
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_field_fits_between_scoreboard_and_toolbar() {
        let mut centers = std::collections::HashSet::new();
        for i in 0..18 {
            let p = big_spot(i);
            let center = (
                ((p.left + p.width / 2.) * 900.).round() as i32,
                ((p.top + p.height / 2.) * 600.).round() as i32,
            );
            assert!(centers.insert(center));
            for (dx, dy) in [(0., 0.), (12., 10.), (-12., 10.), (-12., -10.), (12., -10.)] {
                assert_eq!(plot_at(center.0 as f32 + dx, center.1 as f32 + dy), Some(i));
            }
            assert!(p.top * 600. >= 100. && (p.top + p.height) * 600. < 499.);
            assert!(p.left > 0. && p.left + p.width < 1.);
        }
        assert!(centers.contains(&(367, 187)));
        assert!(centers.contains(&(551, 444)));
    }
    #[test]
    fn every_crop_has_four_external_growth_images() {
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/extensions/farm");
        for c in piggy_core::farm::CROPS {
            for stage in [0, 1, 3, 5] {
                let name = crop_art(c.key, stage, stage == 5, false);
                assert!(root.join(&name).is_file(), "{name}");
            }
        }
    }
}
