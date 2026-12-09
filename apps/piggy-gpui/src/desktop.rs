use crate::*;
use std::ffi::OsString;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Desktop,
    Panel,
    Pet,
}

#[derive(Debug)]
pub(crate) struct Launch {
    mode: Mode,
    open_panel: bool,
    pub save_dir: Option<PathBuf>,
}

impl Launch {
    pub(crate) fn parse(
        args: impl IntoIterator<Item = OsString>,
        legacy: bool,
    ) -> Result<Option<Self>, String> {
        let mut mode = None;
        let mut open_panel = false;
        let mut save_dir = None;
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--help" | "-h") => return Ok(None),
                Some("--panel-only" | "--pet-only") => {
                    let next = if arg == "--panel-only" {
                        Mode::Panel
                    } else {
                        Mode::Pet
                    };
                    if mode.is_some_and(|mode| mode != next) {
                        return Err("--panel-only 与 --pet-only 只能选一个".into());
                    }
                    mode = Some(next);
                }
                Some("--open-panel") => open_panel = true,
                Some("--save-dir") => {
                    let path = args
                        .next()
                        .filter(|s| !s.is_empty() && !s.to_string_lossy().starts_with("--"));
                    save_dir = Some(PathBuf::from(path.ok_or("--save-dir 需要目录路径")?));
                }
                _ => return Err(format!("无法识别的选项：{}", arg.to_string_lossy())),
            }
        }
        let mode = mode.unwrap_or(if legacy { Mode::Panel } else { Mode::Desktop });
        if open_panel && mode == Mode::Pet {
            return Err("--pet-only 与 --open-panel 只能选一个".into());
        }
        Ok(Some(Self {
            mode,
            open_panel,
            save_dir,
        }))
    }

    fn show_pet(&self) -> bool {
        self.mode != Mode::Panel
    }

    fn show_panel(&self) -> bool {
        self.mode == Mode::Panel || self.open_panel
    }
}

struct Desktop {
    model: Entity<PiggyPanel>,
    panel: Option<gpui::WindowHandle<PiggyPanel>>,
    panel_only: bool,
    panel_allowed: bool,
    fonts_loaded: bool,
}

impl gpui::Global for Desktop {}

pub(crate) fn start(launch: Launch, model: Entity<PiggyPanel>, cx: &mut App) {
    cx.set_global(Desktop {
        model: model.clone(),
        panel: None,
        panel_only: launch.mode == Mode::Panel,
        panel_allowed: launch.mode != Mode::Pet,
        fonts_loaded: false,
    });
    model.update(cx, |model, cx| model.start_services(cx));
    if launch.show_pet() {
        crate::desktop_pet::open(&model, cx).expect("open desktop pet");
    }
    if launch.show_panel()
        || (launch.mode == Mode::Desktop && std::env::var_os("PIGGY_ROOM_AUTO").is_some())
    {
        show_panel(cx);
    }
    cx.on_app_quit(move |cx| {
        mark_update_clean_exit();
        model.update(cx, |state, _| state.runtime_3d = Default::default());
        async {}
    })
    .detach();
    cx.on_window_closed(|cx| {
        if cx.windows().is_empty() {
            cx.quit();
        }
    })
    .detach();

    cx.spawn(async move |cx| {
        loop {
            Timer::after(Duration::from_millis(200)).await;
            let actions = tray::take_actions();
            if actions.is_empty() {
                continue;
            }
            if cx
                .update(|cx| {
                    for action in actions {
                        match action {
                            tray::TrayAction::Show => show_panel(cx),
                            tray::TrayAction::Hide => hide_panel(cx),
                            tray::TrayAction::Quit => cx.quit(),
                        }
                    }
                })
                .is_err()
            {
                break;
            }
        }
    })
    .detach();
}

pub(crate) fn toggle_panel(cx: &mut App) {
    let desktop = cx.global::<Desktop>();
    if desktop
        .panel
        .is_some_and(|panel| cx.windows().contains(&panel.into()))
    {
        hide_panel(cx);
    } else {
        show_panel(cx);
    }
}

fn hide_panel(cx: &mut App) {
    let desktop = cx.global::<Desktop>();
    let Some(panel) = desktop.panel else { return };
    let panel_only = desktop.panel_only;
    let _ = panel.update(cx, |model, window, _| {
        if panel_only {
            model.platform.window.hide(window);
        } else {
            window.remove_window();
        }
    });
}

fn show_panel(cx: &mut App) {
    let desktop = cx.global::<Desktop>();
    if !desktop.panel_allowed {
        return;
    }
    let panel_only = desktop.panel_only;
    let model = desktop.model.clone();
    if let Some(panel) = desktop.panel
        && panel
            .update(cx, |model, window, _| {
                if panel_only {
                    model.platform.window.show(window);
                } else {
                    window.activate_window();
                }
            })
            .is_ok()
    {
        return;
    }
    if !cx.global::<Desktop>().fonts_loaded {
        cx.global_mut::<Desktop>().fonts_loaded = true;
        if std::env::var_os("PIGGY_NO_EMOJI_FONT").is_none()
            && let Err(error) = cx
                .text_system()
                .add_fonts(vec![Cow::Borrowed(
                    include_bytes!("../assets/NotoColorEmoji.ttf") as &[u8],
                )])
        {
            eprintln!("failed to load bundled emoji font: {error}");
        }
    }

    let (saved_position, width, height) = {
        let state = model.read(cx);
        (
            state.save.as_ref().and_then(|save| {
                Some((
                    save.pig.get("windowX")?.as_i64()? as i32,
                    save.pig.get("windowY")?.as_i64()? as i32,
                ))
            }),
            state.panel_width(),
            state.height_for(),
        )
    };
    let coordinate = |name| std::env::var(name).ok().and_then(|v| v.parse::<f32>().ok());
    let (env_x, env_y) = (coordinate("PIGGY_X"), coordinate("PIGGY_Y"));
    let (saved_x, saved_y) = saved_position.unwrap_or((100, 100));
    let (x, y) = platform::PlatformKind::detect().initial_window_origin(
        env_x.unwrap_or(saved_x as f32),
        env_y.unwrap_or(saved_y as f32),
    );
    let result = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(x), px(y)),
                size(px(width), px(height)),
            ))),
            titlebar: None,
            is_resizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            window_decorations: Some(WindowDecorations::Client),
            app_id: Some("piggy-panel".into()),
            ..Default::default()
        },
        |window, cx| {
            window.set_window_title("小猪面板");
            window.request_decorations(WindowDecorations::Client);
            model.update(cx, |state, cx| {
                state.focus_lost_hooked = false;
                state.watch_window_bounds(window, cx);
            });
            model
        },
    );
    match result {
        Ok(panel) => {
            cx.global_mut::<Desktop>().panel = Some(panel);
            if platform::PlatformKind::detect() == platform::PlatformKind::X11 {
                cx.spawn(async move |cx| {
                    Timer::after(Duration::from_millis(120)).await;
                    let _ = panel.update(cx, |_, window, _| {
                        if let Some(x11) =
                            desktop_x11::PetX11::find("piggy-panel", window.scale_factor())
                        {
                            x11.move_to(x11.pixels(x), x11.pixels(y), width, height);
                        }
                    });
                })
                .detach();
            } else if env_x.is_none()
                && env_y.is_none()
                && let Some((x, y)) = saved_position
            {
                platform::restore_position(x, y);
            }
        }
        Err(error) => eprintln!("小猪面板打不开：{error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
