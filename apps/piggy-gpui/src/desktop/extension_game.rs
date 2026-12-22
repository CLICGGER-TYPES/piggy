use super::*;
use crate::pages::game_ui::{FARM_HEIGHT, FARM_WIDTH, MINE_HEIGHT, MINE_WIDTH};

pub(crate) fn extension_game_open(cx: &App) -> bool {
    cx.try_global::<Desktop>()
        .is_some_and(|desktop| desktop.extension_game.is_some())
}

pub(crate) fn open_extension_game(game: crate::types::AppKey, cx: &mut App) {
    // The panel-only launch owns the small extension view. Hide it before
    // mapping the standalone window so the two canvases never overlap.
    super::hide_panel(cx);
    let window_size = match game {
        crate::types::AppKey::Mine => size(px(MINE_WIDTH), px(MINE_HEIGHT)),
        _ => size(px(FARM_WIDTH), px(FARM_HEIGHT)),
    };
    let panel = cx.global::<Desktop>().model.clone();
    if let Some(handle) = cx.global::<Desktop>().extension_game {
        if cx.global::<Desktop>().extension_game_key == Some(game)
            && handle
                .update(cx, |_, window, _| window.activate_window())
                .is_ok()
        {
            return;
        }
        if handle
            .update(cx, |view, window, cx| {
                view.game = game;
                window.resize(window_size);
                window.activate_window();
                cx.notify();
            })
            .is_ok()
        {
            cx.global_mut::<Desktop>().extension_game_key = Some(game);
            return;
        }
        cx.global_mut::<Desktop>().extension_game = None;
        cx.global_mut::<Desktop>().extension_game_key = None;
        cx.global_mut::<Desktop>().extension_game_id = None;
    }
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::centered(window_size, cx)),
        focus: true,
        is_resizable: false,
        window_background: WindowBackgroundAppearance::Transparent,
        window_decorations: Some(WindowDecorations::Client),
        ..Default::default()
    };
    match cx.open_window(options, |_, cx| {
        let observed_panel = panel.clone();
        let view = cx.new(|_| crate::app::ExtensionGameWindow {
            panel,
            game,
            _panel_subscription: None,
        });
        let weak = view.downgrade();
        let subscription = cx.observe(&observed_panel, move |_, cx| {
            if let Some(view) = weak.upgrade() {
                view.update(cx, |_, cx| cx.notify());
            }
        });
        view.update(cx, |this, _| {
            this._panel_subscription = Some(subscription);
        });
        view
    }) {
        Ok(handle) => {
            let window_id = handle.window_id();
            let subscription = cx.on_window_closed(move |cx| {
                let still_open = cx
                    .windows()
                    .iter()
                    .any(|window| window.window_id() == window_id);
                if still_open {
                    return;
                }
                let desktop = cx.global_mut::<Desktop>();
                if desktop.extension_game_id == Some(window_id) {
                    if desktop.extension_game_key == Some(crate::types::AppKey::Farm) {
                        let panel = desktop.model.clone();
                        cx.defer(move |cx| {
                            panel.update(cx, |panel, _| panel.farm_ui.return_to_garden())
                        });
                    }
                    let desktop = cx.global_mut::<Desktop>();
                    desktop.extension_game = None;
                    desktop.extension_game_key = None;
                    desktop.extension_game_id = None;
                    desktop.extension_close_subscription = None;
                    // Re-show the existing panel after the standalone window
                    // closes. This is a no-op when the panel was not mapped.
                    cx.defer(super::show_panel);
                }
            });
            let desktop = cx.global_mut::<Desktop>();
            desktop.extension_game = Some(handle);
            desktop.extension_game_key = Some(game);
            desktop.extension_game_id = Some(window_id);
            desktop.extension_close_subscription = Some(subscription);
        }
        Err(error) => eprintln!("无法打开扩展游戏窗口：{error}"),
    }
}
