use super::*;

fn fixture(w: u32, h: u32) -> DynamicImage {
    let mut fruit = RgbaImage::new(w, h);
    for (x, y, p) in fruit.enumerate_pixels_mut() {
        let dx = 2. * (x as f32 + 0.5) / w as f32 - 1.;
        let dy = 2. * (y as f32 + 0.5) / h as f32 - 1.;
        if dx * dx + dy * dy <= 1. && !(dx.abs() < 0.09 && dy.abs() < 0.1) {
            p.0 = [210, 32, 63, 255];
        }
    }
    fruit.into()
}

fn area(image: &RgbaImage) -> usize {
    image.pixels().filter(|p| p[3] >= 64).count()
}

#[test]
fn four_beats_remove_quarters_from_snout_side_and_preserve_holes() {
    for (w, h) in [(144, 144), (144, 66), (64, 144)] {
        for seed in [0, 1, 2, 3, 42, u64::MAX] {
            let batch = bake(fixture(w, h), seed);
            let whole = area(&batch.frames[0]);
            let mut previous = whole + 1;
            for (i, frame) in batch.frames.iter().enumerate() {
                let count = area(frame);
                assert!(count < previous && count > 0);
                assert!(count.abs_diff(whole * (4 - i) / 4) < whole / 50);
                previous = count;
                let (x, y) = batch.contacts[i];
                let (x, y) = ((x * SIDE as f32) as u32, (y * SIDE as f32) as u32);
                assert!(frame[(x, y)][3] >= 64);
                assert!((x + 1..SIDE).all(|x| frame[(x, y)][3] < 64));
                if i == 0 {
                    continue;
                }
                assert!(frame.pixels().any(|p| p[3] == 255 && p.0[..3] == CREAM));
                let before = &batch.frames[i - 1];
                for y in 0..SIDE {
                    let mut removed = false;
                    for x in 0..SIDE {
                        let alpha = frame[(x, y)][3];
                        let old = before[(x, y)][3];
                        removed |= old > 0 && alpha == 0;
                        assert!(alpha == 0 || (!removed && alpha == old));
                    }
                }
            }
            let index = batch.times.partition_point(|&time| time <= 4.25);
            assert_eq!(index, 4);
            assert_eq!(batch.frames.get(index).map_or(0, area), 0);
        }
    }
}

#[test]
fn seeded_variation_is_visible_but_bounded_and_repeatable() {
    let source = fixture(144, 144);
    let first = bake(source.clone(), 1);
    let replay = bake(source.clone(), 1);
    assert_eq!(first.times, replay.times);
    assert_eq!(first.contacts, replay.contacts);
    assert_eq!(first.frames, replay.frames);
    let whole = area(&first.frames[0]);
    for seed in 2..=24 {
        let other = bake(source.clone(), seed);
        assert_eq!(first.frames[0], other.frames[0]);
        assert_ne!(first.times, other.times);
        assert!(other.times[0] > 1.45 && other.times[3] < 3.82);
        for pair in other.times.windows(2) {
            assert!((0.623..=0.777).contains(&(pair[1] - pair[0])));
        }
        let mut total = 0;
        for i in 1..=3 {
            let delta = first.frames[i]
                .pixels()
                .zip(other.frames[i].pixels())
                .filter(|(p, q)| (p[3] >= 64) != (q[3] >= 64))
                .count();
            assert!(
                delta > 0 && delta < whole / 4,
                "{seed} bite {i}: {delta}/{whole}"
            );
            total += delta;
        }
        assert!(total > whole / 30, "{seed}: {total}/{whole}");
    }
}

#[test]
fn textures_and_native_masks_follow_each_bite() {
    let meal = Meal::from_glyph(fixture(144, 144), 17);
    assert_eq!(meal.images.len(), 4);
    assert_eq!(meal.rows.len(), 4);
    assert!(meal.rows.iter().all(|rows| !rows.is_empty()));
    let area = |rows: &Vec<crate::desktop_shape::Rectangle>| {
        rows.iter()
            .map(|r| u32::from(r.width) * u32::from(r.height))
            .sum::<u32>()
    };
    assert!(
        meal.rows
            .windows(2)
            .all(|pair| area(&pair[0]) > area(&pair[1]))
    );
}

#[test]
fn export_comparison_when_requested() {
    let Some(dir) = std::env::var_os("PIGGY_BITE_SAMPLES").map(std::path::PathBuf::from) else {
        return;
    };
    let apple = image::open(dir.join("apple.png")).unwrap();
    for seed in 1..=3 {
        let batch = bake(apple.clone(), seed);
        for (i, frame) in batch.frames.iter().enumerate() {
            frame
                .save(dir.join(format!("bite-{seed}-{i}.png")))
                .unwrap();
        }
    }
}
