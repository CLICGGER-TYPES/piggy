use super::*;

fn frame(ms: u64, layout: PetLayout, pig: f32) -> Frame {
    Frame::sample(Duration::from_millis(ms), layout, pig).unwrap()
}

#[test]
fn eight_cues_are_contiguous_and_finish_at_rest() {
    let starts = [
        (0, Slide),
        (550, Dive),
        (1050, Close),
        (1500, Shower),
        (3400, Exit),
        (4100, Shake),
        (4850, Dry),
        (6000, Shine),
    ];
    let view = PanelView::demo();
    let layout = PetLayout::new(&view, 0);
    let pig = sprite_size(&view);
    for (i, (ms, stage)) in starts.into_iter().enumerate() {
        let (scene, t) = cue(Duration::from_millis(ms)).unwrap();
        assert_eq!(scene, stage);
        assert!(t < 0.0001);
        if i > 0 {
            assert_eq!(
                cue(Duration::from_millis(ms - 1)).unwrap().0,
                starts[i - 1].1
            );
            let a = frame(ms - 1, layout, pig).body;
            let b = frame(ms, layout, pig).body;
            assert!(
                (a.x - b.x).abs() + (a.feet - b.feet).abs() + (a.size - b.size).abs() < pig * 0.02
            );
        }
    }
    let last = frame(7299, layout, pig);
    assert_eq!(last.body.x, layout.host_width * 0.5);
    assert_eq!(last.body.feet, layout.baseline);
    assert!(last.front.is_empty() && last.back.is_empty());
    assert!(Frame::sample(DURATION, layout, pig).is_none());
}

fn inside(layout: PetLayout, rect: Rect, angle: f32, ms: u64, what: Option<Art>) {
    let (x, y, w, h) = rect;
    let (sin, cos) = angle.to_radians().sin_cos();
    let dx = (w * cos.abs() + h * sin.abs()) * 0.5;
    let dy = (w * sin.abs() + h * cos.abs()) * 0.5;
    let (cx, cy) = (x + w * 0.5, y + h * 0.5);
    assert!(
        cx >= dx && cy >= dy && cx + dx <= layout.host_width && cy + dy <= layout.height,
        "{ms}ms {what:?} {rect:?} angle={angle}, host={}x{} baseline={}",
        layout.host_width,
        layout.height,
        layout.baseline
    );
}

fn check_frame(ms: u64, layout: PetLayout, p: f32) {
    let f = frame(ms, layout, p);
    inside(layout, f.body.rect(), f.body.tilt, ms, None);
    inside(layout, f.hit, 0., ms, None);
    for layer in f.front.iter().chain(&f.back) {
        inside(layout, layer.rect, layer.degrees, ms, Some(layer.art));
        assert!((0.0..=1.).contains(&layer.alpha));
    }
}

#[test]
fn every_scale_fits_during_jumps_and_particle_flights() {
    let mut view = PanelView::demo();
    view.hatched = true;
    for pet in 50..=250 {
        view.scene_scale = pet;
        for bubble in [50, 100, 250] {
            view.bubble_scale = bubble;
            let layout = PetLayout::new(&view, 3);
            let p = sprite_size(&view);
            for ms in (0..7300).step_by(13) {
                check_frame(ms, layout, p);
            }
        }
    }
}

#[test]
fn x11_shift_at_both_monitor_edges_preserves_headroom() {
    let mut view = PanelView::demo();
    view.hatched = true;
    for pet in [50, 100, 150, 250] {
        view.scene_scale = pet;
        view.bubble_scale = 50;
        let layout = PetLayout::new(&view, 0);
        let p = sprite_size(&view);
        for baseline in [p, layout.height] {
            for ms in (0..7300).step_by(5) {
                check_frame(ms, PetLayout { baseline, ..layout }, p);
            }
        }
    }
}

#[test]
fn layers_cover_the_seated_pig_and_retire_on_cue() {
    let view = PanelView::demo();
    let layout = PetLayout::new(&view, 0);
    let pig = sprite_size(&view);
    let at = |ms| frame(ms, layout, pig);
    let has = |ms, art| at(ms).front.iter().any(|l| l.art == art);
    assert!(at(150).back[0].rect.0 < at(550).back[0].rect.0);
    assert!(at(820).body.feet < at(550).body.feet - 0.5 * pig);
    assert!(has(1040, Bubble) && has(1040, Front));
    let closed = at(2010);
    assert_eq!(closed.back[0].art, Back);
    assert_eq!(closed.front[0].art, Curtain);
    let (x, y, w, _) = closed.body.rect();
    let (l, t, width, height) = closed.hit;
    assert!(
        l <= x
            && x + w <= l + width
            && t <= y
            && t + height > closed.front[1].rect.1 + 0.62 * closed.front[1].rect.3
    );
    assert_ne!(closed.hit, at(2300).hit);
    assert!(has(2010, Nozzle) && has(2010, Drop) && has(2010, Bubble));
    assert!(!has(3800, Curtain) && has(3800, Front));
    assert!(at(3900).body.feet < at(4100).body.feet - 0.5 * pig);
    assert!(at(4400).back.is_empty() && !has(4400, Front) && has(4400, Drop));
    assert!(has(5200, Towel) && !has(5200, Drop));
    assert_ne!(at(5200).front[0].rect, at(5700).front[0].rect);
    assert_eq!(at(6600).front.iter().filter(|l| l.art == Star).count(), 7);
    assert!(!has(6600, Towel));
}

#[test]
fn all_embedded_images_have_safe_alpha_edges_and_native_masks() {
    for (art, expected) in [
        (Back, (512, 512)),
        (Front, (512, 512)),
        (Nozzle, (512, 512)),
        (Curtain, (448, 324)),
        (Towel, (320, 200)),
        (Bubble, (128, 128)),
        (Star, (128, 128)),
        (Drop, (128, 128)),
    ] {
        let rgba = image::load_from_memory(art.bytes()).unwrap().into_rgba8();
        assert_eq!(rgba.dimensions(), expected);
        assert!(rgba.pixels().any(|px| px[3] > 160));
        for (x, y, pixel) in rgba.enumerate_pixels() {
            if x < 3 || y < 3 || x + 3 >= expected.0 || y + 3 >= expected.1 {
                assert_eq!(pixel[3], 0, "{art:?}");
            }
        }
    }
    let view = PanelView::demo();
    let layout = PetLayout::new(&view, 0);
    for ms in [410, 1040, 2010, 4380, 5400, 6550] {
        let f = frame(ms, layout, sprite_size(&view));
        for scale in [1., 1.25, 2.] {
            let shapes: Vec<_> = f.shapes(scale).collect();
            assert_eq!(
                shapes.len(),
                f.back
                    .iter()
                    .chain(&f.front)
                    .filter(|l| l.alpha > 0.01)
                    .count()
            );
            for shape in shapes {
                let rows = shape.project(scale);
                assert!(!rows.is_empty());
                assert!(rows.iter().all(|r| r.x >= 0
                    && r.y >= 0
                    && (r.x as f32 + r.width as f32) <= (layout.host_width * scale).ceil()
                    && (r.y as f32 + r.height as f32) <= (layout.height * scale).ceil()));
            }
        }
    }
}
