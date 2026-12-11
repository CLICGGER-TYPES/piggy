use crate::desktop_visuals::{Rect, activity_progress, burst, dress_overlays};
use crate::pages::skin_art::{self, Pose};
use crate::*;
use chrono::Timelike;
use gpui::{MouseButton, ObjectFit, Pixels, Point, Render, Subscription};
use piggy_core::dialogue::event_line;
use piggy_core::motion::{PetMotion, PetMotionState, breathing, pose_blend};
use piggy_core::voice::VoiceEvent;
use std::collections::HashMap;
use std::sync::Arc;

const WIDTH: f32 = 174.0;
const HEIGHT: f32 = 160.0;
const PIG_SIZE: f32 = 72.0;
const BOX_SIZE: f32 = 64.0;
const BASELINE: f32 = 137.0;
const INPUT_MARGIN: f32 = 4.0;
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
    last_sprite: Option<Arc<gpui::RenderImage>>,
    previous_sprite: Option<(Arc<gpui::RenderImage>, Instant)>,
    next_quiet_frame: Option<Instant>,
    static_wake: bool,
    initial_position: Option<(i32, i32)>,
    motion: PetMotion,
    press: Option<Press>,
    x11: Option<desktop_x11::PetX11>,
    x11_origin: Option<(i32, i32)>,
    wayland: bool,
    box_art: SkinMask,
    art_cache: HashMap<String, [SkinMask; 2]>,
    art_source: Option<ArtSource>,
    cached_custom: bool,
    fly_until: Option<Instant>,
    last_input: Option<[Option<Rect>; 4]>,
    last_attachment: Option<desktop::PetAttachment>,
    walk_offset: f32,
    walk_phase: Option<f32>,
    walk_remainder: f32,
    walking_to: i32,
}

#[derive(PartialEq, Eq)]
enum ArtSource {
    Soul,
    Pig { skin: String, form: String },
}

struct Press {
    local: Point<Pixels>,
    pointer: Option<(i32, i32)>,
    origin: Option<(i32, i32)>,
    moved: bool,
    last: Point<Pixels>,
    stroke_started: Instant,
    stroke_distance: f32,
    last_pat: Option<Instant>,
}

impl Press {
    fn motion(&mut self, position: Point<Pixels>, now: Instant) -> bool {
        let net = |from: Point<Pixels>| {
            f32::from(position.x - from.x).hypot(f32::from(position.y - from.y))
        };
        self.moved |= net(self.local) >= 4.;
        if self.moved {
            return false;
        }
        if now.duration_since(self.stroke_started) > Duration::from_millis(1200) {
            self.stroke_distance = 0.;
            self.stroke_started = now;
        }
        self.stroke_distance += net(self.last);
        self.last = position;
        if self.stroke_distance < 320.
            || self
                .last_pat
                .is_some_and(|last| now.duration_since(last) < Duration::from_millis(800))
        {
            return false;
        }
        self.stroke_distance = 0.;
        self.stroke_started = now;
        self.last_pat = Some(now);
        true
    }
}

struct SkinMask {
    source: image::DynamicImage,
    image: Arc<gpui::RenderImage>,
    rows: Vec<x11rb::protocol::xproto::Rectangle>,
    extent: u32,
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

fn sprite_size(view: &PanelView) -> f32 {
    let base = if view.hatched { PIG_SIZE } else { BOX_SIZE };
    base * f32::from(view.scene_scale.clamp(70, 130)) / 100.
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
                let observe = cx.observe(&model, |pet: &mut DesktopPet, model, cx| {
                    pet.prepare_art(&model.read(cx).view);
                    cx.notify();
                });
                let mut pet = DesktopPet::new(model.clone(), observe, started, saved, window);
                pet.prepare_art(&model.read(cx).view);
                pet
            })
        },
    )?;
    Ok(())
}

impl DesktopPet {
    fn new(
        model: Entity<PiggyPanel>,
        observe: Subscription,
        started: Instant,
        initial_position: Option<(i32, i32)>,
        window: &Window,
    ) -> Self {
        Self {
            model,
            _observe: observe,
            started,
            last_feedback: None,
            last_sprite: None,
            previous_sprite: None,
            next_quiet_frame: None,
            static_wake: false,
            initial_position,
            motion: PetMotion::default(),
            press: None,
            x11: None,
            x11_origin: None,
            wayland: platform::PlatformKind::detect() == platform::PlatformKind::Wayland,
            box_art: SkinMask::box_emoji(window, BOX_SIZE as u32).unwrap_or_else(|| {
                SkinMask::from_image(SkinMask::load("default"), BOX_SIZE as u32)
            }),
            art_cache: HashMap::new(),
            art_source: None,
            cached_custom: false,
            fly_until: None,
            last_input: None,
            last_attachment: None,
            walk_offset: 0.,
            walk_phase: None,
            walk_remainder: 0.,
            walking_to: 1,
        }
    }

    fn prepare_platform(&mut self, window: &Window, cx: &mut Context<Self>) {
        if !self.wayland
            && self.x11.is_none()
            && self.started.elapsed() < Duration::from_secs(2)
            && let Some(x11) = desktop_x11::PetX11::find("piggy-pet", window.scale_factor())
        {
            let (x, y) = self.initial_position.unwrap_or((
                x11.pixels(INITIAL_POSITION.0 as f32),
                x11.pixels(INITIAL_POSITION.1 as f32),
            ));
            self.x11_origin = Some(x11.move_to(x, y, WIDTH, HEIGHT));
            self.x11 = Some(x11);
            let model = self.model.clone();
            self.prepare_art(&model.read(cx).view);
        }
        // The X11 input shape can move out from beneath an in-flight drag.
        if self.press.as_ref().is_some_and(|press| press.moved)
            && self.x11.as_ref().is_some_and(|x11| x11.drag_released())
        {
            self.finish_drag(cx);
        }
    }

    fn schedule_frame(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        quiet: bool,
        animated: bool,
    ) {
        if animated && !quiet {
            self.next_quiet_frame = None;
            window.request_animation_frame();
        } else if animated {
            let now = Instant::now();
            let period = Duration::from_nanos(33_333_333);
            let deadline = self.next_quiet_frame.unwrap_or(now).max(now - period) + period;
            self.next_quiet_frame = Some(deadline);
            Self::wake_for_quiet_frame(window, cx, deadline);
        } else if !self.static_wake {
            // Keep wall-clock activity labels and bubble expiry current in the
            // static setting without drawing at the animation rate.
            self.next_quiet_frame = None;
            self.static_wake = true;
            cx.spawn_in(window, async move |view, cx| {
                Timer::after(Duration::from_secs(1)).await;
                let _ = view.update_in(cx, |pet, _, cx| {
                    pet.static_wake = false;
                    if pet.model.read(cx).view.anim_intensity == 0 {
                        cx.notify();
                    }
                });
            })
            .detach();
        }
    }

    fn wake_for_quiet_frame(window: &mut Window, cx: &mut Context<Self>, deadline: Instant) {
        cx.on_next_frame(window, move |pet, window, cx| {
            if pet.next_quiet_frame != Some(deadline) {
                return;
            }
            if deadline.saturating_duration_since(Instant::now()) <= Duration::from_millis(1) {
                cx.notify();
            } else {
                Self::wake_for_quiet_frame(window, cx, deadline);
            }
        });
    }

    fn prepare_art(&mut self, view: &PanelView) {
        let size = sprite_size(view);
        let extent = self
            .x11
            .as_ref()
            .map_or_else(|| size.round() as i32, |x11| x11.pixels(size))
            .max(1) as u32;
        let source = if !view.hatched {
            None
        } else if view.dead {
            Some(ArtSource::Soul)
        } else {
            Some(ArtSource::Pig {
                skin: view.current_skin.clone(),
                form: view.form.clone(),
            })
        };
        if source != self.art_source {
            self.art_cache.clear();
            self.last_input = None;
            self.cached_custom = false;
            match &source {
                None => {}
                Some(ArtSource::Soul) => self.cache_art("soul".into(), extent),
                Some(ArtSource::Pig { skin, form }) => {
                    self.cached_custom = custom_skin_path(skin).is_some();
                    for pose in Pose::ALL {
                        let key = if self.cached_custom {
                            skin.clone()
                        } else {
                            skin_art::pet_art(skin, form, pose)
                        };
                        self.cache_art(key, extent);
                    }
                }
            }
            self.art_source = source;
        }
        if !view.hatched {
            self.box_art.resize_mask(extent);
        }
        for mask in self.art_cache.values_mut().flatten() {
            mask.resize_mask(extent);
        }
    }

    fn cache_art(&mut self, key: String, extent: u32) {
        self.art_cache.entry(key).or_insert_with_key(|key| {
            let source = SkinMask::load(key);
            let mirrored = source.fliph();
            [
                SkinMask::from_image(source, extent),
                SkinMask::from_image(mirrored, extent),
            ]
        });
    }

    fn begin_drag(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        self.fly_until = None;
        self.model.update(cx, |state, _| state.touch_desktop_pet());
        self.press = Some(Press {
            local: position,
            pointer: self.x11.as_ref().and_then(|x11| x11.pointer()),
            origin: self.x11.as_ref().and_then(|x11| x11.origin()),
            moved: false,
            last: position,
            stroke_started: Instant::now(),
            stroke_distance: 0.,
            last_pat: None,
        });
        cx.notify();
    }

    fn drag(&mut self, event: &gpui::MouseMoveEvent, window: &Window, cx: &mut Context<Self>) {
        let Some(press) = self.press.as_mut() else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let was_moved = press.moved;
        if press.motion(event.position, Instant::now()) {
            self.model.update(cx, |state, cx| {
                state.desktop_care();
                cx.notify();
            });
        }
        if !press.moved {
            return;
        }
        if let Some(x11) = &self.x11
            && let (Some(pointer), Some((x, y)), Some(current)) =
                (press.pointer, press.origin, x11.pointer())
        {
            let (dx, dy) = (current.0 - pointer.0, current.1 - pointer.1);
            self.x11_origin = Some(x11.move_to(x + dx, y + dy, WIDTH, HEIGHT));
        } else if !was_moved {
            window.start_window_move();
            self.fly_until = Some(Instant::now() + Duration::from_millis(900));
            // Wayland owns the pointer grab for the rest of the move and
            // may consume the release instead of sending it to the pet.
            self.press = None;
        }
        cx.notify();
    }

    fn finish_drag(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(press) = self.press.take() else {
            return false;
        };
        if press.moved
            && let Some((x, y)) = self.x11_origin
        {
            self.model.update(cx, |state, cx| {
                state.persist_pet_position(x, y);
                cx.notify();
            });
        }
        if press.moved {
            self.fly_until = Some(Instant::now() + Duration::from_millis(600));
        }
        !press.moved && press.last_pat.is_none()
    }

    fn release(&mut self, cx: &mut Context<Self>) {
        if self.finish_drag(cx) {
            self.model.update(cx, |state, cx| {
                if state.view.hatched {
                    state.desktop_care();
                } else {
                    state.poke_box();
                }
                cx.notify();
            });
        }
        cx.notify();
    }

    fn walk(&mut self, elapsed: Duration, enabled: bool) -> bool {
        let phase = (elapsed.as_secs_f32() % 14. - 6.) / 3.;
        let held = self.press.is_some();
        let active = enabled && !held && (0.0..1.0).contains(&phase);
        if let (true, Some(x11), Some((x, y))) = (active, &self.x11, self.x11_origin) {
            let eased = phase * phase * (3. - 2. * phase);
            if let Some(previous) = self.walk_phase.replace(eased) {
                let delta = (eased - previous) * x11.pixels(48.) as f32 + self.walk_remainder;
                let step = delta.round() as i32;
                self.walk_remainder = delta - step as f32;
                if step != 0 {
                    let position = x11.move_to(x + self.walking_to * step, y, WIDTH, HEIGHT);
                    if position.0 == x {
                        self.walking_to *= -1;
                    }
                    self.x11_origin = Some(position);
                }
            }
        } else {
            self.walk_phase = None;
            self.walk_remainder = 0.;
        }
        let direction = if (elapsed.as_secs() / 14).is_multiple_of(2) {
            1.
        } else {
            -1.
        };
        if !held {
            let destination = if active && self.x11.is_none() {
                direction * (phase * std::f32::consts::PI).sin().powi(2) * 20.
            } else {
                0.
            };
            // Also ease back to the center if a reaction interrupts a walk.
            self.walk_offset += (destination - self.walk_offset).clamp(-1., 1.);
        }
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

fn input_changed(previous: &[Option<Rect>; 4], next: &[Option<Rect>; 4]) -> bool {
    previous
        .iter()
        .zip(next)
        .any(|(old, new)| match (old, new) {
            (Some((x, y, w, h)), Some((nx, ny, nw, nh))) => {
                [x - nx, y - ny, x + w - nx - nw, y + h - ny - nh]
                    .into_iter()
                    .any(|delta| delta.abs() >= INPUT_MARGIN)
            }
            _ => old.is_some() != new.is_some(),
        })
}

fn input_bounds((x, y, width, height): Rect) -> Bounds<Pixels> {
    let left = (x - INPUT_MARGIN).floor().max(0.);
    let top = (y - INPUT_MARGIN).floor().max(0.);
    let right = (x + width + INPUT_MARGIN).ceil().min(WIDTH);
    let bottom = (y + height + INPUT_MARGIN).ceil().min(HEIGHT);
    Bounds::new(
        point(px(left), px(top)),
        size(px(right - left), px(bottom - top)),
    )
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
    let width = (text_width + 22.).clamp(70., WIDTH - 12.);
    let lines = (text_width / (width - 20.)).ceil().max(1.);
    let height = (lines * text_size * 1.35 + 8.).ceil();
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
            let x = center + angle.cos() * (14. + 30. * phase);
            let y = top + 13. + angle.sin() * 9. - phase * (15. + 22. * intensity);
            (
                glyph,
                (x - 7., y.max(4.), 14., 14.),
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

    fn load(key: &str) -> image::DynamicImage {
        skin_art::asset_bytes(key)
            .and_then(|bytes| image::load_from_memory(bytes).ok())
            .or_else(|| custom_skin_path(key).and_then(|path| image::open(path).ok()))
            .unwrap_or_else(|| {
                image::load_from_memory(skin_art::bytes("default").expect("bundled pig"))
                    .expect("bundled pig decodes")
            })
    }

    fn from_image(source: image::DynamicImage, extent: u32) -> Self {
        let mut bgra = source.to_rgba8();
        for pixel in bgra.chunks_exact_mut(4) {
            pixel.swap(0, 2);
        }
        let image = Arc::new(gpui::RenderImage::new(vec![image::Frame::new(bgra)]));
        let mut mask = Self {
            source,
            image,
            rows: Vec::new(),
            extent: 0,
            left: 0.,
            right: 0.,
            top: 0.,
            bottom: 0.,
        };
        mask.resize_mask(extent);
        mask
    }

    fn resize_mask(&mut self, extent: u32) {
        if self.extent == extent {
            return;
        }
        self.extent = extent;
        self.rows = desktop_x11::image_rows(&self.source, extent);
        self.left = self
            .rows
            .iter()
            .map(|row| row.x)
            .min()
            .map_or(0., f32::from);
        self.top = self.rows.first().map_or(0., |row| f32::from(row.y));
        self.right = self
            .rows
            .iter()
            .map(|row| i32::from(row.x) + i32::from(row.width))
            .max()
            .unwrap_or(extent as i32) as f32;
        self.bottom = self
            .rows
            .last()
            .map_or(extent as f32, |row| f32::from(row.y) + 1.);
    }
}

impl Render for DesktopPet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.prepare_platform(window, cx);
        let now = self.started.elapsed();
        let model = self.model.read(cx);
        let view = &model.view;
        let boxed = !view.hatched;
        let dead = view.dead;
        let quiet = view.quiet;
        let intensity = f32::from(view.anim_intensity) / 100.;
        let platform_pending = !self.wayland && self.x11.is_none() && now < Duration::from_secs(2);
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
        let pig = sprite_size(view);
        let stable_x = (WIDTH - pig) / 2. + self.walk_offset * intensity;
        let stable_y = BASELINE
            - pig
            - if boxed {
                17.
            } else if dead {
                9.
            } else {
                0.
            };
        let (breath_y, scale_x, scale_y) =
            if !boxed && !dead && !active && frame.state == PetMotionState::Idle {
                breathing(now, Duration::from_millis(1800), intensity)
            } else {
                (0., 1., 1.)
            };
        let mut x = stable_x;
        let mut y = stable_y
            + intensity
                * if boxed {
                    (time * 2.1).sin() * 1.8
                } else if dead {
                    (time * 1.8).sin() * 3.
                } else if frame.state == PetMotionState::Idle {
                    0.
                } else {
                    (age * phase).sin() * if active { 3. } else { 1.6 }
                }
            + breath_y;
        let resting_y = y;
        match effect {
            Some((sound::Effect::Poke(count), age)) if age.as_secs_f32() < 0.5 => {
                let age = age.as_secs_f32();
                x += (age * 54.).sin() * (1. - 2. * age) * (2. + 2. * f32::from(count)) * intensity;
            }
            Some((sound::Effect::Hatch, age)) if age.as_secs_f32() < 0.62 => {
                y -= (age.as_secs_f32() * std::f32::consts::PI / 0.62).sin() * 20. * intensity;
            }
            _ => (),
        }
        let mask = if boxed {
            &self.box_art
        } else {
            let key = if dead {
                std::borrow::Cow::Borrowed("soul")
            } else if self.cached_custom {
                std::borrow::Cow::Borrowed(view.current_skin.as_str())
            } else {
                std::borrow::Cow::Owned(skin_art::pet_art(&view.current_skin, &view.form, pose))
            };
            &self.art_cache[key.as_ref()][usize::from(facing_left)]
        };
        let unit = pig / mask.extent as f32;
        let left = x + mask.left * unit;
        let top = y + mask.top * unit;
        let right = x + mask.right * unit;
        let bottom = y + mask.bottom * unit;
        let center = (left + right) / 2.;
        let stable_center = stable_x + pig / 2.;
        let hint = boxed.then(|| {
            let width = if model.box_pokes == 0 { 68. } else { 78. };
            (
                model.box_prompt(),
                (stable_center - width / 2., stable_y + pig + 3., width, 18.),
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
        let text_size = 11. * f32::from(view.bubble_scale.clamp(80, 120)) / 100.;
        let bubble = line.map(|text| {
            let bounds = bubble_bounds(&text, stable_center, stable_y - 3., text_size);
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
                (stable_center - 46., stable_y + pig + 2., 92., 17.),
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
        let previous = self.last_sprite.replace(art.clone());
        if intensity == 0. {
            self.previous_sprite = None;
        } else if let Some(previous) = previous
            && !Arc::ptr_eq(&art, &previous)
        {
            self.previous_sprite = Some((previous, Instant::now()));
        }
        let mut blend = 1.;
        let mut outgoing = None;
        if let Some((previous, started)) = &self.previous_sprite {
            blend = pose_blend(started.elapsed());
            if blend < 1. {
                outgoing = Some(previous.clone());
            } else {
                self.previous_sprite = None;
            }
        }
        if let Some(x11) = &mut self.x11 {
            let overlays = bubble
                .iter()
                .map(|(_, rect)| *rect)
                .chain(hint.iter().map(|(_, rect)| *rect))
                .chain(dress.iter().map(|(_, rect)| *rect))
                .chain(progress.iter().map(|(_, rect)| *rect))
                .chain(sparks.iter().map(|(_, rect, _)| *rect));
            x11.shape(&mask.rows, x, y, overlays);
        } else if self.wayland {
            // The margin covers breathing while the resting box controls invalidation.
            let input = [
                Some((left, top + stable_y - resting_y, right - left, bottom - top)),
                bubble.as_ref().map(|(_, rect)| *rect),
                hint.map(|(_, rect)| rect),
                progress.map(|(_, rect)| rect),
            ];
            if self
                .last_input
                .as_ref()
                .is_none_or(|last| input_changed(last, &input))
            {
                let region: Vec<_> = input.into_iter().flatten().map(input_bounds).collect();
                window.set_input_region(&region);
                self.last_input = Some(input);
            }
        }
        let anchor_top = (stable_y - INPUT_MARGIN).max(0.);
        let anchor_bottom = hint
            .map(|(_, rect)| rect)
            .or_else(|| progress.map(|(_, rect)| rect))
            .map_or(stable_y + pig, |(_, y, _, h)| y + h);
        let screen = self.x11.as_ref().zip(self.x11_origin).map(|(x11, origin)| {
            x11.screen_anchor(
                origin,
                stable_x,
                anchor_top,
                pig,
                anchor_bottom - anchor_top,
            )
        });
        if screen.is_some() || self.wayland {
            let gap = desktop_placement::GAP;
            let native_top = (anchor_top - gap).max(0.);
            let native_bottom = (anchor_bottom + gap).min(HEIGHT);
            let pet = desktop::PetAttachment {
                parent: window.window_handle(),
                anchor: Bounds::new(
                    point(px(stable_x.round()), px(native_top.round())),
                    size(px(pig.round()), px((native_bottom - native_top).round())),
                ),
                screen,
            };
            if self.last_attachment != Some(pet) {
                self.last_attachment = Some(pet);
                cx.defer(move |cx| desktop::update_attachment(pet, cx));
            }
        }

        self.schedule_frame(
            window,
            cx,
            quiet && !platform_pending,
            intensity > 0. || platform_pending || self.press.is_some(),
        );
        let sprite = |image: Arc<gpui::RenderImage>, opacity: f32| {
            placed((0., 0., WIDTH, HEIGHT)).opacity(opacity).child(
                gpui::canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        // Flexbox aligns to whole pixels. The canvas leaves the
                        // sprite's origin and scale fractional for GPU sampling.
                        let base = Bounds::new(
                            bounds.origin + point(px(x), px(y)),
                            size(px(pig), px(pig)),
                        );
                        let mut sprite = ObjectFit::Contain.get_bounds(base, image.size(0));
                        let dw = sprite.size.width * (scale_x - 1.);
                        let dh = sprite.size.height * (scale_y - 1.);
                        sprite.origin.x -= dw * 0.5;
                        sprite.origin.y -= dh * 0.85;
                        sprite.size.width += dw;
                        sprite.size.height += dh;
                        let _ = window.paint_image_subpixel(sprite, image);
                    },
                )
                .size_full(),
            )
        };
        let opacity = if dead { 0.74 } else { 1. };
        div()
            .size_full()
            .relative()
            .when(boxed && self.x11.is_none(), |root| {
                root.child(placed((x, y, pig, pig)).child(box_shadow(pig)))
            })
            .when_some(outgoing, |root, image| {
                root.child(sprite(image, (1. - blend) * opacity))
            })
            .child(sprite(art, blend * opacity))
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.release(cx);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.release(cx)),
            )
            .on_mouse_move(cx.listener(|this, event, window, cx| this.drag(event, window, cx)))
            .child(
                placed((x, y, pig, pig))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                            this.begin_drag(event.position, cx);
                        }),
                    )
                    .on_mouse_up(MouseButton::Right, |_, _, cx| {
                        cx.defer(desktop::toggle_panel)
                    }),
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
                        .text_size(px(10.))
                        .font_weight(FontWeight::BOLD)
                        .child(emoji_label(line.into(), 10.)),
                )
            })
            .when_some(bubble, |root, (line, bounds)| {
                root.child(
                    pill(bounds)
                        .px(px(9.))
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
                                .h(px(3.))
                                .w(px(25.))
                                .rounded(px(3.))
                                .overflow_hidden()
                                .bg(rgb(0xeadac4))
                                .child(
                                    div()
                                        .h_full()
                                        .w(px(25. * progress.fraction))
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
                    .child(emoji_span(glyph, 12.))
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

    fn touch_desktop_pet(&mut self) {
        if !self.view.hatched || self.view.dead {
            return;
        }
        let Some(mut candidate) = self.save.clone() else {
            return;
        };
        candidate.pig["lastActiveAt"] = Value::from(now_ms());
        if self.write_candidate(&candidate).is_ok() {
            self.save = Some(candidate);
        }
    }

    fn desktop_care(&mut self) {
        let now = now_ms();
        if !action_allowed(self.desktop_action_at, now, panel_action_cooldown_ms()) {
            return;
        }
        self.desktop_action_at = now;
        if self.view.dead || !self.view.hatched || self.view.needs_name() {
            return;
        }
        self.pet_from_scene();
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
    fn a_stroke_accumulates_without_starting_a_drag_then_drag_uses_net_distance() {
        let t = Instant::now();
        let start = point(px(10.), px(12.));
        let mut press = Press {
            local: start,
            pointer: None,
            origin: None,
            moved: false,
            last: start,
            stroke_started: t,
            stroke_distance: 0.,
            last_pat: None,
        };
        let mut pats = 0;
        for i in 0..100 {
            let x = if i % 2 == 0 { 13.5 } else { 6.5 };
            pats +=
                usize::from(press.motion(point(px(x), px(12.)), t + Duration::from_millis(i * 5)));
        }
        assert_eq!(pats, 1);
        assert!(!press.moved);
        assert!(!press.motion(point(px(13.), px(15.)), t + Duration::from_millis(501)));
        assert!(press.moved);
    }

    #[test]
    fn desktop_pet_position_is_independent_and_old_saves_can_omit_it() {
        let mut save = NativeSave::empty();
        save.pig = serde_json::json!({"windowX": 50, "windowY": 90});
        assert_eq!(position(Some(&save)), None);
        save.pig["desktopPetX"] = 100.into();
        save.pig["desktopPetY"] = 200.into();
        assert_eq!(position(Some(&save)), Some((100, 200)));
    }

    #[test]
    fn input_region_only_updates_for_movement_or_visible_overlay_changes() {
        let resting = [Some((45., 28., 72., 60.)), None, None, None];
        let mut moved = resting;
        moved[0] = Some((48.5, 31.5, 72., 60.));
        assert!(!input_changed(&resting, &moved));
        moved[0] = Some((49., 28., 72., 60.));
        assert!(input_changed(&resting, &moved));
        let mut bubble = resting;
        bubble[1] = Some((35., 4., 92., 20.));
        assert!(input_changed(&resting, &bubble));
        assert!(input_changed(&bubble, &resting));
    }
}
