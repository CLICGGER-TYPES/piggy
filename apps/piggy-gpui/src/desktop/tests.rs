use super::*;

#[test]
fn visible_panel_keeps_its_anchor_when_only_speech_bounds_change() {
    let area = Rect {
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
    };
    let sprite = ScreenAnchor {
        pet: Rect {
            x: 500,
            y: 400,
            width: 144,
            height: 144,
        },
        work_area: area,
        gap: 20,
    };
    let with_bubble = ScreenAnchor {
        pet: Rect {
            y: 250,
            height: 294,
            ..sprite.pet
        },
        ..sprite
    };
    let without_bubble = ScreenAnchor {
        pet: Rect {
            y: 370,
            height: 174,
            ..sprite.pet
        },
        ..sprite
    };

    assert_eq!(
        panel_screen_anchor(
            true,
            Some((Some(with_bubble), Some(sprite))),
            Some(without_bubble),
            Some(sprite)
        ),
        Some(with_bubble)
    );
    assert_eq!(
        panel_screen_anchor(
            false,
            Some((Some(with_bubble), Some(sprite))),
            Some(without_bubble),
            Some(sprite)
        ),
        Some(without_bubble)
    );

    let moved = ScreenAnchor {
        pet: Rect {
            x: 620,
            ..sprite.pet
        },
        ..sprite
    };
    assert_eq!(
        panel_screen_anchor(
            true,
            Some((Some(with_bubble), Some(sprite))),
            Some(without_bubble),
            Some(moved)
        ),
        Some(without_bubble)
    );
}

#[test]
fn launch_modes_select_the_expected_windows() {
    let modes = [
        (vec![], false, (true, false)),
        (vec!["--open-panel"], false, (true, true)),
        (vec!["--panel-only"], false, (false, true)),
        (vec!["--pet-only"], false, (true, false)),
        (vec![], true, (false, true)),
    ];
    for (args, legacy, expected) in modes {
        let launch = Launch::parse(args.into_iter().map(Into::into), legacy)
            .unwrap()
            .unwrap();
        assert_eq!((launch.show_pet(), launch.show_panel()), expected);
    }
}

#[test]
fn conflicting_modes_and_missing_save_path_are_rejected() {
    for args in [
        vec!["--pet-only", "--panel-only"],
        vec!["--pet-only", "--open-panel"],
        vec!["--save-dir", "--open-panel"],
    ] {
        assert!(Launch::parse(args.into_iter().map(Into::into), false).is_err());
    }
    let launch = Launch::parse(
        ["--save-dir", "my saves"].into_iter().map(Into::into),
        false,
    )
    .unwrap()
    .unwrap();
    assert_eq!(launch.save_dir.as_deref(), Some(Path::new("my saves")));
}
