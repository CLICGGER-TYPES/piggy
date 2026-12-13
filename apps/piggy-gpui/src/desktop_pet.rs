mod eat;
mod speech;
use crate::desktop_visuals::{ActivityKind, Rect, activity_progress, burst, dress_overlays};
use crate::pages::skin_art::{self, Pose};
use crate::panel::DailyReward;
use crate::*;
use chrono::Timelike;
use eat::EatFx;
use gpui::{MouseButton, ObjectFit, Pixels, Point, Render, Subscription};
use piggy_core::animalese::Typewriter;
use piggy_core::dialogue::{self, Activity, Dialogue, Situation};
use piggy_core::motion::desktop::{
    DesktopLife, DesktopMotion as Clip, Transform, hold_transform, release_transform,
};
use piggy_core::motion::pet_snap::{PetSnap, SnapPose};
use piggy_core::motion::{PetMotion, PetMotionState, breathing, pose_blend};
use piggy_core::voice::VoiceEvent;
use speech::{Bubble, SPEECH_TIME};
use std::collections::HashMap;
use std::sync::Arc;

const WIDTH: f32 = 174.0;
// The transparent margins accommodate five lines above the largest sprite and
// either a timer and nickname or panel-adjacent speech below it. The persisted
// position stays sprite-relative.
const HEADROOM: f32 = 90.;
const HEIGHT: f32 = BASELINE + 136.;
const VISITOR_SLOT: f32 = 82.0;
const VISITOR_SIZE: f32 = 68.0;
const PIG_SIZE: f32 = 72.0;
const SPRITE_PIVOT: (f32, f32) = (0.5, 0.85);
const BOX_SIZE: f32 = 64.0;
const BASELINE: f32 = 137.0 + HEADROOM;
const INPUT_MARGIN: f32 = 4.0;
const INITIAL_POSITION: (i32, i32) = (455, 135);
const REACTION_TIME: Duration = Duration::from_secs(3);
const TALK_INTERVAL: Duration = Duration::from_secs(60);

#[derive(Default)]
pub(crate) struct Talk {
    script: Dialogue,
    next: Option<Instant>,
    turn: usize,
    contact: Option<&'static str>,
}

const MOTION_TIME: Duration = Duration::from_millis(1500);

pub(crate) struct PetFeedback {
    state: PetMotionState,
    line: String,
    started: Instant,
    effect: Option<sound::Effect>,
    contact: Option<&'static str>,
    food: Option<String>,
    prop: Option<&'static str>,
}

pub(crate) struct DesktopPet {
    model: Entity<PiggyPanel>,
    _observe: Subscription,
    started: Instant,
    last_feedback: Option<Instant>,
    eat: Option<EatFx>,
    last_dev_walk: Option<Instant>,
    cached_preview: Option<&'static str>,
    last_sprite: Option<Arc<gpui::RenderImage>>,
    previous_sprite: Option<(Arc<gpui::RenderImage>, Instant)>,
    next_quiet_frame: Option<Instant>,
    static_wake: bool,
    initial_position: Option<(i32, i32)>,
    motion: PetMotion,
    life: DesktopLife,
    speech: Bubble,
    visitor_speech: HashMap<String, Typewriter>,
    moved_on_wayland: bool,
    floating_speech: Option<FloatingSpeech>,
    promote_started: Option<Instant>,
    landing: Option<(Instant, f32)>,
    art_keys: [String; Pose::ALL.len()],
    emojis: HashMap<&'static str, Option<Arc<gpui::RenderImage>>>,
    press: Option<Press>,
    snap: PetSnap,
    hand_frames: Option<[SkinMask; 5]>,
    x11: Option<desktop_x11::PetX11>,
    x11_origin: Option<(i32, i32)>,
    wayland: bool,
    box_art: SkinMask,
    art_cache: HashMap<String, [SkinMask; 2]>,
    art_source: Option<ArtSource>,
    cached_custom: bool,
    flight: Option<InteractiveMove>,
    last_input: Option<[Option<Rect>; 8]>,
    layout: PetLayout,
    visitor_art: HashMap<String, SkinMask>,
    last_attachment: Option<desktop::PetAttachment>,
    walk_offset: f32,
    walk_home: Option<(i32, i32)>,
    walk_direction: f32,
    walked: bool,
}

#[derive(PartialEq, Eq)]
enum ArtSource {
    Soul,
    Pig { skin: String, form: String },
}

struct InteractiveMove {
    started: Instant,
    returned: bool,
    left_window: bool,
}

// A compositor may send an enter during the handoff. Keep quick releases
// pending until the short grace period ends, even without further motion.
fn land_if_released(
    flight: &mut Option<InteractiveMove>,
    landing: &mut Option<(Instant, f32)>,
    returned: bool,
    now: Instant,
) -> bool {
    let Some(active) = flight else { return false };
    active.returned |= returned;
    let age = now.saturating_duration_since(active.started);
    let fallback = if active.left_window {
        Duration::from_secs(30)
    } else {
        Duration::from_millis(900)
    };
    if age < Duration::from_millis(50) || (!active.returned && age < fallback) {
        return false;
    }
    *flight = None;
    *landing = Some((now, 0.));
    true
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
    began: Instant,
    last_move: Instant,
    velocity: f32,
    contact: &'static str,
}

impl Press {
    fn motion(&mut self, position: Point<Pixels>, now: Instant) -> bool {
        let net = |from: Point<Pixels>| {
            f32::from(position.x - from.x).hypot(f32::from(position.y - from.y))
        };
        let dt = now.saturating_duration_since(self.last_move).as_secs_f32();
        if dt > 0. {
            let current = f32::from(position.x - self.last.x) / dt;
            self.velocity = (0.4 * self.velocity + 0.6 * current).clamp(-2200., 2200.);
        }
        self.last_move = now;
        self.moved |= net(self.local) >= 4.;
        let step = net(self.last);
        self.last = position;
        if self.moved {
            return false;
        }
        if now.duration_since(self.stroke_started) > Duration::from_millis(1200) {
            self.stroke_distance = 0.;
            self.stroke_started = now;
        }
        self.stroke_distance += step;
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

fn contact_glyph(x: f32, y: f32) -> &'static str {
    if y > 0.8 {
        "🐾"
    } else if x > 0.8 && y < 0.45 {
        "🌀"
    } else if x < 0.42 && y > 0.58 {
        "💦"
    } else if x < 0.45 && y < 0.38 {
        "〰️"
    } else if x < 0.5 {
        "❤️"
    } else if y > 0.6 {
        "😆"
    } else {
        "✨"
    }
}

fn position(save: Option<&NativeSave>) -> Option<(i32, i32)> {
    let pig = &save?.pig;
    let x = pig.get("desktopPetX")?.as_i64()?;
    let y = pig.get("desktopPetY")?.as_i64()?;
    Some((i32::try_from(x).ok()?, i32::try_from(y).ok()?))
}

fn sprite_size(view: &PanelView) -> f32 {
    let base = if view.hatched { PIG_SIZE } else { BOX_SIZE };
    base * f32::from(view.scene_scale) / 100.
}

/// Surface coordinates are logical pixels. Grow the transparent margins
/// independently of the sprite so either percentage can reach its maximum.
#[derive(Clone, Copy, PartialEq)]
struct PetLayout {
    host_width: f32,
    width: f32,
    baseline: f32,
    height: f32,
}

impl PetLayout {
    fn new(view: &PanelView, visitors: usize) -> Self {
        let bubble = f32::from(view.bubble_scale) / 100.;
        let pig = sprite_size(view);
        let host_width = WIDTH
            .max((pig * 1.55).ceil())
            .max((168. * bubble).ceil() + 6.);
        // Keep the center integral as speech grows, so adjacent percentages
        // don't alternate between two anchors during a drag.
        let host_width = (host_width * 0.5).ceil() * 2.;
        let baseline = BASELINE.max((pig + 120. * bubble + 42.).ceil());
        Self {
            host_width,
            width: host_width + desktop_pet_width(visitors) - WIDTH,
            baseline,
            height: baseline + (HEIGHT - BASELINE).max((104. * bubble).ceil() + 18.),
        }
    }

    fn offset(self) -> (f32, f32) {
        (
            (self.host_width - WIDTH) / 2.,
            self.baseline - BASELINE + HEADROOM,
        )
    }

    fn size(self) -> gpui::Size<Pixels> {
        size(px(self.width), px(self.height))
    }
}

pub(crate) fn open(model: &Entity<PiggyPanel>, cx: &mut App) -> gpui::Result<()> {
    let saved = position(model.read(cx).save.as_ref());
    let layout = PetLayout::new(&model.read(cx).view, 0);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                layout.size(),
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
                    let model = model.read(cx);
                    pet.prepare_art(&model.view, model.dev.art);
                    cx.notify();
                });
                cx.observe_window_activation(window, |pet: &mut DesktopPet, window, cx| {
                    if window.is_window_active() && window.is_window_hovered() {
                        pet.pointer_returned(cx);
                    }
                })
                .detach();
                let mut pet =
                    DesktopPet::new(model.clone(), observe, started, saved, window, layout);
                let state = model.read(cx);
                pet.prepare_art(&state.view, state.dev.art);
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
        layout: PetLayout,
    ) -> Self {
        let mut life = DesktopLife::new(now_ms() as u64);
        if std::env::var_os("PIGGY_TRACE_ATTACHMENT").is_some()
            && let Ok(delay) = std::env::var("PIGGY_BENCH_PET_WALK_AT_MS")
            && let Ok(delay) = delay.parse()
        {
            life.walk_at(Duration::from_millis(delay));
        }
        Self {
            model,
            _observe: observe,
            started,
            last_feedback: None,
            eat: None,
            last_dev_walk: None,
            cached_preview: None,
            last_sprite: None,
            previous_sprite: None,
            next_quiet_frame: None,
            static_wake: false,
            initial_position,
            motion: PetMotion::default(),
            life,
            speech: Bubble::new(started),
            visitor_speech: HashMap::new(),
            moved_on_wayland: false,
            floating_speech: None,
            promote_started: None,
            landing: None,
            art_keys: Default::default(),
            emojis: HashMap::new(),
            press: None,
            snap: PetSnap::default(),
            hand_frames: None,
            x11: None,
            x11_origin: None,
            wayland: platform::PlatformKind::detect() == platform::PlatformKind::Wayland,
            box_art: SkinMask::from_image(
                SkinMask::emoji(window, "📦").unwrap_or_else(|| SkinMask::load("default")),
                BOX_SIZE as u32,
            ),
            art_cache: HashMap::new(),
            art_source: None,
            cached_custom: false,
            flight: None,
            last_input: None,
            layout,
            visitor_art: HashMap::new(),
            last_attachment: None,
            walk_offset: 0.,
            walk_home: None,
            walk_direction: 1.,
            walked: false,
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
            let (dx, dy) = self.layout.offset();
            self.x11_origin = Some(x11.move_to(
                x.saturating_sub(x11.pixels(dx)),
                y.saturating_sub(x11.pixels(dy)),
                self.layout.width,
                self.layout.height,
            ));
            self.x11 = Some(x11);
            let model = self.model.clone();
            let state = model.read(cx);
            self.prepare_art(&state.view, state.dev.art);
        }
        if let Some(x11) = &mut self.x11 {
            x11.sync_level(self.model.read(cx).view.always_on_top);
        }
        // The X11 input shape can move out from beneath an in-flight drag.
        if self.press.as_ref().is_some_and(|press| press.moved)
            && self.x11.as_ref().is_some_and(|x11| x11.drag_released())
        {
            self.finish_drag(cx);
        }
    }

    fn prepare_visitor_art(&mut self, visitors: &[DesktopVisitor], window: &Window) {
        for visitor in visitors {
            let key = visitor_art_key(visitor);
            self.visitor_art.entry(key.to_owned()).or_insert_with(|| {
                let art = match key {
                    "box" => SkinMask::emoji(window, "📦"),
                    "grave" => SkinMask::emoji(window, "🪦"),
                    _ => None,
                }
                .unwrap_or_else(|| SkinMask::load(key));
                SkinMask::from_image(art, VISITOR_SIZE as u32)
            });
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

    fn prepare_art(&mut self, view: &PanelView, preview: Option<&'static str>) {
        let size = sprite_size(view);
        let extent = self
            .x11
            .as_ref()
            .map_or_else(|| size.round() as i32, |x11| x11.pixels(size))
            .max(1) as u32;
        let (skin, form) = skin_art::look(view);
        let source = if !view.hatched {
            None
        } else if view.dead {
            Some(ArtSource::Soul)
        } else {
            Some(ArtSource::Pig {
                skin: skin.into(),
                form: form.into(),
            })
        };
        if source != self.art_source {
            if let (
                Some(ArtSource::Pig { form: before, .. }),
                Some(ArtSource::Pig { form: after, .. }),
            ) = (&self.art_source, &source)
                && before != after
            {
                self.promote_started = Some(Instant::now());
            }
            self.art_cache.clear();
            self.cached_preview = None;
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
                        self.art_keys[pose as usize] = key.clone();
                        self.cache_art(key, extent);
                    }
                }
            }
            self.art_source = source;
        }
        if !view.hatched {
            self.box_art.resize_mask(extent);
        }
        if self.cached_preview != preview {
            if let Some(old) = self.cached_preview
                && !self.art_keys.iter().any(|key| key == old)
            {
                self.art_cache.remove(old);
            }
            if let Some(preview) = preview {
                self.cache_art(preview.into(), extent);
            }
            self.cached_preview = preview;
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

    fn begin_drag(
        &mut self,
        position: Point<Pixels>,
        contact: &'static str,
        cx: &mut Context<Self>,
    ) {
        self.flight = None;
        self.landing = None;
        self.snap.press(self.started.elapsed());
        self.model.update(cx, |state, _| {
            state.talk.next = Some(Instant::now() + TALK_INTERVAL);
            state.touch_desktop_pet();
        });
        self.press = Some(Press {
            local: position,
            pointer: self.x11.as_ref().and_then(|x11| x11.pointer()),
            origin: self.x11.as_ref().and_then(|x11| x11.origin()),
            moved: false,
            last: position,
            stroke_started: Instant::now(),
            stroke_distance: 0.,
            last_pat: None,
            began: Instant::now(),
            last_move: Instant::now(),
            velocity: 0.,
            contact,
        });
        cx.notify();
    }

    fn pointer_returned(&mut self, cx: &mut Context<Self>) {
        if land_if_released(&mut self.flight, &mut self.landing, true, Instant::now()) {
            cx.notify();
        }
    }

    fn drag(&mut self, event: &gpui::MouseMoveEvent, window: &Window, cx: &mut Context<Self>) {
        if event.pressed_button != Some(MouseButton::Left) {
            self.pointer_returned(cx);
            if self.press.as_ref().is_some_and(|p| p.moved) {
                self.finish_drag(cx);
                cx.notify();
            }
            return;
        }
        let Some(press) = self.press.as_mut() else {
            return;
        };
        let was_moved = press.moved;
        if press.motion(event.position, Instant::now()) {
            self.model.update(cx, |state, cx| {
                state.desktop_care(press.contact);
                cx.notify();
            });
        }
        if !press.moved {
            return;
        }
        self.snap.cancel();
        if let Some(x11) = &self.x11
            && let (Some(pointer), Some((x, y)), Some(current)) =
                (press.pointer, press.origin, x11.pointer())
        {
            let (dx, dy) = (current.0 - pointer.0, current.1 - pointer.1);
            self.x11_origin =
                Some(x11.move_to(x + dx, y + dy, self.layout.width, self.layout.height));
        } else if !was_moved {
            self.moved_on_wayland = self.wayland;
            window.start_window_move();
            self.flight = Some(InteractiveMove {
                started: Instant::now(),
                returned: false,
                left_window: false,
            });
            // Wayland owns the pointer grab for the rest of the move and
            // may consume the release instead of sending it to the pet.
            self.press = None;
        }
        cx.notify();
    }

    fn finish_drag(&mut self, cx: &mut Context<Self>) -> Option<&'static str> {
        let press = self.press.take()?;
        if press.moved
            && let Some((x, y)) = self.x11_origin
        {
            self.model.update(cx, |state, cx| {
                let (dx, dy) = self.layout.offset();
                state.persist_pet_position(
                    x + self.x11.as_ref().map_or(0, |x11| x11.pixels(dx)),
                    y + self.x11.as_ref().map_or(0, |x11| x11.pixels(dy)),
                );
                cx.notify();
            });
        }
        if press.moved {
            let velocity = if press.last_move.elapsed() < Duration::from_millis(60)
                && !desktop::pet_panel_open(cx)
            {
                press.velocity
            } else {
                0.
            };
            self.landing = Some((Instant::now(), velocity));
        }
        (!press.moved && press.last_pat.is_none()).then_some(press.contact)
    }

    fn release(&mut self, cx: &mut Context<Self>) {
        self.pointer_returned(cx);
        if self.press.is_some() {
            self.snap.release(self.started.elapsed());
        }
        if let Some(contact) = self.finish_drag(cx) {
            self.model.update(cx, |state, cx| {
                if state.view.hatched {
                    state.desktop_care(contact);
                } else {
                    state.poke_box();
                }
                cx.notify();
            });
        }
        cx.notify();
    }

    fn emoji_art(
        &mut self,
        window: &Window,
        glyph: &'static str,
    ) -> Option<Arc<gpui::RenderImage>> {
        self.emojis
            .entry(glyph)
            .or_insert_with(|| {
                SkinMask::emoji(window, glyph).map(|image| SkinMask::from_image(image, 24).image)
            })
            .clone()
    }

    fn walk(&mut self, now: Duration, eligible: bool, pig: f32) -> Option<(bool, Duration)> {
        let native = self.x11.as_ref().zip(self.x11_origin);
        let margin = ((self.layout.host_width - pig) * 0.5 - 7.).max(0.);
        let sample = self
            .life
            .walk(now, eligible, if native.is_some() { 300. } else { margin });
        if let Some(sample) = sample {
            if !self.walked {
                self.walk_home = self.x11_origin;
                self.walk_direction = native.map_or(-self.walk_direction, |(x11, (x, _))| {
                    x11.toward_center(x, self.layout.width)
                });
            }
            self.walked = true;
            let offset = sample.distance * self.walk_direction;
            if let Some((x11, origin)) = native
                && let Some((home_x, home_y)) = self.walk_home
            {
                let step = x11.pixels(offset);
                let desired = home_x + step;
                if origin.0 != desired {
                    self.x11_origin =
                        Some(x11.move_to(desired, home_y, self.layout.width, self.layout.height));
                }
            } else {
                self.walk_offset = offset;
            }
            let left = (self.walk_direction < 0.) != sample.returning;
            return Some((left, sample.age));
        }
        if self.walked
            && eligible
            && let (Some((x11, origin)), Some(home)) = (native, self.walk_home)
            && origin != home
        {
            self.x11_origin =
                Some(x11.move_to(home.0, home.1, self.layout.width, self.layout.height));
        }
        self.walked = false;
        self.walk_home = None;
        // Wayland has a fixed toplevel origin, so settle the art back within it.
        self.walk_offset *= 0.78;
        if self.walk_offset.abs() < 0.05 {
            self.walk_offset = 0.;
        }
        None
    }
}

fn paint_sprite(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    image: Arc<gpui::RenderImage>,
    transform: Transform,
    origin: (f32, f32),
) {
    let pivot = bounds.origin + point(bounds.size.width * origin.0, bounds.size.height * origin.1);
    let mut sprite = ObjectFit::Contain.get_bounds(bounds, image.size(0));
    let dw = sprite.size.width * (transform.sx - 1.);
    let dh = sprite.size.height * (transform.sy - 1.);
    sprite.origin.x -= dw * origin.0;
    sprite.origin.y -= dh * origin.1;
    sprite.size.width += dw;
    sprite.size.height += dh;
    if transform.degrees == 0. {
        let _ = window.paint_image_subpixel(sprite, image);
    } else {
        let _ = window.paint_image_rotated(
            sprite,
            image,
            pivot,
            gpui::Radians(transform.degrees.to_radians()),
        );
    }
}

fn load_hand_frames() -> [SkinMask; 5] {
    let sheet = image::load_from_memory(include_bytes!("../assets/animations/pet-hand/hand.webp"))
        .expect("bundled pet hand decodes");
    std::array::from_fn(|index| {
        let frame = sheet.crop_imm(index as u32 * 256, 0, 256, 256);
        SkinMask::from_image(frame, 0)
    })
}

fn render_image(mut rgba: image::RgbaImage) -> Arc<gpui::RenderImage> {
    for pixel in rgba.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    Arc::new(gpui::RenderImage::new(vec![image::Frame::new(rgba)]))
}

fn hand_geometry(
    pose: SnapPose,
    (left, top, right, bottom): (f32, f32, f32, f32),
) -> (Rect, (f32, f32)) {
    let ratio = (bottom - top) / 78.90625;
    let edge = 514. * (105. / 500.) * ratio;
    let pivot = (18. / 514., pose.wrist / 514.);
    let x = (left + right) / 2. - 59. * ratio - pivot.0 * edge;
    let y = bottom + (pose.hand_y - 109.453125) * ratio - pivot.1 * edge;
    ((x, y, edge, edge), pivot)
}

fn placed((x, y, width, height): Rect) -> Div {
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(width))
        .h(px(height))
}

fn input_changed<const N: usize>(previous: &[Option<Rect>; N], next: &[Option<Rect>; N]) -> bool {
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

/// The xdg_positioner anchor is geometry-local. Round both edges before
/// subtraction so fractional pet scales cannot shift the lower edge by a pixel.
fn popup_geometry(top: f32, bottom: f32, height: f32) -> (f32, f32) {
    let inset = (top - desktop_placement::GAP).max(0.).round();
    let end = (bottom + desktop_placement::GAP).min(height).round();
    (inset, end - inset)
}

fn input_bounds(
    (x, y, width, height): Rect,
    window_width: f32,
    window_height: f32,
) -> Bounds<Pixels> {
    let left = (x - INPUT_MARGIN).floor().max(0.);
    let top = (y - INPUT_MARGIN).floor().max(0.);
    let right = (x + width + INPUT_MARGIN).ceil().min(window_width);
    let bottom = (y + height + INPUT_MARGIN).ceil().min(window_height);
    Bounds::new(
        point(px(left), px(top)),
        size(px(right - left), px(bottom - top)),
    )
}

pub(crate) fn desktop_pet_width(visitor_count: usize) -> f32 {
    WIDTH + visitor_count.min(3) as f32 * VISITOR_SLOT
}

fn visitor_art_key(visitor: &DesktopVisitor) -> &str {
    match visitor.action.as_str() {
        "box" => "box",
        "grave" => "grave",
        _ if skin_art::bytes(&visitor.skin).is_some() => &visitor.skin,
        _ => "default",
    }
}

struct VisitorFrame<'a> {
    visitor: &'a DesktopVisitor,
    art: &'a SkinMask,
    sprite: Rect,
    name: Option<Rect>,
    scale: f32,
    bubble: Rect,
    reaction: Rect,
    motion: Transform,
}

impl<'a> VisitorFrame<'a> {
    fn new(
        visitor: &'a DesktopVisitor,
        art: &'a SkinMask,
        slot: (usize, PetLayout),
        now: Duration,
        intensity: f32,
        scale: f32,
        names: bool,
    ) -> Self {
        let (index, layout) = slot;
        let left = layout.host_width + index as f32 * VISITOR_SLOT;
        let [name, bubble, reaction] = visitor_bounds(left, &visitor.name, scale, layout.baseline);
        let (y, sx, sy) = breathing(
            now + Duration::from_millis(index as u64 * 450),
            Duration::from_millis(2400),
            intensity * 0.65,
        );
        let bounce = visitor
            .reaction_age_secs
            .filter(|age| *age < 0.6)
            .map(|age| Clip::Pet.sample(Duration::from_secs_f32(age), intensity * 0.8));
        let motion = Transform {
            y: y + bounce.map_or(0., |bounce| bounce.y),
            sx: sx * bounce.map_or(1., |bounce| bounce.sx),
            sy: sy * bounce.map_or(1., |bounce| bounce.sy),
            opacity: if visitor.action == "out" { 0.58 } else { 1. },
            ..Default::default()
        };
        Self {
            visitor,
            art,
            sprite: (
                left + 7.,
                layout.baseline - VISITOR_SIZE,
                VISITOR_SIZE,
                VISITOR_SIZE,
            ),
            name: names.then_some(name),
            scale,
            bubble,
            reaction,
            motion,
        }
    }

    fn status(&self) -> Option<&str> {
        self.visitor
            .reaction
            .as_deref()
            .or(match self.visitor.action.as_str() {
                "out" => Some("出门"),
                "box" => Some("待拆盒"),
                "grave" => Some("已长眠"),
                _ => None,
            })
    }

    fn overlays(&self) -> impl Iterator<Item = Rect> {
        [
            self.name,
            self.visitor.bubble.as_ref().map(|_| self.bubble),
            self.status().map(|_| self.reaction),
        ]
        .into_iter()
        .flatten()
    }

    fn render(&self, cx: &mut Context<DesktopPet>) -> Div {
        let player_id = self.visitor.player_id.clone();
        let sprite = self.sprite;
        let motion = self.motion;
        let image = self.art.image.clone();
        let root = div()
            .child(
                placed(sprite)
                    .id(gpui::SharedString::from(format!(
                        "desktop-visitor-{player_id}"
                    )))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.model
                            .update(cx, |panel, cx| panel.pet_online_visitor(&player_id, cx));
                    }))
                    .opacity(motion.opacity)
                    .child(
                        gpui::canvas(
                            |_, _, _| (),
                            move |bounds, (), window, _| {
                                paint_sprite(window, bounds, image, motion, SPRITE_PIVOT)
                            },
                        )
                        .size_full(),
                    ),
            )
            .when_some(self.name, |root, name| {
                root.child(visitor_pill(name, &self.visitor.name, 1, self.scale))
            });
        root.when_some(self.visitor.bubble.as_deref(), |root, line| {
            root.child(visitor_pill(self.bubble, line, 3, self.scale))
        })
        .when_some(self.status(), |root, line| {
            root.child(visitor_pill(self.reaction, line, 1, self.scale))
        })
    }
}

fn centered_pill(available: f32, center: f32, y: f32, width: f32, height: f32) -> Rect {
    let width = width.min(available - 6.);
    (
        (center - width / 2.)
            .clamp(3., available - 3. - width)
            .round(),
        y.round(),
        width,
        height,
    )
}

fn name_pill_width(text: &str, scale: f32, max_width: f32) -> f32 {
    let units = text
        .chars()
        .map(|ch| if ch.is_ascii() { 0.62 } else { 1.05 })
        .sum::<f32>();
    let text_w = (units * 9.5 * scale).ceil();
    let pad = (18. * scale).max(16.).ceil();
    let min_w = (28. * scale).max(26.).ceil().min(max_width);
    (text_w + pad).clamp(min_w, max_width)
}

fn visitor_bounds(left: f32, name: &str, scale: f32, baseline: f32) -> [Rect; 3] {
    let line = (12. * scale).ceil();
    let h = line + 10.;
    let top = baseline - VISITOR_SIZE;
    let reaction_y = top - h - 6.;
    let chat_height = line * 3. + 10.;
    let name_w = name_pill_width(name, scale, 76.);
    let name_x = (left + 7. + VISITOR_SIZE / 2. - name_w / 2.).round();
    [
        (name_x, baseline + 3., name_w, h),
        (left + 2., reaction_y - 4. - chat_height, 78., chat_height),
        (left + 4., reaction_y, 74., h),
    ]
}

fn visitor_pill(rect: Rect, text: &str, lines: usize, scale: f32) -> Div {
    let font = if lines == 1 {
        let units = text
            .chars()
            .map(|ch| if ch.is_ascii() { 0.65 } else { 1. })
            .sum::<f32>();
        (9.5 * scale).min((rect.2 - 18.) / units.max(1.)).max(8.)
    } else {
        9.5 * scale
    };
    pill(rect)
        .px(px(7.))
        .py(px(4.))
        .text_size(px(font))
        .line_height(px((12. * scale).ceil()))
        .text_center()
        .child(
            div()
                .w_full()
                .min_w_0()
                .overflow_hidden()
                .when(lines == 1, |d| d.truncate())
                .when(lines > 1, |d| d.line_clamp(lines))
                .child(text.to_owned()),
        )
}

fn pill(bounds: Rect) -> Div {
    placed(bounds)
        .rounded(px((bounds.3 / 2.).min(15.)))
        .border_1()
        .border_color(rgb(theme::BORDER_LIGHT))
        .bg(rgb(theme::BG_INPUT))
        .text_color(rgb(theme::TEXT_BODY))
        .flex()
        .items_center()
        .justify_center()
}

fn activity_pill(
    progress: crate::desktop_visuals::ActivityProgress,
    rect: Rect,
    style: ProgressBarStyle,
    scale: f32,
) -> Div {
    let tomato = matches!(progress.kind, ActivityKind::Pomodoro);
    let accent = if tomato { 0xfc736d } else { theme::PRIMARY };
    let badge = div()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .size(px(17. * scale))
        .rounded_full()
        .bg(rgb(if tomato { 0xfffaf0 } else { 0xffebc5 }))
        .child(emoji_span(progress.icon, 12. * scale));
    pill(rect)
        .rounded_full()
        .whitespace_nowrap()
        .gap(px(5. * scale))
        .shadow(vec![theme::tile_shadow(2.)])
        .bg(rgb(if tomato { accent } else { 0xfffaf0 }))
        .border_color(rgb(if tomato { 0xea5d54 } else { 0xe9c88f }))
        .text_color(rgb(if tomato { 0xffffff } else { theme::TEXT }))
        .child(badge)
        .when(style != ProgressBarStyle::BarOnly, |d| {
            d.child(
                div()
                    .flex_none()
                    .font_family("DejaVu Sans Mono")
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(10.5 * scale))
                    .line_height(px(13. * scale))
                    .child(progress.time()),
            )
        })
        .when(style != ProgressBarStyle::TimeOnly, |d| {
            let width = if style == ProgressBarStyle::Both {
                38.
            } else {
                67.
            } * scale;
            d.child(
                div()
                    .flex_none()
                    .w(px(width))
                    .h(px(5. * scale))
                    .rounded_full()
                    .bg(rgb(if tomato { 0xdb534c } else { 0xefe0c7 }))
                    .child(
                        div()
                            .h_full()
                            .w(px(width * progress.fraction))
                            .rounded_full()
                            .bg(rgb(if tomato { 0xfffaf0 } else { accent })),
                    ),
            )
        })
}

// Wayland does not expose the toplevel's screen position after a move.
// Let the compositor flip speech below the pet when headroom is offscreen.
#[derive(Clone, PartialEq)]
pub(crate) struct FloatingSpeech {
    style: SpeechStyle,
    text: String,
    size: gpui::Size<Pixels>,
    alpha: f32,
}

impl FloatingSpeech {
    pub(crate) fn size(&self) -> gpui::Size<Pixels> {
        self.size
    }
}

impl Render for FloatingSpeech {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.style.render(
            (0., 0., self.size.width.into(), self.size.height.into()),
            self.text.clone(),
            self.alpha,
        )
    }
}

#[derive(Clone, Copy, PartialEq)]
struct SpeechStyle {
    font: f32,
    line: f32,
    x: f32,
    y: f32,
    limit: f32,
    max_width: f32,
    min_width: f32,
}

impl SpeechStyle {
    fn new(scale: f32) -> Self {
        Self {
            font: 10.5 * scale,
            line: (10.5 * scale * 1.45).ceil(),
            x: (11. * scale).ceil(),
            y: (6. * scale).ceil(),
            limit: 104. * scale,
            max_width: (168. * scale).ceil(),
            min_width: (76. * scale).ceil(),
        }
    }

    fn bounds(
        self,
        text_width: f32,
        lines: usize,
        center: f32,
        bottom: f32,
        available: f32,
    ) -> Rect {
        let width = (text_width.ceil() + 2. * self.x + 6.).clamp(self.min_width, self.max_width);
        let inset = 2. * self.y + 4.;
        let max_lines = ((self.limit.min(bottom - 3.) - inset) / self.line)
            .floor()
            .max(1.);
        let height = (lines.max(1) as f32).min(max_lines) * self.line + inset;
        centered_pill(available, center, bottom - height, width, height)
    }

    fn measure(
        self,
        window: &Window,
        text: &str,
        center: f32,
        bottom: f32,
        available: f32,
    ) -> Rect {
        let mut font = window.text_style().font();
        font.weight = FontWeight::SEMIBOLD;
        let run = gpui::TextRun {
            len: text.len(),
            font,
            color: rgb(theme::TEXT_BODY).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let inner = self.max_width - 2. * self.x - 6.;
        let lines = window
            .text_system()
            .shape_text(
                text.to_owned().into(),
                px(self.font),
                &[run],
                Some(px(inner)),
                None,
            )
            .unwrap_or_default();
        let width = lines
            .iter()
            .map(|l| f32::from(l.width()))
            .fold(0., f32::max);
        let count = lines.iter().map(|l| l.wrap_boundaries.len() + 1).sum();
        self.bounds(width, count, center, bottom, available)
    }

    fn render(self, bounds: Rect, text: String, alpha: f32) -> Div {
        pill(bounds)
            .opacity(alpha)
            .border_2()
            .px(px(self.x))
            .py(px(self.y))
            .text_size(px(self.font))
            .line_height(px(self.line))
            .font_weight(FontWeight::SEMIBOLD)
            .child(
                div()
                    .id(gpui::SharedString::from(format!("speech-{text}")))
                    .size_full()
                    .min_w_0()
                    .overflow_y_scroll()
                    .text_center()
                    .child(text),
            )
    }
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
    fn emoji(window: &Window, glyph: &str) -> Option<image::DynamicImage> {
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
        Some(rgba.into())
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
        let image = render_image(source.to_rgba8());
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
        let mut visitors = self.model.read(cx).online.desktop_visitors();
        let layout = PetLayout::new(&self.model.read(cx).view, visitors.len());
        let resized = self.layout != layout;
        if resized {
            if let (Some(x11), Some((x, y))) = (&self.x11, self.x11_origin) {
                let (old_x, old_y) = self.layout.offset();
                let (new_x, new_y) = layout.offset();
                self.x11_origin = Some(x11.move_to(
                    x + x11.pixels(old_x - new_x),
                    y + x11.pixels(old_y - new_y),
                    layout.width,
                    layout.height,
                ));
            }
            self.layout = layout;
            self.last_input = None;
            if !self.wayland {
                window.resize(layout.size());
            }
        }
        let width = layout.width;
        self.prepare_visitor_art(&visitors, window);
        let model = self.model.read(cx);
        let view = &model.view;
        piggy_ui::components::use_system_emoji(view.emoji_style == "text");
        let boxed = !view.hatched;
        let dead = view.dead;
        let quiet = view.quiet;
        let intensity = f32::from(view.anim_intensity) / 100.;
        let platform_pending = !self.wayland && self.x11.is_none() && now < Duration::from_secs(2);
        let progress = activity_progress(view, &model.pomodoro, now_ms());
        let sick = !boxed && !dead && (view.needed_cure.is_some() || view.health <= 1);
        let resting = self.press.is_none()
            && model.save.as_ref().is_some_and(|save| {
                save.pig["sleeping"].as_bool() == Some(true)
                    || save.pig["energy"]
                        .as_f64()
                        .is_some_and(|energy| energy <= 0.2)
            });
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
            if feedback.effect == Some(sound::Effect::Feed) && !boxed && !dead {
                EatFx::start(
                    &mut self.eat,
                    window,
                    feedback.food.as_deref().unwrap_or("🍎"),
                    feedback.started,
                );
            }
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
        let pig = sprite_size(view);
        let feedback_allows_snap =
            effect.is_none() || effect.is_some_and(|(effect, _)| effect == sound::Effect::Pet);
        if boxed
            || dead
            || sick
            || resting
            || quiet
            || view.needs_name()
            || progress.is_some()
            || !feedback_allows_snap
            || celebration.is_some_and(|(_, age)| age < Duration::from_millis(950))
        {
            self.snap.cancel();
        }
        let preview = model
            .device
            .preview
            .filter(|start| start.elapsed() < Duration::from_secs(2))
            .filter(|_| {
                model.route == Route::App(AppKey::Settings)
                    && model.settings_section == Some(SettingsSection::SoundMotion)
                    && desktop::pet_panel_open(cx)
            });
        let snap = if let Some(start) = preview {
            let mut sample = PetSnap::default();
            sample.press(Duration::ZERO);
            sample.sample(start.elapsed(), intensity.max(0.5))
        } else {
            self.snap.sample(now, intensity)
        };
        let direct_pat = feedback.is_some_and(|feedback| feedback.contact.is_some());
        let home_idle = !boxed
            && !dead
            && !view.needs_name()
            && !resting
            && !sick
            && progress.is_none()
            && feedback.is_none()
            && self.press.is_none()
            && snap.is_none()
            && intensity > 0.;
        let own_time = home_idle && !desktop::pet_panel_open(cx);
        let forced_motion = model
            .dev
            .motion
            .map(|(clip, start)| (clip, start, start.elapsed()));
        let forced_walk = forced_motion
            .filter(|(clip, _, age)| *clip == Clip::Walk && *age < Duration::from_secs(6));
        if let Some((_, start, _)) = forced_walk
            && self.last_dev_walk != Some(start)
        {
            self.last_dev_walk = Some(start);
            self.life.walk_at(now);
        }
        let walk = self.walk(
            now,
            forced_walk.is_some() || (own_time && view.desktop_walk && !quiet),
            pig,
        );
        let forced_idle = forced_motion
            .filter(|(clip, _, age)| *clip != Clip::Walk && *age < clip.idle_duration())
            .map(|(clip, _, age)| (clip, age));
        let idle = forced_idle.or_else(|| self.life.idle(now, own_time && walk.is_none()));
        let sleeping = resting || idle.is_some_and(|(clip, _)| clip == Clip::Nap);
        let blink = self
            .life
            .blink(now, home_idle && walk.is_none() && idle.is_none());
        let frame = self.motion.advance(now, walk.is_some(), sleeping, sick);
        let instant = Instant::now();
        if let Some(flight) = &mut self.flight {
            let hovered = window.is_window_hovered();
            let returned = flight.left_window && hovered;
            flight.left_window |= !hovered;
            land_if_released(&mut self.flight, &mut self.landing, returned, instant);
        }
        let pose = if blink && self.flight.is_none() {
            Pose::Blink
        } else {
            Pose::Idle
        };
        let eat = self
            .eat
            .as_ref()
            .filter(|fx| !boxed && !dead && fx.active());
        let mirrored = walk.is_some_and(|(left, _)| !left);
        let stable_x = (layout.host_width - pig) * 0.5 + self.walk_offset;
        let stable_y = layout.baseline
            - pig
            - if boxed {
                17.
            } else if dead {
                9.
            } else {
                0.
            };
        let royal = skin_art::look(view).1 == "king";
        let animation = match effect {
            _ if forced_idle.is_some() => forced_idle,
            Some((sound::Effect::Poke(count), age)) => {
                Some((Clip::Poke, if count == 1 { age / 2 } else { age }))
            }
            Some((sound::Effect::Pet, age)) if !direct_pat => Some((Clip::Pet, age)),
            Some((sound::Effect::Feed, _)) => None,
            Some((sound::Effect::Play, age)) => Some((Clip::Play, age)),
            Some((sound::Effect::Bathe, age)) => Some((Clip::Bathe, age)),
            Some((sound::Effect::Hatch, age)) => Some((Clip::Jump, age)),
            _ if boxed => Some((Clip::Box, now)),
            _ if dead => Some((Clip::Haunt, now)),
            _ if let Some((_, age)) = walk => Some((Clip::Walk, age)),
            _ if let Some(progress) = progress => Some((
                match (progress.kind, royal) {
                    (ActivityKind::Study | ActivityKind::Pomodoro, true) => Clip::KingStudy,
                    (ActivityKind::Work, true) => Clip::KingWork,
                    (ActivityKind::Trip, true) => Clip::KingWalk,
                    (ActivityKind::Study | ActivityKind::Pomodoro, false) => Clip::Read,
                    (ActivityKind::Trip, false) => Clip::Trip,
                    _ => Clip::Type,
                },
                now,
            )),
            _ if sick => Some((Clip::Sick, now)),
            _ if let Some((_, age)) = celebration
                && age < Duration::from_millis(950) =>
            {
                Some((Clip::Jump, age))
            }
            _ if view.satiety <= 15 => Some((Clip::Scratch, now / 5)),
            _ => idle,
        };
        let mut transform = animation.map_or_else(
            || {
                let (y, sx, sy) = breathing(
                    now,
                    Duration::from_millis(if sleeping { 3600 } else { 1800 }),
                    intensity,
                );
                Transform {
                    y,
                    sx,
                    sy,
                    ..Default::default()
                }
            },
            |(clip, age)| clip.sample(age, intensity),
        );
        if let Some(fx) = eat {
            fx.chomp(&mut transform, intensity);
        }
        if let Some(snap) = snap {
            transform = snap.body;
        } else if let Some(press) = &self.press {
            let lifted = press.moved
                && (f32::from(press.last.x - press.local.x)
                    .hypot(f32::from(press.last.y - press.local.y))
                    > 6.);
            transform = hold_transform(press.began.elapsed(), lifted, press.velocity, intensity);
        } else if let Some(flight) = &self.flight {
            transform = hold_transform(flight.started.elapsed(), true, 0., intensity);
        } else if let Some((started, velocity)) = self.landing
            && started.elapsed() < Duration::from_millis(750)
        {
            transform = release_transform(started.elapsed(), velocity, intensity);
        } else if let Some((started, velocity)) = self.landing
            && velocity.abs() >= 1500.
            && started.elapsed() < Duration::from_millis(3150)
        {
            transform =
                Clip::Dizzy.sample(started.elapsed() - Duration::from_millis(750), intensity);
        }
        let x = stable_x + transform.x;
        let y = stable_y + transform.y;
        let mask = if let Some(preview) = self.cached_preview {
            &self.art_cache[preview][0]
        } else if boxed {
            &self.box_art
        } else {
            let key = if dead {
                "soul"
            } else {
                &self.art_keys[pose as usize]
            };
            &self.art_cache[key][usize::from(mirrored)]
        };
        let unit = pig / mask.extent as f32;
        let left = x + mask.left * unit;
        let top = y + mask.top * unit;
        let right = x + mask.right * unit;
        let bottom = y + mask.bottom * unit;
        let center = (left + right) / 2.;
        let origin = if snap.is_some() {
            ((center - x) / pig, (bottom - y) / pig)
        } else {
            SPRITE_PIVOT
        };
        let hand = snap.filter(|_| view.pet_hand_enabled).map(|pose| {
            let frames = self.hand_frames.get_or_insert_with(load_hand_frames);
            let (mut rect, pivot) = hand_geometry(pose, (left, top, right, bottom));
            if let Some((u, v)) = model.device.contact(skin_art::look(view).0) {
                let u = if mirrored { 1. - u } else { u };
                rect.0 += x + u * pig - center;
                rect.1 += y + v * pig - top;
            }
            let frame = &mut frames[pose.frame];
            if let Some(x11) = &self.x11 {
                frame.resize_mask(x11.pixels(rect.2).max(1) as u32);
            }
            (frame, rect, pivot, pose.degrees)
        });
        let stable_center = stable_x + pig / 2.;
        let scale = f32::from(view.bubble_scale) / 100.;
        let speech = SpeechStyle::new(scale);
        let hint = boxed.then(|| {
            (
                model.box_prompt(),
                centered_pill(
                    layout.host_width,
                    stable_center,
                    stable_y + pig + 4.,
                    (87. * scale).ceil(),
                    (14. * scale).ceil() + 10.,
                ),
            )
        });
        let chat = model
            .online
            .host_bubble()
            .filter(|line| !line.trim().is_empty());
        // The same chat appears in both windows. When the scene is open
        // its actor timeline owns chat audio, including panel-only launches.
        let scene_open = model.runtime_3d.stage() == runtime_3d::Stage::Open;
        let scene_voices_chat = scene_open && chat.is_some();
        let line = self.speech.advance(
            instant,
            chat,
            model.desktop_feedback.as_ref(),
            dead && !quiet,
            |sound| {
                if !scene_voices_chat {
                    model.chirp(sound);
                }
            },
        );
        let mut typing = false;
        self.visitor_speech
            .retain(|id, _| visitors.iter().any(|v| &v.player_id == id));
        for visitor in &mut visitors {
            let Some(text) = &mut visitor.bubble else {
                self.visitor_speech.remove(&visitor.player_id);
                continue;
            };
            let speech = self
                .visitor_speech
                .entry(visitor.player_id.clone())
                .or_default();
            speech.update(Some(text), instant, |sound| {
                if !scene_open {
                    model.chirp(sound);
                }
            });
            typing |= speech.typing();
            if let Some(visible) = speech.visible_tail(15) {
                visible.clone_into(text);
            } else {
                visitor.bubble = None;
            }
        }
        let gift = !boxed && !dead && !quiet && !view.needs_name() && view.daily.unclaimed > 0;
        let daily_height = (16. * scale).ceil() + 12.;
        let panel_open = desktop::pet_panel_open(cx);
        let mut bubble = line.map(|(text, visible)| {
            let bottom = stable_y - 6. - if gift { daily_height + 7. } else { 0. };
            let mut bounds = speech.measure(window, text, stable_center, bottom, layout.host_width);
            if panel_open && !boxed {
                // An xdg menu already occupies the popup slot and may cover
                // the headroom. Use the strip between sprite and menu instead.
                bounds.1 = layout.baseline + 3.;
            }
            // Reserve the final bounds, so the anchored popup stays put.
            (visible.to_owned(), bounds)
        });
        typing |= self.speech.typing();
        let bubble_alpha = self.speech.opacity(instant, intensity > 0.);
        let daily = if !panel_open && !boxed && !dead && !quiet && !view.needs_name() {
            match (
                view.birthday_today && !view.cake_taken,
                view.daily.unclaimed > 0,
                bubble.is_none(),
            ) {
                (true, _, true) => Some(DailyReward::Cake),
                (_, true, _) => Some(DailyReward::Gift),
                (false, false, true) if view.daily.can_sign_in => Some(DailyReward::SignIn),
                _ => None,
            }
        } else {
            None
        };
        let daily = daily.map(|reward| {
            (
                reward,
                centered_pill(
                    layout.host_width,
                    stable_center,
                    stable_y - daily_height - 5.,
                    (44. * scale).ceil() + 24.,
                    daily_height,
                ),
            )
        });
        let fishing = view.auto_fish
            || matches!(
                model.fishing_phase,
                FishingPhase::Waiting(_) | FishingPhase::Bite(_) | FishingPhase::Fight { .. }
            );
        let prop_icon = match (frame.state, effect) {
            _ if boxed || dead => None,
            (PetMotionState::Bathe, _) => Some("🫧"),
            (PetMotionState::Play, Some((sound::Effect::Pet, _))) => Some("❤️"),
            (PetMotionState::Play, Some((sound::Effect::Play, _))) => Some("🎾"),
            (PetMotionState::Sleep, _) => Some("💤"),
            _ => feedback
                .and_then(|f| f.prop)
                .or_else(|| {
                    progress
                        .filter(|p| !matches!(p.kind, ActivityKind::Pomodoro))
                        .map(|p| p.icon)
                })
                .or(fishing.then_some("🎣")),
        };
        let prop = prop_icon.map(|icon| {
            let motion = match progress.map(|p| p.kind) {
                Some(ActivityKind::Trip) => Clip::TripProp,
                Some(ActivityKind::Study) => Clip::StudyProp,
                _ => Clip::Prop,
            }
            .sample(now, intensity);
            let edge = (pig * 0.38).clamp(22., 34.);
            let px = (right + motion.x).min(layout.host_width - edge - 3.);
            (
                icon,
                (px, stable_y + pig * 0.12 + motion.y, edge, edge),
                motion,
            )
        });
        let food = eat.map(|fx| fx.frame(left, top, bottom, pig, intensity));
        let promote = self
            .promote_started
            .filter(|start| {
                intensity > 0. && !quiet && start.elapsed() < Duration::from_millis(1800)
            })
            .map(|start| {
                (
                    start.elapsed(),
                    match view.form.trim_start_matches("pig-") {
                        "king" => "👑",
                        "devil" => "😈",
                        _ => "✨",
                    },
                )
            });
        let dress = if boxed || dead {
            Vec::new()
        } else {
            dress_overlays(
                &view.worn,
                (left, top, right - left, bottom - top),
                mirrored,
            )
        };
        let below = panel_open && !boxed && bubble.is_some();
        let style = view.progress_bar_style;
        let progress = progress.filter(|_| !below).map(|progress| {
            let (w, h) = progress.size(style, scale);
            (
                progress,
                centered_pill(layout.host_width, stable_center, layout.baseline + 3., w, h),
            )
        });
        let name = model
            .online
            .client
            .as_ref()
            .and_then(|client| {
                client
                    .room()?
                    .player(&client.session_info()?.player_id)
                    .map(online_player_name)
            })
            .unwrap_or(&view.name)
            .to_owned();
        let show_names = model.device.show_names
            && !boxed
            && model.online.state() == piggy_room_client::client::ConnectionState::Joined;
        let nickname = (show_names && !below).then(|| {
            let max_w = (pig + 44.).ceil();
            centered_pill(
                layout.host_width,
                stable_center,
                progress.map_or(layout.baseline + 3., |(_, r)| r.1 + r.3 + 3.),
                name_pill_width(&name, scale, max_w),
                (12. * scale).ceil() + 10.,
            )
        });
        let mut sparks = if quiet {
            Vec::new()
        } else {
            effect
                .into_iter()
                .chain(celebration)
                .flat_map(|(effect, age)| particles(effect, age, intensity, center, top))
                .collect()
        };
        if let Some(glyph) = feedback.and_then(|feedback| feedback.contact)
            && let Some(first) = sparks.first_mut()
        {
            first.0 = glyph;
        }
        let mut ornaments = Vec::new();
        ornaments.extend(prop);
        if let Some((age, glyph)) = promote {
            ornaments.push((
                glyph,
                (stable_center - 23., stable_y - 13., 46., 46.),
                Clip::Promote.sample(age, intensity),
            ));
            for index in 0..6 {
                let offset = Duration::from_millis(index * 72);
                if let Some(age) = age.checked_sub(offset) {
                    let phase = (age.as_secs_f32() / 1.35).min(1.);
                    let x = 7. + index as f32 * 27. + phase * 9. * intensity;
                    let y = -18. + phase * phase * layout.height * 1.15;
                    ornaments.push((
                        if index % 2 == 0 { glyph } else { "✨" },
                        (x, y, 20., 20.),
                        Transform {
                            degrees: (phase * 45. - 15.) * intensity,
                            opacity: (phase / 0.12).min(1.) * (1. - phase),
                            ..Default::default()
                        },
                    ));
                }
            }
        }
        if sick && intensity > 0. && !quiet {
            let phase = now.as_secs_f32() / 3.2 * std::f32::consts::TAU;
            ornaments.push((
                "🦠",
                (
                    stable_center + phase.cos() * 26.,
                    stable_y + phase.sin() * 8.,
                    13.,
                    13.,
                ),
                Transform {
                    degrees: phase.sin() * 20. * intensity,
                    ..Default::default()
                },
            ));
        }
        if let Some((clip, age)) = idle
            && age < Duration::from_millis(1100)
            && !quiet
        {
            let glyph = match clip {
                Clip::Roll => "💫",
                Clip::Scratch => "〰️",
                Clip::Butterfly => "🦋",
                Clip::Look => "❓",
                Clip::Bubbles => "🫧",
                _ => "✨",
            };
            if clip != Clip::Nap {
                let phase = age.as_secs_f32() / 1.1;
                ornaments.push((
                    glyph,
                    (center + 18., top - 30. * phase, 16., 16.),
                    Transform {
                        opacity: (phase / 0.18).min(1.) * (1. - phase),
                        ..Default::default()
                    },
                ));
            }
        }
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
        let visitor_frames: Vec<_> = visitors
            .iter()
            .enumerate()
            .map(|(index, visitor)| {
                VisitorFrame::new(
                    visitor,
                    &self.visitor_art[visitor_art_key(visitor)],
                    (index, layout),
                    now,
                    intensity,
                    scale.min(1.2),
                    show_names,
                )
            })
            .collect();
        // The panel can replace the speech popup before the next render. Its
        // first xdg_positioner must already reserve the inline line, because
        // reposition requests before the initial configure are ignored.
        let inline_bottom = bubble
            .as_ref()
            .filter(|_| !boxed)
            .map(|(_, rect)| layout.baseline + 3. + rect.3);
        if self.moved_on_wayland {
            let next = if !panel_open && self.flight.is_none() {
                bubble.take().map(|(text, (_, _, w, h))| FloatingSpeech {
                    style: speech,
                    text,
                    size: size(px(w), px(h)),
                    alpha: bubble_alpha,
                })
            } else {
                None
            };
            if self.floating_speech != next {
                self.floating_speech.clone_from(&next);
                cx.defer(move |cx| desktop::sync_speech(next, cx));
            }
        }
        if let Some(x11) = &mut self.x11 {
            let overlays = bubble
                .iter()
                .map(|(_, rect)| *rect)
                .chain(nickname)
                .chain(hint.iter().map(|(_, rect)| *rect))
                .chain(dress.iter().map(|(_, rect)| *rect))
                .chain(progress.iter().map(|(_, rect)| *rect))
                .chain(daily.iter().map(|(_, rect)| *rect))
                .chain(food.iter().map(|f| f.bounds))
                .chain(ornaments.iter().map(|(_, rect, _)| *rect))
                .chain(sparks.iter().map(|(_, rect, _)| *rect))
                .chain(visitor_frames.iter().flat_map(VisitorFrame::overlays));
            x11.shape(
                desktop_x11::ShapeSprite {
                    rows: &mask.rows,
                    rect: (x, y, pig, pig),
                    pivot: origin,
                    motion: transform,
                },
                (stable_x, stable_y),
                daily
                    .map(|(_, rect)| rect)
                    .into_iter()
                    .chain(bubble.as_ref().map(|(_, r)| *r)),
                overlays,
                hand.as_ref()
                    .map(|(frame, rect, pivot, degrees)| desktop_x11::ShapeSprite {
                        rows: &frame.rows,
                        rect: *rect,
                        pivot: *pivot,
                        motion: Transform {
                            degrees: *degrees,
                            ..Transform::default()
                        },
                    }),
                visitor_frames
                    .iter()
                    .map(|visitor| desktop_x11::ShapeSprite {
                        rows: &visitor.art.rows,
                        rect: visitor.sprite,
                        pivot: SPRITE_PIVOT,
                        motion: visitor.motion,
                    }),
            );
        } else if self.wayland {
            // Blinks use the resting silhouette, and transforms of either
            // the hand or body never change the input rectangle.
            let hit = if pose == Pose::Blink {
                &self.art_cache[&self.art_keys[Pose::Idle as usize]][usize::from(mirrored)]
            } else {
                mask
            };
            let mut input = [
                Some((
                    stable_x + hit.left * unit,
                    stable_y + hit.top * unit,
                    (hit.right - hit.left) * unit,
                    (hit.bottom - hit.top) * unit,
                )),
                bubble.as_ref().map(|(_, rect)| *rect),
                hint.map(|(_, rect)| rect),
                progress.map(|(_, rect)| rect),
                daily.map(|(_, rect)| rect),
                None,
                None,
                None,
            ];
            // A move may be grabbed right at the edge of the sprite. Keep
            // pointer re-entry possible until the compositor gives it back.
            if self.flight.is_some() {
                input[0] = Some((0., 0., self.layout.width, self.layout.height));
            }
            for (index, visitor) in visitor_frames.iter().enumerate() {
                input[5 + index] = Some(visitor.sprite);
            }
            if self
                .last_input
                .as_ref()
                .is_none_or(|last| input_changed(last, &input))
            {
                let region: Vec<_> = input
                    .into_iter()
                    .enumerate()
                    .filter_map(|(index, rect)| {
                        rect.map(|rect| {
                            input_bounds(
                                rect,
                                if index < 5 { layout.host_width } else { width },
                                layout.height,
                            )
                        })
                    })
                    .collect();
                window.set_input_region(&region);
                self.last_input = Some(input);
            }
        }
        let anchor_top = (stable_y - INPUT_MARGIN).max(0.);
        let speech_bottom = nickname
            .or_else(|| hint.map(|(_, rect)| rect))
            .or_else(|| progress.map(|(_, rect)| rect))
            .map_or(stable_y + pig, |(_, y, _, h)| y + h);
        let anchor_bottom = inline_bottom.unwrap_or(speech_bottom);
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
            let (inset, height) = popup_geometry(anchor_top, anchor_bottom, layout.height);
            let (_, speech_height) = popup_geometry(anchor_top, speech_bottom, layout.height);
            // Use the resting sprite for the inset, independent of speech.
            let left_inset = layout
                .offset()
                .0
                .min(((layout.host_width - pig) / 2. - INPUT_MARGIN).max(0.))
                .floor();
            if self.wayland {
                window.set_transparent_insets(px(left_inset), px(inset));
                if resized {
                    window.resize(layout.size());
                }
            }
            let pet = desktop::PetAttachment {
                parent: window.window_handle(),
                anchor: Bounds::new(
                    point(px(stable_x.round() - left_inset), px(0.)),
                    size(px(pig.round()), px(height)),
                ),
                speech_anchor: Bounds::new(
                    point(px(stable_x.round() - left_inset), px(0.)),
                    size(px(pig.round()), px(speech_height)),
                ),
                screen,
            };
            if self.last_attachment != Some(pet) {
                self.last_attachment = Some(pet);
                if self.wayland {
                    // A positioner must be inside the *committed* parent
                    // geometry. Mutter dismisses the popup if we race the
                    // new buffer when growing the pet or its speech margins.
                    cx.on_next_frame(window, move |this, _, cx| {
                        if this.last_attachment == Some(pet) {
                            desktop::update_attachment(pet, cx);
                        }
                    });
                    window.request_animation_frame();
                } else {
                    cx.defer(move |cx| desktop::update_attachment(pet, cx));
                }
            }
        }

        let hand =
            hand.map(|(frame, rect, pivot, angle)| (frame.image.clone(), rect, pivot, angle));
        let visitor_elements: Vec<_> = visitor_frames
            .iter()
            .map(|visitor| visitor.render(cx))
            .collect();
        let ornaments: Vec<_> = ornaments
            .into_iter()
            .map(|(glyph, rect, motion)| {
                let image = self.emoji_art(window, glyph);
                (glyph, rect, motion, image)
            })
            .collect();
        let visitor_reacting = intensity > 0.
            && visitors.iter().any(|visitor| {
                visitor.bubble.is_some() || visitor.reaction_age_secs.is_some_and(|age| age < 0.6)
            });
        self.schedule_frame(
            window,
            cx,
            quiet && !platform_pending && !visitor_reacting,
            typing
                || intensity > 0.
                || platform_pending
                || self.press.is_some()
                || self.flight.is_some()
                || food.is_some(),
        );
        let sprite = |image: Arc<gpui::RenderImage>, opacity: f32| {
            placed((0., 0., layout.host_width, layout.height))
                .opacity(opacity)
                .child(
                    gpui::canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| {
                            // Flexbox aligns to whole pixels. The canvas leaves the
                            // sprite's origin and scale fractional for GPU sampling.
                            let base = Bounds::new(
                                bounds.origin + point(px(x), px(y)),
                                size(px(pig), px(pig)),
                            );
                            paint_sprite(window, base, image, transform, origin);
                        },
                    )
                    .size_full(),
                )
        };
        let opacity = transform.opacity;
        div()
            .size_full()
            .relative()
            .when(!boxed && !dead, |root| {
                root.child(
                    placed((
                        stable_center - pig * 0.30,
                        layout.baseline - pig * 0.085,
                        pig * 0.60,
                        pig * 0.085,
                    ))
                    .rounded_full()
                    .bg(gpui::rgba(0x39230f25)),
                )
            })
            .when(boxed && self.x11.is_none(), |root| {
                root.child(placed((x, y, pig, pig)).child(box_shadow(pig)))
            })
            .when_some(outgoing, |root, image| {
                root.child(sprite(image, (1. - blend * blend) * opacity))
            })
            .id("pet-surface")
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                if *hovered && this.flight.as_ref().is_some_and(|f| f.left_window) {
                    this.pointer_returned(cx);
                }
            }))
            .child(sprite(art, blend * opacity))
            .children(food.map(|f| f.render()))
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
                placed((left - 2., top - 2., right - left + 4., bottom - top + 4.))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                            let part_x = (f32::from(event.position.x) - x) / pig;
                            let part_y = (f32::from(event.position.y) - y) / pig;
                            let contact =
                                contact_glyph(if mirrored { 1. - part_x } else { part_x }, part_y);
                            this.begin_drag(event.position, contact, cx);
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
            .when_some(hand, |root, (image, rect, pivot, angle)| {
                root.child(
                    placed((0., 0., layout.host_width, layout.height)).child(
                        gpui::canvas(
                            |_, _, _| (),
                            move |bounds, (), window, _| {
                                let art = Bounds::new(
                                    bounds.origin + point(px(rect.0), px(rect.1)),
                                    size(px(rect.2), px(rect.3)),
                                );
                                let _ = window.paint_image_rotated(
                                    art,
                                    image,
                                    art.origin
                                        + point(
                                            art.size.width * pivot.0,
                                            art.size.height * pivot.1,
                                        ),
                                    gpui::Radians(angle.to_radians()),
                                );
                            },
                        )
                        .size_full(),
                    ),
                )
            })
            .when_some(hint, |root, (line, bounds)| {
                root.child(
                    pill((
                        bounds.0,
                        bounds.1 + Clip::Hint.sample(now, intensity).y,
                        bounds.2,
                        bounds.3,
                    ))
                    .px(px(9.))
                    .py(px(4.))
                    .whitespace_nowrap()
                    .text_size(px(10. * scale))
                    .line_height(px((14. * scale).ceil()))
                    .font_weight(FontWeight::BOLD)
                    .child(emoji_label(line.into(), 10. * scale)),
                )
            })
            .when_some(nickname, |root, rect| {
                root.child(visitor_pill(rect, &name, 1, scale))
            })
            .when_some(bubble, |root, (line, bounds)| {
                root.child(speech.render(bounds, line, bubble_alpha))
            })
            .when_some(progress, |root, (progress, rect)| {
                root.child(activity_pill(progress, rect, style, scale))
            })
            .children(ornaments.into_iter().map(|(glyph, rect, motion, image)| {
                let overlay = placed(rect).opacity(motion.opacity);
                match image {
                    Some(image) => overlay.child(
                        gpui::canvas(
                            |_, _, _| (),
                            move |bounds, (), window, _| {
                                paint_sprite(window, bounds, image.clone(), motion, SPRITE_PIVOT);
                            },
                        )
                        .size_full(),
                    ),
                    None => overlay.child(emoji_span(glyph, rect.2)),
                }
            }))
            .when_some(daily, |root, (reward, bounds)| {
                let (icon, label) = reward.badge();
                let y = Clip::Hint.sample(now.mul_f32(2. / 3.), intensity).y;
                root.child(
                    pill((bounds.0, bounds.1 + y, bounds.2, bounds.3))
                        .id("desktop-daily")
                        .cursor_pointer()
                        .border_2()
                        .bg(rgb(theme::BG_INPUT))
                        .shadow(vec![theme::soft_shadow()])
                        .px(px(9.))
                        .py(px(4.))
                        .whitespace_nowrap()
                        .gap(px(4.))
                        .text_size(px(11. * scale))
                        .line_height(px((16. * scale).ceil()))
                        .font_weight(FontWeight::BOLD)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.model.update(cx, |model, cx| {
                                let last = model.desktop_feedback.as_ref().map(|f| f.started);
                                let message = model.claim_daily(reward);
                                if last == model.desktop_feedback.as_ref().map(|f| f.started) {
                                    model.pet_line(PetMotionState::Speak, message);
                                }
                                cx.notify();
                            });
                        }))
                        .child(emoji_span(icon, 13. * scale))
                        .child(label),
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
            .children(visitor_elements)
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

    fn desktop_care(&mut self, contact: &'static str) {
        let now = now_ms();
        if !action_allowed(self.desktop_action_at, now, panel_action_cooldown_ms()) {
            return;
        }
        self.desktop_action_at = now;
        if self.view.dead || !self.view.hatched || self.view.needs_name() {
            return;
        }
        self.talk.contact = Some(contact);
        self.pet_from_scene();
        self.talk.contact = None;
        if let Some(feedback) = &mut self.desktop_feedback
            && feedback.effect == Some(sound::Effect::Pet)
        {
            feedback.contact = Some(contact);
        }
        if self.retry_save.is_some() {
            self.pet_line(
                PetMotionState::Speak,
                "这次没保存下来，在面板里重试吧。".into(),
            );
        }
    }

    pub(crate) fn dev_prop(&mut self, label: &str, icon: &'static str) {
        self.pet_line(PetMotionState::Speak, label.into());
        if let Some(f) = &mut self.desktop_feedback {
            f.prop = Some(icon);
        }
    }

    fn dialogue_line(&mut self, scene: &str) -> String {
        self.talk.script.say(
            scene,
            self.view.personality,
            &self.view.owner_name,
            now_ms() as usize,
        )
    }

    pub(crate) fn try_idle_talk(&mut self, now: Instant, panel_open: bool) -> bool {
        let view = &self.view;
        if self.talk.next.is_some_and(|deadline| now < deadline)
            || !view.hatched
            || view.dead
            || view.needs_name()
            || view.quiet
            || panel_open
            || self.pomodoro.active
            || self.online.host_bubble().is_some()
            || self
                .desktop_feedback
                .as_ref()
                .is_some_and(|f| now.saturating_duration_since(f.started) < SPEECH_TIME)
        {
            return false;
        }
        let activity = if self
            .save
            .as_ref()
            .is_some_and(|save| save.pig["sleeping"] == true)
        {
            Some(Activity::Rest)
        } else if view.work_activity.is_some() {
            Some(Activity::Work)
        } else if view.study_activity.is_some() || view.interest_activity.is_some() {
            Some(Activity::Study)
        } else {
            view.activity.as_ref().map(|_| Activity::Travel)
        };
        let scene = Situation {
            satiety: view.satiety,
            happiness: view.happiness,
            cleanliness: view.cleanliness,
            health: if view.needed_cure.is_some() {
                1
            } else {
                view.health
            },
            activity,
            hour: chrono::Local::now().hour() as u8,
        }
        .scene(self.talk.turn);
        let line = self.dialogue_line(scene);
        self.talk.turn = self.talk.turn.wrapping_add(1);
        self.pet_line(PetMotionState::Speak, line);
        self.talk.next = Some(now + TALK_INTERVAL);
        true
    }

    pub(crate) fn react_to_care(&mut self, kind: &str, food: Option<&str>) {
        let scene = match (kind, self.talk.contact) {
            ("petted", Some("🐾")) => Some("petFeet"),
            ("petted", Some("🌀")) => Some("petTail"),
            ("petted", Some("💦")) => Some("petNose"),
            ("petted", Some("〰️")) => Some("petEars"),
            ("petted", Some("❤️")) => Some("petHead"),
            ("petted", Some("😆")) => Some("petBelly"),
            ("petted", Some(_)) => Some("petBack"),
            _ => dialogue::event_scene(kind),
        };
        let line = if let Some(scene) = scene {
            self.dialogue_line(scene)
        } else if let Some(line) = dialogue::event_line(kind) {
            line.to_owned()
        } else {
            return;
        };
        let (state, effect) = match kind {
            "fed" => (PetMotionState::Eat, sound::Effect::Feed),
            "bathed" => (PetMotionState::Bathe, sound::Effect::Bathe),
            "petted" => (PetMotionState::Play, sound::Effect::Pet),
            "played" => (PetMotionState::Play, sound::Effect::Play),
            _ => {
                self.pet_line(PetMotionState::Speak, line);
                return;
            }
        };
        self.play_sound(effect);
        self.pet_reaction(state, &line, Some(effect));
        if let Some(feedback) = &mut self.desktop_feedback {
            feedback.food = food.map(str::to_owned);
        }
    }

    pub(crate) fn pet_celebration(&mut self, leveled: bool) {
        self.desktop_celebration = Some(Instant::now());
        if leveled {
            // Keep the action (and its exact food sprite) that earned the level.
            let line = self.dialogue_line("levelup");
            if let Some(f) = self
                .desktop_feedback
                .as_mut()
                .filter(|f| f.started.elapsed() < MOTION_TIME)
            {
                f.line = line;
            } else {
                self.pet_line(PetMotionState::Speak, line);
            }
        } else if self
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
        self.talk.next = Some(Instant::now() + TALK_INTERVAL);
        self.desktop_feedback = Some(PetFeedback {
            state,
            line: line.to_owned(),
            started: Instant::now(),
            effect,
            contact: None,
            food: None,
            prop: None,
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
    fn speech_headroom_is_outside_window_geometry_at_every_pet_scale() {
        for percent in save::PET_SCALE {
            let top = BASELINE - PIG_SIZE * percent as f32 / 100.;
            let (inset, height) = popup_geometry(top - INPUT_MARGIN, BASELINE, HEIGHT);
            assert!((top - inset - INPUT_MARGIN - desktop_placement::GAP).abs() <= 0.51);
            assert_eq!(inset + height, BASELINE + desktop_placement::GAP);
            assert!(height > 0. && inset + height <= HEIGHT);
        }
        assert_eq!(popup_geometry(151., BASELINE, HEIGHT), (141., 96.));
    }

    #[test]
    fn margins_keep_extreme_scales_inside_the_host_and_input_region() {
        let mut view = PanelView::demo();
        for pet in [50, 100, 180, 220, 250] {
            for bubble in [70, 100, 185, 220] {
                view.scene_scale = pet;
                view.bubble_scale = bubble;
                let layout = PetLayout::new(&view, 3);
                let pig = sprite_size(&view);
                let x = (layout.host_width - pig) / 2.;
                let y = layout.baseline - pig;
                let hit = input_bounds((x, y, pig, pig), layout.host_width, layout.height);
                assert!(hit.left() > px(0.) && hit.right() < px(layout.host_width));
                assert!(hit.contains(&point(px(x + pig / 2.), px(y + pig / 2.))));
                let speech = SpeechStyle::new(f32::from(bubble) / 100.);
                assert!(speech.max_width + 6. <= layout.host_width);
                assert!(y > speech.limit + 20.);
                let (inset, h) = popup_geometry(
                    y - INPUT_MARGIN,
                    layout.baseline + speech.limit + 3.,
                    layout.height,
                );
                assert!(inset + h <= layout.height && inset < y);
                assert_eq!(layout.width, layout.host_width + 3. * VISITOR_SLOT);
            }
        }
    }

    #[test]
    fn idle_talk_repeats_and_yields_to_quiet_care_and_chat() {
        let mut p = PiggyPanel::new();
        p.view.hatched = true;
        p.view.onboarding_done = true;
        p.view.dead = false;
        p.view.quiet = false;
        let now = Instant::now();
        assert!(p.try_idle_talk(now, false));
        assert!(!p.try_idle_talk(now + TALK_INTERVAL - Duration::from_secs(1), false));
        let next = now + TALK_INTERVAL;
        p.view.quiet = true;
        assert!(!p.try_idle_talk(next, false));
        p.view.quiet = false;
        p.view.dead = true;
        assert!(!p.try_idle_talk(next, false));
        p.view.dead = false;
        p.view.hatched = false;
        assert!(!p.try_idle_talk(next, false));
        p.view.hatched = true;
        assert!(!p.try_idle_talk(next, true));
        assert!(p.try_idle_talk(next, false));
        p.online.speak_locally("我", "在吗".into());
        assert!(!p.try_idle_talk(next + TALK_INTERVAL, false));
    }

    #[test]
    fn actual_food_is_preserved_even_when_stats_are_full() {
        let mut panel = PiggyPanel::new();
        panel.view.hatched = true;
        panel.view.sound_on = false;
        panel.view.satiety = 100;
        panel.view.inventory = vec![("bread".into(), 1)];
        panel.use_bag_item("bread");
        assert_eq!(
            panel
                .desktop_feedback
                .as_ref()
                .and_then(|fx| fx.food.as_deref()),
            Some("🍞")
        );
        panel.apply_change(PendingChange::FishAction {
            coins: 0,
            satiety: 100,
            happiness: 100,
            fish_list: serde_json::json!([]),
            food: Some("🐟".into()),
        });
        assert_eq!(
            panel
                .desktop_feedback
                .as_ref()
                .and_then(|fx| fx.food.as_deref()),
            Some("🐟")
        );
    }

    #[test]
    fn compositor_release_lands_once_even_after_a_long_drag_or_quick_flick() {
        let now = Instant::now();
        let start = || {
            Some(InteractiveMove {
                started: now,
                returned: false,
                left_window: true,
            })
        };
        let mut flight = start();
        let mut landing = None;
        let held = now + Duration::from_secs(2);
        assert!(!land_if_released(&mut flight, &mut landing, false, held));
        assert!(land_if_released(&mut flight, &mut landing, true, held));
        assert!(flight.is_none());
        assert!(!land_if_released(
            &mut flight,
            &mut landing,
            true,
            held + Duration::from_millis(10)
        ));
        assert_eq!(landing, Some((held, 0.)));
        flight = start();
        assert!(!land_if_released(
            &mut flight,
            &mut landing,
            true,
            now + Duration::from_millis(20)
        ));
        assert!(land_if_released(
            &mut flight,
            &mut landing,
            false,
            now + Duration::from_millis(50)
        ));
    }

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
            began: t,
            last_move: t,
            velocity: 0.,
            contact: "❤️",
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
        let resting = [Some((45., 28., 72., 60.)), None, None, None, None];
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

#[cfg(test)]
mod overlay_tests {
    use super::*;
    #[test]
    fn speech_reserves_whole_lines_and_padding_at_all_scales() {
        for scale in [0.7, 0.8, 1., 1.2, 1.8, 2.2] {
            let style = SpeechStyle::new(scale);
            let mut view = PanelView::demo();
            view.scene_scale = 250;
            view.bubble_scale = (100. * scale).round() as u8;
            let layout = PetLayout::new(&view, 0);
            let bottom = layout.baseline - sprite_size(&view) - 6. - ((16. * scale).ceil() + 19.);
            for center in [25., layout.width / 2., layout.width - 25.] {
                for (w, n) in [(20., 1), (120., 2), (2200., 40)] {
                    let (x, y, width, height) = style.bounds(w, n, center, bottom, layout.width);
                    assert!(x >= 3. && x + width <= layout.width - 3.);
                    assert!(y >= 3. && (y + height - bottom).abs() <= 0.51);
                    assert!(height <= style.limit);
                    assert_eq!((height - 2. * style.y - 4.) % style.line, 0.);
                    assert!(width >= 2. * style.x + 4. + 20.);
                    if n <= 2 {
                        assert_eq!(height, n as f32 * style.line + 2. * style.y + 4.);
                    }
                }
            }
        }
    }
    #[test]
    fn visitor_pills_and_timer_fit_without_spilling_into_neighboring_slots() {
        for scale in [0.8_f32, 1., 1.2] {
            for slot in 0..3 {
                let left = WIDTH + slot as f32 * VISITOR_SLOT;
                let [name, chat, reaction] = visitor_bounds(left, "小猪", scale, BASELINE);
                for r in [name, chat, reaction] {
                    assert!(r.0 > left && r.0 + r.2 < left + VISITOR_SLOT);
                    assert!(r.1 >= 0. && r.1 + r.3 < HEIGHT);
                }
                assert!(chat.1 + chat.3 < reaction.1);
                assert!(reaction.1 + reaction.3 < BASELINE - VISITOR_SIZE);
                assert!(name.1 > BASELINE);
                assert_eq!(chat.3 - 10., 3. * (12. * scale).ceil());
            }
            let h = (12. * scale).ceil() + 10.;
            assert!(BASELINE + 2. * h + 5. <= HEIGHT);
        }
    }

    #[test]
    fn name_pill_width_fits_short_and_long_names() {
        let short = name_pill_width("c", 1.0, 116.);
        let medium = name_pill_width("小猪团子", 1.0, 116.);
        let long = name_pill_width("超级无敌宇宙第一可爱小猪猪", 1.0, 116.);
        assert!(
            short <= 36.,
            "single-char pill should stay compact: {short}"
        );
        assert!(short < medium && medium < long);
        assert_eq!(long, 116.);
    }
}
