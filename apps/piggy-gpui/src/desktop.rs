use crate::desktop_pet::FloatingSpeech;
use crate::desktop_placement::{
    PanelEdge, Rect, ScreenAnchor, panel_window_bounds, should_correct_panel_geometry,
};
use crate::*;
use std::ffi::OsString;

#[cfg(target_os = "linux")]
pub(crate) fn native_window(window: &Window, _cx: &App, class: &str) -> Option<NativeWindow> {
    NativeWindow::find(class, window.platform_scale_factor())
}

#[cfg(windows)]
pub(crate) fn native_window(window: &Window, cx: &App, _class: &str) -> Option<NativeWindow> {
    NativeWindow::new(window, cx)
}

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

    pub(crate) fn show_pet(&self) -> bool {
        self.mode != Mode::Panel
    }

    fn show_panel(&self) -> bool {
        self.mode == Mode::Panel || self.open_panel
    }
}

struct Desktop {
    model: Entity<PiggyPanel>,
    panel: Option<gpui::WindowHandle<PiggyPanel>>,
    panel_visible: bool,
    speech: Option<gpui::WindowHandle<FloatingSpeech>>,
    panel_only: bool,
    panel_allowed: bool,
    fonts_loaded: bool,
    panel_font: Option<&'static str>,
    attachment: Option<PetAttachment>,
    open_pending: bool,
    opening: bool,
    native_panel: Option<NativeWindow>,
    last_panel_layout: Option<Rect>,
    panel_edge: Option<PanelEdge>,
    last_requested_size: Option<gpui::Size<gpui::Pixels>>,
    menu_grab: bool,
    dragging_slider: bool,
    panel_input_size: Option<gpui::Size<gpui::Pixels>>,
    trace_attachment: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct PetAttachment {
    pub parent: gpui::AnyWindowHandle,
    pub anchor: Bounds<gpui::Pixels>,
    pub speech_anchor: Bounds<gpui::Pixels>,
    pub screen: Option<ScreenAnchor>,
    pub sprite_screen: Option<ScreenAnchor>,
}

fn panel_screen_anchor(
    panel_visible: bool,
    previous: Option<(Option<ScreenAnchor>, Option<ScreenAnchor>)>,
    screen: Option<ScreenAnchor>,
    sprite_screen: Option<ScreenAnchor>,
) -> Option<ScreenAnchor> {
    if panel_visible
        && let Some((previous_screen, Some(previous_sprite))) = previous
        && sprite_screen == Some(previous_sprite)
    {
        previous_screen
    } else {
        screen
    }
}

impl gpui::Global for Desktop {}

pub(crate) fn start(launch: Launch, model: Entity<PiggyPanel>, cx: &mut App) {
    cx.set_global(Desktop {
        model: model.clone(),
        panel: None,
        panel_visible: false,
        speech: None,
        panel_only: launch.mode == Mode::Panel,
        panel_allowed: launch.mode != Mode::Pet,
        fonts_loaded: false,
        panel_font: None,
        attachment: None,
        open_pending: false,
        opening: false,
        native_panel: None,
        last_panel_layout: None,
        panel_edge: None,
        last_requested_size: None,
        menu_grab: false,
        dragging_slider: false,
        panel_input_size: None,
        trace_attachment: std::env::var_os("PIGGY_TRACE_ATTACHMENT").is_some(),
    });
    load_fonts(cx);
    model.update(cx, |model, cx| model.start_services(cx));
    if launch.show_pet()
        && let Err(error) = crate::desktop_pet::open(&model, cx)
    {
        startup_error(&format!("小猪无法打开桌宠窗口：{error:#}"));
        #[cfg(windows)]
        tray::shutdown();
        cx.quit();
        return;
    }
    if model.read(cx).view.needs_name()
        || launch.show_panel()
        || (launch.mode == Mode::Desktop && std::env::var_os("PIGGY_ROOM_AUTO").is_some())
    {
        show_panel(cx);
    }
    cx.on_app_quit(move |cx| {
        #[cfg(windows)]
        tray::shutdown();
        mark_update_clean_exit();
        model.update(cx, |state, _| {
            #[cfg(windows)]
            state.panel_lock.cleanup();
            state.online.disconnect();
            state.work_events = Default::default();
            state.runtime_3d = Default::default();
        });
        async {}
    })
    .detach();
    cx.on_window_closed(|cx| {
        let windows = cx.windows();
        if windows.is_empty() {
            cx.quit();
        } else if let Some(panel) = cx.global::<Desktop>().panel
            && !windows.contains(&panel.into())
        {
            // Mutter sends popup_done instead of pointer-up on an
            // overshoot. The gesture began on a slider, not outside.
            if cx.global::<Desktop>().dragging_slider {
                cx.global_mut::<Desktop>().open_pending = true;
            }
            // Keep the slot occupied until GPUI destroys the xdg_popup.
            cx.defer(move |cx| {
                let desktop = cx.global_mut::<Desktop>();
                if desktop.panel == Some(panel) {
                    desktop.panel = None;
                    desktop.native_panel = None;
                    let pending = desktop.open_pending;
                    let model = desktop.model.clone();
                    model.update(cx, |_, cx| cx.notify());
                    if pending {
                        show_panel(cx);
                    }
                }
            });
        }
    })
    .detach();

    cx.spawn(async move |cx| {
        loop {
            Timer::after(Duration::from_millis(200)).await;
            if cx
                .update(|cx| {
                    let model = cx.global::<Desktop>().model.clone();
                    model.update(cx, |state, cx| state.poll_work_events(cx));
                })
                .is_err()
            {
                break;
            }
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

pub(crate) fn pet_panel_open(cx: &App) -> bool {
    let desktop = cx.global::<Desktop>();
    desktop.open_pending
        || (desktop.panel_visible
            && desktop
                .panel
                .is_some_and(|panel| cx.windows().contains(&panel.into())))
}

pub(crate) fn has_desktop_pet(cx: &App) -> bool {
    cx.try_global::<Desktop>()
        .is_some_and(|desktop| !desktop.panel_only)
}

pub(crate) fn toggle_panel(cx: &mut App) {
    if pet_panel_open(cx) {
        hide_panel(cx);
    } else {
        show_panel(cx);
    }
}

// Changing the grab requires remapping the Wayland popup.
pub(crate) fn refresh_dismissal(cx: &mut App) {
    if panel_is_attached(cx) && platform::PlatformKind::detect() == platform::PlatformKind::Wayland
    {
        cx.defer(|cx| {
            hide_panel(cx);
            show_panel(cx);
        });
    }
}

pub(crate) fn hide_panel(cx: &mut App) {
    let desktop = cx.global_mut::<Desktop>();
    desktop.open_pending = false;
    let keep_x11_window =
        !desktop.panel_only && platform::PlatformKind::detect() == platform::PlatformKind::X11;
    desktop.panel_visible = false;
    desktop.dragging_slider = false;
    desktop.menu_grab = false;
    desktop.native_panel = None;
    desktop.last_panel_layout = None;
    desktop.panel_edge = None;
    desktop.last_requested_size = None;
    desktop.panel_input_size = None;
    let Some(panel) = desktop.panel else { return };
    let panel_only = desktop.panel_only;
    let _ = panel.update(cx, |model, window, _| {
        if panel_only || keep_x11_window {
            if keep_x11_window {
                let _ = window.set_menu_grab(false);
            }
            model.platform.window.hide(window);
        } else {
            window.remove_window();
        }
    });
}

fn load_fonts(cx: &mut App) {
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

pub(crate) fn panel_font(cx: &App) -> Option<&'static str> {
    cx.global::<Desktop>().panel_font
}

/// The menu and speech share one popup slot. Destroy the previous
/// role before mapping the next one so input always goes to the right window.
pub(crate) fn sync_speech(next: Option<FloatingSpeech>, cx: &mut App) {
    let desktop = cx.global::<Desktop>();
    let Some(pet) = desktop.attachment else {
        return;
    };
    if let Some(handle) = desktop.speech {
        if !cx.windows().contains(&handle.into()) {
            cx.global_mut::<Desktop>().speech = None;
            sync_speech(next, cx);
        } else if let Some(next) = next {
            let _ = handle.update(cx, |view, window, cx| {
                if view.size() != next.size() {
                    window.resize(next.size());
                }
                *view = next;
                cx.notify();
            });
        } else {
            cx.global_mut::<Desktop>().speech = None;
            let _ = handle.update(cx, |_, window, _| window.remove_window());
        }
    } else if let Some(next) = next
        && desktop.panel.is_none()
        && !desktop.open_pending
        && !desktop.opening
    {
        let options = WindowOptions {
            anchored_popup: Some(gpui::AnchoredPopup {
                parent: pet.parent,
                anchor: pet.speech_anchor,
                grab: false,
            }),
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                Default::default(),
                next.size(),
            ))),
            titlebar: None,
            focus: false,
            is_resizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            window_decorations: Some(WindowDecorations::Client),
            ..Default::default()
        };
        match cx.open_window(options, |_, cx| cx.new(|_| next)) {
            Ok(handle) => cx.global_mut::<Desktop>().speech = Some(handle),
            Err(error) => eprintln!("打开小猪气泡失败：{error}"),
        }
    }
}

// Let the pet publish its post-import anchor after committing its new size.
pub(crate) fn reopen_after_import(cx: &mut App) {
    let desktop = cx.global_mut::<Desktop>();
    if desktop.panel.is_none() && desktop.attachment.is_some_and(|pet| pet.screen.is_none()) {
        desktop.attachment = None;
    }
    show_panel(cx);
}

pub(crate) fn show_panel(cx: &mut App) {
    let desktop = cx.global::<Desktop>();
    if !desktop.panel_allowed || desktop.opening {
        return;
    }
    if desktop.speech.is_some() {
        sync_speech(None, cx);
        cx.defer(show_panel);
        return;
    }
    let panel_only = desktop.panel_only;
    let mut attachment = desktop.attachment;
    let existing_panel = desktop.panel;
    let model = desktop.model.clone();
    let initial_scale =
        if platform::PlatformKind::detect() == platform::PlatformKind::X11 && !panel_only {
            let (refreshed, scale) = refresh_x11_attachment(attachment, cx);
            attachment = refreshed.or(attachment);
            scale
        } else {
            None
        };
    if let Some(panel) = existing_panel {
        cx.global_mut::<Desktop>().panel_visible = true;
        if initial_scale.is_some() {
            layout_native_panel(cx);
        }
        // A busy window must not be mistaken for a closed window.
        if !cx.windows().contains(&panel.into()) {
            let desktop = cx.global_mut::<Desktop>();
            desktop.panel_visible = false;
            desktop.open_pending = true;
            return;
        }
        let _ = panel.update(cx, |model, window, cx| {
            model.resize_panel(window, cx);
            if panel_only {
                model.platform.window.show(window);
            } else if platform::PlatformKind::detect() == platform::PlatformKind::X11 {
                model.platform.window.show(window);
            } else if platform::PlatformKind::detect() != platform::PlatformKind::Wayland {
                window.activate_window();
            }
        });
        if platform::PlatformKind::detect() == platform::PlatformKind::X11 {
            // Restore the panel's shaped bounding/input regions after showing
            // a shape-hidden client window.
            layout_native_panel(cx);
        }
        cx.global_mut::<Desktop>().panel_visible = true;
        return;
    }
    if !panel_only && attachment.is_none() {
        cx.global_mut::<Desktop>().open_pending = true;
        return;
    }
    cx.global_mut::<Desktop>().open_pending = false;
    let (saved_position, width, height) = {
        let state = model.read(cx);
        (
            state.save.as_ref().and_then(|save| {
                Some((
                    save.pig.get("windowX")?.as_i64()? as i32,
                    save.pig.get("windowY")?.as_i64()? as i32,
                ))
            }),
            f32::from(state.panel_size().width),
            f32::from(state.panel_size().height),
        )
    };
    let coordinate = |name| std::env::var(name).ok().and_then(|v| v.parse::<f32>().ok());
    let (env_x, env_y) = (coordinate("PIGGY_X"), coordinate("PIGGY_Y"));
    let (saved_x, saved_y) = saved_position.unwrap_or((100, 100));
    let platform = platform::PlatformKind::detect();
    let (fallback_x, fallback_y) = platform.initial_window_origin(
        env_x.unwrap_or(saved_x as f32),
        env_y.unwrap_or(saved_y as f32),
    );
    let initial_scale =
        initial_scale.and_then(|scale| attachment.and_then(|pet| pet.screen.map(|a| (a, scale))));
    let (x, y, window_width, window_height, initial_layout) = initial_scale.map_or(
        (fallback_x, fallback_y, width, height, None),
        |(anchor, scale)| {
            let (physical, logical, edge) = panel_window_bounds(anchor, width, height, scale, None);
            (
                logical.0,
                logical.1,
                logical.2,
                logical.3,
                Some((physical, edge)),
            )
        },
    );
    let anchored_popup = if platform == platform::PlatformKind::Wayland {
        attachment.map(|pet| gpui::AnchoredPopup {
            parent: pet.parent,
            anchor: pet.anchor,
            grab: model.read(cx).dismiss_on_outside(),
        })
    } else {
        None
    };
    cx.global_mut::<Desktop>().opening = true;
    let result = cx.open_window(
        WindowOptions {
            anchored_popup,
            kind: if !panel_only && (cfg!(windows) || platform == platform::PlatformKind::X11) {
                gpui::WindowKind::PopUp
            } else {
                gpui::WindowKind::Normal
            },
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(x), px(y)),
                size(px(window_width), px(window_height)),
            ))),
            titlebar: None,
            is_resizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            window_decorations: Some(WindowDecorations::Client),
            app_id: Some("piggy-panel".into()),
            ..Default::default()
        },
        |window, cx| {
            let _ = window.set_window_always_on_top(model.read(cx).view.always_on_top);
            window.set_content_scale(model.read(cx).panel_zoom());
            window.set_window_title("小猪面板");
            window.request_decorations(WindowDecorations::Client);
            model.update(cx, |state, cx| {
                state.focus_lost_hooked = false;
                // Reopening the same page keeps its measured height and scroll.
                // A changed route invalidates both in update_panel_transition.
                if panel_only {
                    state.watch_window_bounds(window, cx);
                }
            });
            model
        },
    );
    cx.global_mut::<Desktop>().opening = false;
    match result {
        Ok(panel) => {
            let desktop = cx.global_mut::<Desktop>();
            desktop.panel = Some(panel);
            desktop.panel_visible = true;
            desktop.native_panel = None;
            desktop.last_panel_layout = initial_layout.map(|(layout, _)| layout);
            desktop.panel_edge = initial_layout.map(|(_, edge)| edge);
            desktop.last_requested_size =
                initial_layout.map(|_| size(px(window_width), px(window_height)));
            desktop.menu_grab = false;
            desktop.dragging_slider = false;
            desktop.panel_input_size = None;
            if !panel_only {
                // A static pet also needs to swap popup speech for inline text.
                let model = desktop.model.clone();
                model.update(cx, |_, cx| cx.notify());
                if platform == platform::PlatformKind::X11 && initial_layout.is_some() {
                    layout_native_panel(cx);
                }
                #[cfg(target_os = "linux")]
                if platform == platform::PlatformKind::X11 {
                    cx.spawn(async move |cx| {
                        // X11 window managers may reparent the panel after it maps.
                        Timer::after(Duration::from_millis(80)).await;
                        let _ = cx.update(|cx| {
                            if cx.global::<Desktop>().panel == Some(panel) {
                                let desktop = cx.global::<Desktop>();
                                if let (Some(native), Some(layout)) =
                                    (desktop.native_panel.as_ref(), desktop.last_panel_layout)
                                    && should_correct_panel_geometry(native.panel_matches(layout))
                                {
                                    native.place_panel(layout);
                                } else if desktop.native_panel.is_none() {
                                    layout_native_panel(cx);
                                }
                                let _ = panel.update(cx, |state, window, cx| {
                                    sync_menu_grab(window, state, cx);
                                });
                            }
                        });
                    })
                    .detach();
                }
            } else if platform != platform::PlatformKind::Wayland {
                cx.spawn(async move |cx| {
                    Timer::after(Duration::from_millis(120)).await;
                    let _ = panel.update(cx, |_, window, cx| {
                        if let Some(native) = native_window(window, cx, "piggy-panel") {
                            native.move_to(native.pixels(x), native.pixels(y), width, height);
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
        Err(error) => {
            startup_error(&format!("小猪面板打不开：{error:#}"));
            if panel_only {
                cx.quit();
            }
        }
    }
}

#[cfg(target_os = "linux")]
fn refresh_x11_attachment(
    attachment: Option<PetAttachment>,
    cx: &mut App,
) -> (Option<PetAttachment>, Option<f32>) {
    let Some(attachment) = attachment else {
        return (None, None);
    };
    let Some(pet) = attachment
        .parent
        .downcast::<crate::desktop_pet::DesktopPet>()
    else {
        return (Some(attachment), None);
    };
    let Ok(Some((scale, actual_origin))) = attachment.parent.update(cx, |_, window, cx| {
        let native = native_window(window, cx, "piggy-pet")?;
        Some((window.platform_scale_factor(), native.origin()?))
    }) else {
        return (Some(attachment), None);
    };
    let Ok(corrected) = pet.update(cx, |pet, _, _| {
        pet.rebase_attachment(attachment, actual_origin)
    }) else {
        return (Some(attachment), None);
    };
    cx.global_mut::<Desktop>().attachment = Some(corrected);
    (
        Some(corrected),
        (scale.is_finite() && scale > 0.).then_some(scale),
    )
}

#[cfg(not(target_os = "linux"))]
fn refresh_x11_attachment(
    attachment: Option<PetAttachment>,
    _cx: &mut App,
) -> (Option<PetAttachment>, Option<f32>) {
    (attachment, None)
}

pub(crate) fn update_attachment(mut pet: PetAttachment, cx: &mut App) {
    let desktop = cx.global_mut::<Desktop>();
    if desktop.trace_attachment {
        eprintln!("PIGGY_ATTACHMENT {:?}", pet.anchor);
    }
    // Speech bubbles change the full interaction bounds, but must not move a
    // visible X11 panel when they appear or expire. Actual sprite motion or
    // scale changes still take the fresh avoidance bounds.
    pet.screen = panel_screen_anchor(
        desktop.panel_visible,
        desktop
            .attachment
            .map(|previous| (previous.screen, previous.sprite_screen)),
        pet.screen,
        pet.sprite_screen,
    );
    let previous = desktop.attachment.replace(pet);
    if previous.and_then(|pet| pet.screen) != pet.screen {
        desktop.last_panel_layout = None;
    }
    let first_attachment = previous.is_none();
    if first_attachment && desktop.open_pending {
        cx.spawn(async move |cx| {
            // The parent must have committed its initial buffer before the
            // compositor can map a popup opened by --open-panel.
            Timer::after(Duration::from_millis(80)).await;
            let _ = cx.update(|cx| {
                if cx.global::<Desktop>().open_pending {
                    show_panel(cx);
                }
            });
        })
        .detach();
        return;
    }
    if let Some(handle) = desktop.speech {
        let _ = handle.update(cx, |_, window, _| {
            window.set_popup_anchor(pet.speech_anchor)
        });
        return;
    }
    let Some(panel) = desktop.panel else { return };
    if desktop.panel_only || !desktop.panel_visible {
        return;
    }
    if pet.screen.is_some() {
        layout_native_panel(cx);
    } else {
        let _ = panel.update(cx, |_, window, _| window.set_popup_anchor(pet.anchor));
    }
}

fn layout_native_panel(cx: &mut App) {
    let desktop = cx.global::<Desktop>();
    if !desktop.panel_visible {
        return;
    }
    if let (Some(panel), Some(anchor)) =
        (desktop.panel, desktop.attachment.and_then(|pet| pet.screen))
    {
        let needs_window = desktop.native_panel.is_none();
        let Ok((native, requested, above, _radius)) = panel.update(cx, |state, window, cx| {
            (
                needs_window
                    .then(|| native_window(window, cx, "piggy-panel"))
                    .flatten(),
                state.panel_size(),
                state.view.always_on_top,
                theme::RADIUS_CARD * state.panel_zoom(),
            )
        }) else {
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
        let (layout, edge) = anchor.panel(
            native.pixels(f32::from(requested.width)),
            native.pixels(f32::from(requested.height)),
            desktop.panel_edge,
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
            if desktop.menu_grab && (layout_changed || needs_window) {
                native.menu_backdrop(true, layout, anchor.pet);
            }
        }
    }
}

impl PiggyPanel {
    pub(crate) fn dismiss_on_outside(&self) -> bool {
        !self.importing && self.view.click_outside && !self.view.needs_name()
    }

    pub(crate) fn resize_panel(&self, window: &mut Window, cx: &mut Context<Self>) {
        let desired = self.panel_size();
        if let Some(desktop) = cx.try_global::<Desktop>()
            && !desktop.panel_only
            && desktop.attachment.is_some_and(|pet| pet.screen.is_some())
        {
            // X11 must position and size the mapped child in a single
            // ConfigureWindow request. A size-only request lets the window
            // manager relocate it before the anchored layout arrives.
            sync_panel_size(window, self, cx);
        } else {
            window.resize(desired);
        }
    }
}

pub(crate) fn slider_drag(active: bool, cx: &mut App) {
    let desktop = cx.global_mut::<Desktop>();
    desktop.dragging_slider = active && desktop.attachment.is_some_and(|p| p.screen.is_none());
}

pub(crate) fn sync_menu_grab(window: &Window, state: &PiggyPanel, cx: &mut App) {
    let desktop = cx.global_mut::<Desktop>();
    if !desktop.panel_visible {
        return;
    }
    if !desktop.panel_only
        && platform::PlatformKind::detect() == platform::PlatformKind::X11
        && desktop.menu_grab != state.dismiss_on_outside()
        && window.set_menu_grab(state.dismiss_on_outside())
    {
        desktop.menu_grab = state.dismiss_on_outside();
        #[cfg(target_os = "linux")]
        if let (Some(native), Some(layout), Some(anchor)) = (
            desktop.native_panel.as_mut(),
            desktop.last_panel_layout,
            desktop.attachment.and_then(|pet| pet.screen),
        ) {
            native.menu_backdrop(desktop.menu_grab, layout, anchor.pet);
        }
    }
}

pub(crate) fn sync_panel_level(above: bool, window: &Window, cx: &mut App) {
    let desktop = cx.global::<Desktop>();
    if desktop.panel_only
        && desktop.native_panel.is_none()
        && platform::PlatformKind::detect() != platform::PlatformKind::Wayland
    {
        let native = native_window(window, cx, "piggy-panel");
        cx.global_mut::<Desktop>().native_panel = native;
    }
    let desktop = cx.global_mut::<Desktop>();
    if let Some(panel) = &mut desktop.native_panel {
        #[cfg(windows)]
        if panel.update_scale(window) {
            desktop.last_panel_layout = None;
            desktop.last_requested_size = None;
        }
        panel.sync_level(above);
    }
}

pub(crate) fn sync_panel_size(
    window: &mut Window,
    state: &PiggyPanel,
    cx: &mut Context<PiggyPanel>,
) {
    let desktop = cx.global_mut::<Desktop>();
    let requested = state.panel_size();
    if desktop.panel_only || desktop.attachment.is_none_or(|pet| pet.screen.is_none()) {
        // A background settlement or timer may change page height without a click.
        // Request each size once: a compositor can legitimately constrain a popup.
        if desktop.last_requested_size.replace(requested) != Some(requested)
            // A pending popup reposition can differ from the last configured
            // viewport. Always replace that pending target, even on a resize back.
            && (!desktop.panel_only || window.platform_size() != requested)
            && !window.is_fullscreen()
        {
            window.resize(requested);
        }
        return;
    }
    if desktop.last_requested_size != Some(requested) {
        desktop.last_requested_size = Some(requested);
        let handle = window.window_handle();
        cx.defer(move |cx| {
            if cx.global::<Desktop>().panel.map(Into::into) == Some(handle) {
                layout_native_panel(cx);
            }
        });
    }
}

pub(crate) fn panel_is_attached(cx: &App) -> bool {
    cx.try_global::<Desktop>()
        .is_some_and(|desktop| desktop.attachment.is_some())
}

pub(crate) fn skip_x11_panel_open_motion(cx: &App) -> bool {
    platform::PlatformKind::detect() == platform::PlatformKind::X11
        && cx.try_global::<Desktop>().is_some()
}

pub(crate) fn close_panel_if_group_inactive(panel: gpui::AnyWindowHandle, cx: &mut App) {
    let desktop = cx.global::<Desktop>();
    if desktop.panel.map(Into::into) != Some(panel) || !desktop.model.read(cx).dismiss_on_outside()
    {
        return;
    }
    let active = cx.active_window();
    if active.is_some()
        && (active == desktop.attachment.map(|pet| pet.parent)
            || active == desktop.panel.map(Into::into))
    {
        return;
    }
    hide_panel(cx);
}

pub(crate) fn shape_panel_input(window: &Window, cx: &mut App) {
    if platform::PlatformKind::detect() == platform::PlatformKind::X11 || !panel_is_attached(cx) {
        return;
    }
    let desktop = cx.global_mut::<Desktop>();
    let size = window.platform_size();
    if desktop.panel_input_size == Some(size) {
        return;
    }
    desktop.panel_input_size = Some(size);
    let regions: Vec<_> = desktop_shape::rounded_rows(
        f32::from(size.width).round() as i32,
        f32::from(size.height).round() as i32,
        (theme::RADIUS_CARD * window.scale_factor() / window.platform_scale_factor()).round()
            as i32,
    )
    .into_iter()
    .map(|rect| {
        Bounds::new(
            point(px(f32::from(rect.x)), px(f32::from(rect.y))),
            gpui::size(px(f32::from(rect.width)), px(f32::from(rect.height))),
        )
    })
    .collect();
    window.set_input_region(&regions);
}

#[cfg(test)]
mod tests {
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
}
