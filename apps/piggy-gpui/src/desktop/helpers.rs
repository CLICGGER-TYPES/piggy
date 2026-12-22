use super::*;

pub(super) fn load_fonts(cx: &mut App) {
    if !cx.global::<Desktop>().fonts_loaded {
        cx.global_mut::<Desktop>().fonts_loaded = true;
        // Windows renders the PNG strikes directly. Registering this bitmap-only
        // font with DirectWrite can also break its fallback for ordinary text.
        #[cfg(not(windows))]
        if std::env::var_os("PIGGY_NO_EMOJI_FONT").is_none()
            && let Err(error) = cx.text_system().add_fonts(vec![std::borrow::Cow::Borrowed(
                piggy_ui::components::EMOJI_FONT_DATA,
            )])
        {
            eprintln!("failed to load bundled emoji font: {error}");
        }
        let names = cx.text_system().all_font_names();
        #[cfg(windows)]
        let families = [
            "Microsoft YaHei UI",
            "微软雅黑 UI",
            "Microsoft YaHei",
            "微软雅黑",
            "Noto Sans CJK SC",
            "Source Han Sans SC",
            "Segoe UI",
        ];
        #[cfg(not(windows))]
        let families = [
            "Noto Sans CJK SC",
            "PingFang SC",
            "Source Han Sans SC",
            "WenQuanYi Micro Hei",
        ];
        cx.global_mut::<Desktop>().panel_font = families
            .into_iter()
            .find(|family| names.iter().any(|name| name == family));
    }
}

pub(super) fn close_panel_if_group_inactive(panel: gpui::AnyWindowHandle, cx: &mut App) {
    let desktop = cx.global::<Desktop>();
    if desktop.panel.map(Into::into) != Some(panel) || !desktop.model.read(cx).dismiss_on_outside()
    {
        return;
    }
    let active = cx.active_window();
    if active.is_some()
        && (active == desktop.attachment.map(|pet| pet.parent)
            || active == desktop.panel.map(Into::into)
            || active == desktop.extension_game.map(Into::into))
    {
        return;
    }
    hide_panel(cx);
}

pub(super) fn layout_native_panel(cx: &mut App) {
    let desktop = cx.global::<Desktop>();
    if !desktop.panel_visible {
        return;
    }
    if let (Some(panel), Some(anchor)) =
        (desktop.panel, desktop.attachment.and_then(|pet| pet.screen))
    {
        let needs_window = desktop.native_panel.is_none();
        let Ok((native, requested, fixed, above, _radius)) =
            panel.update(cx, |state, window, cx| {
                (
                    needs_window
                        .then(|| native_window(window, cx, "piggy-panel"))
                        .flatten(),
                    state.panel_size(),
                    matches!(state.route, Route::App(AppKey::Mine | AppKey::Farm)),
                    state.view.always_on_top,
                    theme::RADIUS_CARD * state.panel_zoom(),
                )
            })
        else {
            return;
        };
        let desktop = cx.global_mut::<Desktop>();
        if native.is_some() {
            desktop.native_panel = native;
        }
        let Some(native) = desktop.native_panel.as_mut() else {
            return;
        };
        native.sync_level(above);
        let (layout, edge) = anchor.place_panel(
            native.pixels(f32::from(requested.width)),
            native.pixels(f32::from(requested.height)),
            desktop.panel_edge,
            fixed,
        );
        desktop.panel_edge = Some(edge);
        let layout_changed = desktop.last_panel_layout != Some(layout);
        if layout_changed {
            native.place_panel(layout);
            desktop.last_panel_layout = Some(layout);
        }
        #[cfg(target_os = "linux")]
        {
            native.shape_panel(layout.width, layout.height, native.pixels(_radius));
        }
    }
}
