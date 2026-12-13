use super::*;

#[test]
fn absent_preferences_default_and_explicit_mutes_survive_round_trip() {
    let mut old = serde_json::to_value(NativeSave::empty()).unwrap();
    for key in ["sfx_on", "voice_on", "progress_bar_style"] {
        old.as_object_mut().unwrap().remove(key);
    }
    let mut save: NativeSave = serde_json::from_value(old).unwrap();
    let view = PanelView::from_native(&save);
    assert!(view.click_outside && view.sound_on && view.sfx_on && view.voice_on);
    assert_eq!(view.progress_bar_style, ProgressBarStyle::Both);
    assert_eq!(
        [
            view.volume,
            view.anim_intensity,
            view.panel_scale,
            view.bubble_scale,
            view.scene_scale
        ],
        [70, 100, 100, 100, 100]
    );
    save.pig["soundOn"] = false.into();
    save.pig["clickOutsideCollapse"] = false.into();
    save.sfx_on = false;
    for (style, wire) in [
        (ProgressBarStyle::Both, "both"),
        (ProgressBarStyle::TimeOnly, "time_only"),
        (ProgressBarStyle::BarOnly, "bar_only"),
    ] {
        save.progress_bar_style = style;
        let json = serde_json::to_value(&save).unwrap();
        assert_eq!(json["progress_bar_style"], wire);
        let view = PanelView::from_native(&serde_json::from_value(json).unwrap());
        assert_eq!(view.progress_bar_style, style);
        assert!(!view.click_outside && !view.sound_on && !view.sfx_on && view.voice_on);
    }
}

#[test]
fn imported_percentages_clamp_before_narrowing_and_zoom_both_axes() {
    let mut save = NativeSave::empty();
    let mut panel = PiggyPanel::new();
    for (value, expected) in [
        (-1, [0, 0, 70, 70, 50]),
        (185, [100, 150, 185, 185, 185]),
        (999, [100, 150, 220, 220, 250]),
    ] {
        for key in [
            "volume",
            "animIntensity",
            "panelScale",
            "bubbleScale",
            "sceneScale",
        ] {
            save.pig[key] = value.into();
        }
        panel.view = PanelView::from_native(&save);
        let v = &panel.view;
        assert_eq!(
            [
                v.volume,
                v.anim_intensity,
                v.panel_scale,
                v.bubble_scale,
                v.scene_scale
            ],
            expected
        );
        let scale = f32::from(v.panel_scale) / 100.;
        assert_eq!(
            panel.panel_size(),
            size(
                px((theme::PANEL_WIDTH * scale).ceil()),
                px((panel.height_for() * scale).ceil())
            )
        );
    }
}
