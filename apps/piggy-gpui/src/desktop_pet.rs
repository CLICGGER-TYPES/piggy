use crate::desktop_visuals::{Rect, activity_progress, burst, dress_overlays};
use crate::pages::skin_art::{self, Pose};
use crate::*;
use chrono::Timelike;
use gpui::{MouseButton, ObjectFit, Pixels, Point, Render, Subscription, img};
use piggy_core::dialogue::event_line;
use piggy_core::motion::{PetMotion, PetMotionState};
use piggy_core::voice::VoiceEvent;
use std::collections::HashMap;
use std::sync::Arc;

const WIDTH: f32 = 254.0;
const HEIGHT: f32 = 280.0;
const PIG_SIZE: f32 = 144.0;
const BASELINE: f32 = 258.0;
const INITIAL_POSITION: (i32, i32) = (455, 135);
const REACTION_TIME: Duration = Duration::from_secs(3);
const MOTION_TIME: Duration = Duration::from_millis(1500);

pub(crate) struct PetFeedback {
    state: PetMotionState,
    line: String,
    started: Instant,
    effect: Option<sound::Effect>,
}

pub(crate) struct DesktopPet {
    model: Entity<PiggyPanel>,
    _observe: Subscription,
    started: Instant,
    last_feedback: Option<Instant>,
    motion: PetMotion,
    press: Option<Press>,
    x11: Option<desktop_x11::PetX11>,
    art_cache: HashMap<(String, bool), SkinMask>,
    art_extent: u32,
    fly_until: Option<Instant>,
    last_input: Option<(gpui::ImageId, i32, i32)>,
    walk_offset: i32,
    walk_at: u64,
    walking_to: i32,
}

struct Press {
    local: Point<Pixels>,
    pointer: Option<(i32, i32)>,
    origin: Option<(i32, i32)>,
    moved: bool,
    new_origin: Option<(i32, i32)>,
}

struct SkinMask {
    image: Arc<gpui::RenderImage>,
    rows: Vec<x11rb::protocol::xproto::Rectangle>,
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
}

fn position(save: Option<&NativeSave>) -> Option<(i32, i32)> {
    let pig = &save?.pig;
    let x = pig.get("desktopPetX")?.as_i64()?;
    let y = pig.get("desktopPetY")?.as_i64()?;
    Some((i32::try_from(x).ok()?, i32::try_from(y).ok()?))
}

pub(crate) fn open(model: &Entity<PiggyPanel>, cx: &mut App) -> gpui::Result<()> {
    let saved = position(model.read(cx).save.as_ref());
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(WIDTH), px(HEIGHT)),
            ))),
            titlebar: None,
            focus: false,
            is_resizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            window_decorations: Some(WindowDecorations::Client),
            app_id: Some("piggy-pet".into()),
            ..Default::default()
        },
        |window, cx| {
            window.set_window_title("桌面小猪");
            window.request_decorations(WindowDecorations::Client);
            window.on_window_should_close(cx, |_, cx| {
                cx.quit();
                true
            });
            let model = model.clone();
            cx.new(|cx| {
                let started = Instant::now();
                let observe = cx.observe(&model, |_: &mut DesktopPet, _, cx| cx.notify());
                cx.spawn_in(window, async move |view, cx| {
                    let mut frame_interval = Duration::from_millis(40);
                    loop {
                        Timer::after(frame_interval).await;
                        let Ok(interval) = view.update_in(cx, |pet, window, cx| {
                            if pet.x11.is_none()
                                && started.elapsed() < Duration::from_secs(2)
                                && let Some(x11) =
                                    desktop_x11::PetX11::find("piggy-pet", window.scale_factor())
                            {
                                let (x, y) = saved.unwrap_or((
                                    x11.pixels(INITIAL_POSITION.0 as f32),
                                    x11.pixels(INITIAL_POSITION.1 as f32),
                                ));
                                x11.move_to(x, y, WIDTH, HEIGHT);
                                pet.x11 = Some(x11);
                            }
                            // A shaped X11 window can move out from under
                            // the pointer before GPUI sees the release.
                            if pet.press.as_ref().is_some_and(|press| press.moved)
                                && pet.x11.as_ref().is_some_and(|x11| x11.drag_released())
                            {
                                pet.finish_drag(cx);
                            }
                            cx.notify();
                            let view = &pet.model.read(cx).view;
                            Duration::from_millis(if view.quiet || view.anim_intensity <= 50 {
                                80
                            } else {
                                40
                            })
                        }) else {
                            break;
                        };
                        frame_interval = interval;
                    }
                })
                .detach();
                DesktopPet::new(model, observe, started)
            })
        },
    )?;
    Ok(())
}

impl DesktopPet {
    fn new(model: Entity<PiggyPanel>, observe: Subscription, started: Instant) -> Self {
        Self {
            model,
            _observe: observe,
            started,
            last_feedback: None,
            motion: PetMotion::default(),
            press: None,
            x11: None,
            art_cache: HashMap::new(),
            art_extent: 0,
            fly_until: None,
            last_input: None,
            walk_offset: 0,
            walk_at: 0,
            walking_to: 1,
        }
    }

    fn begin_drag(&mut self, position: Point<Pixels>) {
        self.press = Some(Press {
            local: position,
            pointer: self.x11.as_ref().and_then(|x11| x11.pointer()),
            origin: self.x11.as_ref().and_then(|x11| x11.origin()),
            moved: false,
            new_origin: None,
        });
    }

    fn drag(&mut self, event: &gpui::MouseMoveEvent, window: &Window) {
        let Some(press) = self.press.as_mut() else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            return;
        }
        if let Some(x11) = &self.x11
            && let (Some(pointer), Some((x, y)), Some(current)) =
                (press.pointer, press.origin, x11.pointer())
        {
            let (dx, dy) = (current.0 - pointer.0, current.1 - pointer.1);
            if press.moved || dx.abs().max(dy.abs()) >= 5 {
                press.moved = true;
                press.new_origin = Some(x11.move_to(x + dx, y + dy, WIDTH, HEIGHT));
            }
        } else if !press.moved
            && (event.position.x - press.local.x)
                .abs()
                .max((event.position.y - press.local.y).abs())
                >= px(5.)
        {
            window.start_window_move();
            self.fly_until = Some(Instant::now() + Duration::from_millis(900));
            // Wayland owns the pointer grab for the rest of the move and
            // may consume the release instead of sending it to the pet.
            self.press = None;
        }
    }

    fn finish_drag(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(press) = self.press.take() else {
            return false;
        };
        if let Some((x, y)) = press.new_origin {
            self.model.update(cx, |state, cx| {
                state.persist_pet_position(x, y);
                cx.notify();
            });
        }
        if press.moved {
            self.fly_until = Some(Instant::now() + Duration::from_millis(600));
        }
        !press.moved
    }

    fn walk(&mut self, elapsed: Duration, enabled: bool) -> bool {
        let second = elapsed.as_secs();
        let active = enabled && self.press.is_none() && (6..9).contains(&(second % 14));
        if active && let Some(x11) = &self.x11 {
            let tick = (elapsed.as_millis() / 80) as u64;
            if tick != self.walk_at
                && let Some((x, y)) = x11.origin()
            {
                self.walk_at = tick;
                let (next, _) = x11.move_to(x + self.walking_to * x11.pixels(2.), y, WIDTH, HEIGHT);
                if next == x {
                    self.walking_to *= -1;
                }
            }
        }
        let direction = if (second / 14).is_multiple_of(2) {
            1
        } else {
            -1
        };
        self.walk_offset = if active && self.x11.is_none() {
            let phase = (elapsed.as_secs_f32() % 14. - 6.) / 3.;
            (direction as f32 * (phase * std::f32::consts::PI).sin() * 20.) as i32
        } else {
            0
        };
        active
    }
}

fn placed((x, y, width, height): Rect) -> Div {
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(width))
        .h(px(height))
}

fn pill(bounds: Rect) -> Div {
    placed(bounds)
        .rounded(px(16.))
        .border_1()
        .border_color(rgb(0xe5d2b7))
        .bg(rgb(0xfaf7f0))
        .text_color(rgb(0x7b6b58))
        .flex()
        .items_center()
        .justify_center()
}

pub(crate) fn paper_box(edge: f32) -> Div {
    div()
        .relative()
        .size(px(edge))
        .flex()
        .items_center()
        .justify_center()
        .child(box_shadow(edge))
        .child(emoji_span("📦", edge * 0.86))
}

fn box_shadow(edge: f32) -> Div {
    div()
        .absolute()
        .bottom(px(edge * 0.11))
        .left(px(edge * 0.17))
        .w(px(edge * 0.66))
        .h(px(edge * 0.12))
        .rounded_full()
        .shadow(vec![gpui::BoxShadow {
            color: gpui::rgba(0x59402744).into(),
            offset: point(px(0.), px(3.)),
            blur_radius: px(edge * 0.12),
            spread_radius: px(0.),
        }])
}

fn bubble_bounds(text: &str, center: f32, bottom: f32, text_size: f32) -> Rect {
    let text_width = text
        .chars()
        .map(|ch| if ch.is_ascii() { 0.6 } else { 1.05 })
        .sum::<f32>()
        * text_size;
    let width = (text_width + 28.).clamp(86., WIDTH - 24.);
    let lines = (text_width / (width - 24.)).ceil().max(1.);
    let height = (lines * text_size * 1.35 + 12.).ceil();
    (
        (center - width / 2.).clamp(4., WIDTH - 4. - width),
        (bottom - height).max(4.),
        width,
        height,
    )
}

fn particles(
    effect: sound::Effect,
    age: Duration,
    intensity: f32,
    center: f32,
    top: f32,
) -> Vec<(&'static str, Rect, f32)> {
    let phase = age.as_secs_f32() / 1.15;
    if intensity <= 0. || phase >= 1. {
        return Vec::new();
    }
    let glyphs = burst(effect);
    let count = if intensity < 0.75 {
        glyphs.len().min(2)
    } else {
        glyphs.len()
    };
    glyphs
        .iter()
        .take(count)
        .enumerate()
        .map(|(index, &glyph)| {
            let angle = index as f32 * 2.4;
            let x = center + angle.cos() * (24. + 49. * phase);
            let y = top + 23. + angle.sin() * 14. - phase * (22. + 34. * intensity);
            (
                glyph,
                (x - 10., y.max(4.), 20., 20.),
                (1. - phase).min(0.48) / 0.48,
            )
        })
        .collect()
}

impl SkinMask {
    fn box_emoji(window: &Window, extent: u32) -> Option<Self> {
        let glyph = "📦";
        let font_size = px(128.);
        let text = window.text_system();
        let layout = text.layout_line(
            glyph,
            font_size,
            &[gpui::TextRun {
                len: glyph.len(),
                font: gpui::font(piggy_ui::components::EMOJI_FONT),
                color: gpui::white(),
                background_color: None,
                underline: None,
                strikethrough: None,
            }],
            None,
        );
        let run = layout.runs.first()?;
        let glyph = run.glyphs.first()?;
        if !glyph.is_emoji {
            return None;
        }
        let (size, mut bgra) = text
            .rasterize_emoji(run.font_id, glyph.id, font_size)
            .ok()?;
        for pixel in bgra.chunks_exact_mut(4) {
            pixel.swap(0, 2);
        }
        let rgba = image::RgbaImage::from_raw(size.width.0 as u32, size.height.0 as u32, bgra)?;
        Some(Self::from_image(rgba.into(), extent))
    }

    fn load(key: &str, facing_left: bool, extent: u32) -> Self {
        let decoded = skin_art::asset_bytes(key)
            .and_then(|bytes| image::load_from_memory(bytes).ok())
            .or_else(|| custom_skin_path(key).and_then(|path| image::open(path).ok()))
            .unwrap_or_else(|| {
                image::load_from_memory(skin_art::bytes("default").expect("bundled pig"))
                    .expect("bundled pig decodes")
            });
        let decoded = if facing_left {
            decoded.fliph()
        } else {
            decoded
        };
        Self::from_image(decoded, extent)
    }

    fn from_image(decoded: image::DynamicImage, extent: u32) -> Self {
        let rows = desktop_x11::image_rows(&decoded, extent);
        let left = rows.iter().map(|row| row.x).min().map_or(0., f32::from);
        let top = rows.first().map_or(0., |row| f32::from(row.y));
        let right = rows
            .iter()
            .map(|row| i32::from(row.x) + i32::from(row.width))
            .max()
            .unwrap_or(extent as i32) as f32;
        let bottom = rows
            .last()
            .map_or(extent as f32, |row| f32::from(row.y) + 1.);
        let mut bgra = decoded.into_rgba8();
        for pixel in bgra.chunks_exact_mut(4) {
            pixel.swap(0, 2);
        }
        let image = Arc::new(gpui::RenderImage::new(vec![image::Frame::new(bgra)]));
        Self {
            image,
            rows,
            left,
            right,
            top,
            bottom,
        }
    }
}

impl Render for DesktopPet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = self.started.elapsed();
        let model = self.model.read(cx);
        let view = &model.view;
        let boxed = !view.hatched;
        let dead = view.dead;
        let quiet = view.quiet;
        let intensity = f32::from(view.anim_intensity) / 100.;
        let progress = activity_progress(view, &model.pomodoro, now_ms());
        let sick = !boxed && !dead && (view.needed_cure.is_some() || view.health <= 1);
        let sleeping = model.save.as_ref().is_some_and(|save| {
            save.pig["sleeping"].as_bool() == Some(true)
                || save.pig["energy"]
                    .as_f64()
                    .is_some_and(|energy| energy <= 0.2)
        }) || ((0..6).contains(&Local::now().hour()) && !view.needs_name());
        let feedback = model
            .desktop_feedback
            .as_ref()
            .filter(|feedback| feedback.started.elapsed() < REACTION_TIME);
        if let Some(feedback) = feedback
            && self.last_feedback != Some(feedback.started)
        {
            self.motion.react(
                feedback.state,
                now,
                MOTION_TIME.saturating_sub(feedback.started.elapsed()),
            );
            self.last_feedback = Some(feedback.started);
        }
        let effect = feedback.and_then(|feedback| {
            feedback
                .effect
                .map(|effect| (effect, feedback.started.elapsed()))
        });
        let celebration = model
            .desktop_celebration
            .map(|start| (sound::Effect::LevelUp, start.elapsed()));
        let walking = view.desktop_walk
            && !boxed
            && !dead
            && !view.needs_name()
            && !sleeping
            && !sick
            && progress.is_none()
            && intensity > 0.
            && feedback.is_none();
        let active = self.walk(now, walking);
        let frame = self.motion.advance(now, active, sleeping, sick);
        let age = frame.elapsed.as_secs_f32();
        let time = now.as_secs_f32();
        let phase = match frame.state {
            PetMotionState::Eat | PetMotionState::Play | PetMotionState::Bathe => 12.,
            PetMotionState::Walk => 14.,
            PetMotionState::Sleep | PetMotionState::Sick => 1.8,
            _ => 2.8,
        };
        let flying = self.press.as_ref().is_some_and(|press| press.moved)
            || self.fly_until.is_some_and(|until| until > Instant::now());
        let pose = match (frame.state, effect) {
            _ if flying && matches!(view.form.as_str(), "devil" | "pig-devil") => Pose::Fly,
            (PetMotionState::Play, Some((sound::Effect::Pet, _))) => Pose::Pet,
            (PetMotionState::Play, Some((sound::Effect::Hatch, _))) => Pose::Idle,
            (PetMotionState::Eat, _) => Pose::Eat,
            (PetMotionState::Bathe, _) => Pose::Bathe,
            (PetMotionState::Play, _) => Pose::Play,
            _ if progress.is_some() => progress.expect("active task").pose,
            (PetMotionState::Sleep | PetMotionState::Sick, _) => Pose::Sleep,
            (PetMotionState::Idle, _) if intensity > 0. && now.as_millis() % 4300 >= 4120 => {
                Pose::Blink
            }
            _ => Pose::Idle,
        };
        let facing_left = active
            && if self.x11.is_some() {
                self.walking_to < 0
            } else {
                (now.as_secs() / 14).is_multiple_of(2) != (now.as_secs_f32() % 14. < 7.5)
            };
        let key = if boxed {
            "paper-box".to_owned()
        } else if dead {
            "soul".to_owned()
        } else if custom_skin_path(&view.current_skin).is_some() {
            view.current_skin.clone()
        } else {
            skin_art::pet_art(&view.current_skin, &view.form, pose)
        };
        let scale = f32::from(view.scene_scale) / 100.;
        let pig = if boxed { 88. * scale } else { PIG_SIZE * scale };
        let mut x = (WIDTH - pig) / 2. + self.walk_offset as f32 * intensity;
        let mut y = BASELINE - pig + (age * phase).sin() * intensity * if active { 4. } else { 2. };
        if boxed {
            y = BASELINE - 26. - pig + (time * 2.1).sin() * 2.2 * intensity;
        }
        if dead {
            y -= 14. + (time * 1.8).sin() * 5. * intensity;
        }
        match effect {
            Some((sound::Effect::Poke(count), age)) if age.as_secs_f32() < 0.5 => {
                let age = age.as_secs_f32();
                x += (age * 54.).sin() * (1. - 2. * age) * (2. + 3. * f32::from(count)) * intensity;
            }
            Some((sound::Effect::Hatch, age)) if age.as_secs_f32() < 0.62 => {
                y -= (age.as_secs_f32() * std::f32::consts::PI / 0.62).sin() * 35. * intensity;
            }
            _ => (),
        }
        let extent = self
            .x11
            .as_ref()
            .map_or(pig.round() as i32, |x11| x11.pixels(pig))
            .max(1) as u32;
        if extent != self.art_extent {
            self.art_cache.clear();
            self.art_extent = extent;
        }
        let mask = self
            .art_cache
            .entry((key.clone(), facing_left))
            .or_insert_with(|| {
                if boxed && let Some(mask) = SkinMask::box_emoji(window, extent) {
                    mask
                } else {
                    SkinMask::load(&key, facing_left, extent)
                }
            });
        let unit = pig / extent as f32;
        let left = x + mask.left * unit;
        let top = y + mask.top * unit;
        let right = x + mask.right * unit;
        let bottom = y + mask.bottom * unit;
        let center = (left + right) / 2.;
        let hint = boxed.then(|| {
            let width = if model.box_pokes == 0 { 72. } else { 83. };
            (
                model.box_prompt(),
                (
                    center - width / 2.,
                    (bottom + 3.).min(HEIGHT - 23.),
                    width,
                    22.,
                ),
            )
        });
        let line = if boxed || effect.is_some_and(|(sound, _)| sound == sound::Effect::Hatch) {
            feedback.map(|reaction| reaction.line.clone())
        } else if dead {
            Some("小猪化作了小小的灵魂".to_string())
        } else if quiet || view.needs_name() {
            None
        } else {
            feedback.map(|reaction| reaction.line.clone()).or_else(|| {
                let cycle = now.as_secs() % 22;
                (progress.is_none() && (sick || cycle < 5)).then(|| {
                    let mood = mood_for(
                        view.satiety,
                        view.happiness,
                        if sick { 1 } else { view.health },
                    );
                    line_for(mood, (now.as_secs() / 22) as usize).to_string()
                })
            })
        };
        let text_size = 13. * f32::from(view.bubble_scale) / 100.;
        let bubble = line.map(|text| {
            let bounds = bubble_bounds(&text, center, top - 5., text_size);
            (text, bounds)
        });
        let dress = if boxed || dead {
            Vec::new()
        } else {
            dress_overlays(
                &view.worn,
                (left, top, right - left, bottom - top),
                facing_left,
            )
        };
        let progress = progress.map(|progress| {
            (
                progress,
                (center - 51., (bottom + 3.).min(HEIGHT - 23.), 102., 20.),
            )
        });
        let sparks = if quiet {
            Vec::new()
        } else {
            effect
                .into_iter()
                .chain(celebration)
                .flat_map(|(effect, age)| particles(effect, age, intensity, center, top))
                .collect()
        };
        let art = mask.image.clone();
        let origin = (x.round() as i32, y.round() as i32);
        if let Some(x11) = &mut self.x11 {
            let overlays = bubble
                .iter()
                .map(|(_, rect)| *rect)
                .chain(hint.iter().map(|(_, rect)| *rect))
                .chain(dress.iter().map(|(_, rect)| *rect))
                .chain(progress.iter().map(|(_, rect)| *rect))
                .chain(sparks.iter().map(|(_, rect, _)| *rect));
            x11.shape(&mask.rows, x, y, overlays);
        } else if platform::PlatformKind::detect() == platform::PlatformKind::Wayland {
            let input = (art.id, origin.0, origin.1);
            if self.last_input != Some(input) {
                let region: Vec<_> = mask
                    .rows
                    .iter()
                    .map(|row| {
                        Bounds::new(
                            point(
                                px(origin.0 as f32 + f32::from(row.x)),
                                px(origin.1 as f32 + f32::from(row.y)),
                            ),
                            size(px(f32::from(row.width)), px(f32::from(row.height))),
                        )
                    })
                    .collect();
                window.set_input_region(&region);
                self.last_input = Some(input);
            }
        }
        let anchor_top = bubble.as_ref().map_or(top, |(_, (_, y, _, _))| top.min(*y));
        let anchor_top = hint.map_or(anchor_top, |(_, (_, y, _, _))| anchor_top.min(y));
        let anchor_bottom = progress.map_or(bottom, |(_, (_, y, _, h))| y + h);
        let anchor_bottom =
            hint.map_or(anchor_bottom, |(_, (_, y, _, h))| anchor_bottom.max(y + h));
        let screen = self.x11.as_ref().and_then(|x11| {
            x11.screen_anchor(left, anchor_top, right - left, anchor_bottom - anchor_top)
        });
        if screen.is_some() || platform::PlatformKind::detect() == platform::PlatformKind::Wayland {
            let gap = desktop_placement::GAP;
            let native_top = (anchor_top - gap).max(0.);
            let native_bottom = (anchor_bottom + gap).min(HEIGHT);
            let pet = desktop::PetAttachment {
                parent: window.window_handle(),
                anchor: Bounds::new(
                    point(px(left), px(native_top)),
                    size(px(right - left), px(native_bottom - native_top)),
                ),
                screen,
            };
            cx.defer(move |cx| desktop::update_attachment(pet, cx));
        }

        div()
            .size_full()
            .relative()
            .when(boxed && self.x11.is_none(), |root| {
                root.child(placed((x, y, pig, pig)).child(box_shadow(pig)))
            })
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.finish_drag(cx);
                }),
            )
            .on_mouse_move(cx.listener(|this, event, window, _| this.drag(event, window)))
            .child(
                placed((x, y, pig, pig))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, event: &gpui::MouseDownEvent, _, _| {
                            this.begin_drag(event.position);
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            if this.finish_drag(cx) {
                                let action = this.model.update(cx, |state, cx| {
                                    let action: Option<fn(&mut App)> = if !state.view.hatched {
                                        state
                                            .poke_box()
                                            .then_some(desktop::show_panel as fn(&mut App))
                                    } else if state.view.needs_name() {
                                        Some(desktop::show_panel)
                                    } else {
                                        state.desktop_care(false);
                                        Some(desktop::toggle_panel)
                                    };
                                    cx.notify();
                                    action
                                });
                                if let Some(action) = action {
                                    cx.defer(action);
                                }
                            }
                        }),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, _, _, cx| {
                            this.model.update(cx, |state, cx| {
                                if state.view.hatched {
                                    state.desktop_care(true);
                                } else {
                                    state.pet_line(
                                        PetMotionState::Speak,
                                        "戳三下打开纸盒看看吧".into(),
                                    );
                                }
                                cx.notify();
                            });
                        }),
                    )
                    .child(
                        img(art)
                            .size_full()
                            .object_fit(ObjectFit::Contain)
                            .opacity(if dead { 0.74 } else { 1. }),
                    ),
            )
            .children(dress.into_iter().map(|(glyph, rect)| {
                placed(rect)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(emoji_span(glyph, rect.2 * 0.88))
            }))
            .when_some(hint, |root, (line, bounds)| {
                root.child(
                    pill(bounds)
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(emoji_label(line.into(), 11.)),
                )
            })
            .when_some(bubble, |root, (line, bounds)| {
                root.child(
                    pill(bounds)
                        .px(px(11.))
                        .text_size(px(text_size))
                        .line_height(gpui::relative(1.35))
                        .text_center()
                        .child(line),
                )
            })
            .when_some(progress, |root, (progress, rect)| {
                root.child(
                    pill(rect)
                        .gap(px(5.))
                        .text_size(px(9.))
                        .child(progress.label())
                        .child(
                            div()
                                .h(px(4.))
                                .w(px(31.))
                                .rounded(px(3.))
                                .overflow_hidden()
                                .bg(rgb(0xeadac4))
                                .child(
                                    div()
                                        .h_full()
                                        .w(px(31. * progress.fraction))
                                        .rounded(px(3.))
                                        .bg(rgb(0x6fb3a0)),
                                ),
                        ),
                )
            })
            .children(sparks.into_iter().map(|(glyph, rect, opacity)| {
                placed(rect)
                    .flex()
                    .items_center()
                    .justify_center()
                    .opacity(opacity)
                    .text_size(px(15.))
                    .child(glyph)
            }))
    }
}

pub(crate) fn custom_skin_path(key: &str) -> Option<PathBuf> {
    if !key.starts_with("custom-")
        || !key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    {
        return None;
    }
    let path = save_root()?.join("skins").join(key).join("idle.png");
    path.is_file().then_some(path)
}

impl PiggyPanel {
    pub(crate) fn box_reply(&self) -> Option<&str> {
        self.desktop_feedback
            .as_ref()
            .filter(|reply| reply.started.elapsed() < REACTION_TIME)
            .map(|reply| reply.line.as_str())
    }

    pub(crate) fn desktop_care(&mut self, feed: bool) {
        let now = now_ms();
        if !action_allowed(self.desktop_action_at, now, panel_action_cooldown_ms()) {
            return;
        }
        self.desktop_action_at = now;
        if self.view.dead || !self.view.hatched || self.view.needs_name() {
            return;
        }
        if feed {
            let food = self
                .view
                .inventory
                .iter()
                .find(|(key, count)| {
                    *count > 0 && item_by_key(key).is_some_and(|item| item.kind == ItemKind::Food)
                })
                .map(|(key, _)| key.clone());
            if let Some(food) = food {
                self.use_bag_item(&food);
            } else {
                self.pet_line(PetMotionState::Speak, "背包里没有食物了。".into());
            }
        } else {
            self.pet_from_scene();
        }
        if self.retry_save.is_some() {
            self.pet_line(
                PetMotionState::Speak,
                "这次没保存下来，在面板里重试吧。".into(),
            );
        }
    }

    pub(crate) fn react_to_care(&mut self, kind: &str) {
        let Some(line) = event_line(kind) else { return };
        let (state, effect) = match kind {
            "fed" => (PetMotionState::Eat, sound::Effect::Feed),
            "bathed" => (PetMotionState::Bathe, sound::Effect::Bathe),
            "petted" => (PetMotionState::Play, sound::Effect::Pet),
            "played" => (PetMotionState::Play, sound::Effect::Play),
            _ => {
                self.pet_line(PetMotionState::Speak, line.into());
                return;
            }
        };
        self.play_sound(effect);
        self.pet_reaction(state, line, Some(effect));
    }

    pub(crate) fn pet_celebration(&mut self) {
        self.desktop_celebration = Some(Instant::now());
        if self
            .desktop_feedback
            .as_ref()
            .is_none_or(|reaction| reaction.started.elapsed() > MOTION_TIME)
        {
            self.pet_line(PetMotionState::Speak, "有新收获啦！".into());
        }
    }

    pub(crate) fn pet_line(&mut self, state: PetMotionState, line: String) {
        self.pet_reaction(state, &line, None);
    }

    pub(crate) fn pet_reaction(
        &mut self,
        state: PetMotionState,
        line: &str,
        effect: Option<sound::Effect>,
    ) {
        if !self.view.quiet
            && let Some(sink) = &mut self.voice_sink
        {
            sink.on_voice_event(&VoiceEvent::PetLine(line.to_owned()));
        }
        self.desktop_feedback = Some(PetFeedback {
            state,
            line: line.to_owned(),
            started: Instant::now(),
            effect,
        });
    }

    pub(crate) fn persist_pet_position(&mut self, x: i32, y: i32) {
        let Some(mut candidate) = self.save.clone() else {
            return;
        };
        if let Some(pig) = candidate.pig.as_object_mut() {
            pig.insert("desktopPetX".into(), Value::from(x));
            pig.insert("desktopPetY".into(), Value::from(y));
        }
        stamp_last_seen(&mut candidate);
        match self.write_candidate(&candidate) {
            Ok(_) => self.save = Some(candidate),
            Err(error) => {
                eprintln!("保存桌宠位置失败：{error}");
                self.pet_line(PetMotionState::Speak, "这次没记住位置。".into());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_pet_position_is_independent_and_old_saves_can_omit_it() {
        let mut save = NativeSave::empty();
        save.pig = serde_json::json!({"windowX": 50, "windowY": 90});
        assert_eq!(position(Some(&save)), None);
        save.pig["desktopPetX"] = 100.into();
        save.pig["desktopPetY"] = 200.into();
        assert_eq!(position(Some(&save)), Some((100, 200)));
    }
}
