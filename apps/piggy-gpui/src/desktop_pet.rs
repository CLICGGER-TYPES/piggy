mod art;
mod care;
mod eat;
mod motion;
mod placement;
mod render;
mod speech;
#[cfg(test)]
mod tests;

use crate::desktop_visuals::{ActivityKind, Rect, activity_progress, burst, dress_overlays};
use crate::pages::skin_art::{self, Pose};
use crate::panel::DailyReward;
use crate::*;
use art::*;
pub(crate) use art::{FloatingSpeech, desktop_pet_width, paper_box};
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
#[cfg(target_os = "linux")]
const INITIAL_POSITION: (i32, i32) = (455, 135);
const REACTION_TIME: Duration = Duration::from_secs(3);
#[cfg(test)]
const TALK_INTERVAL: Duration = Duration::from_secs(180);
pub(crate) fn bubble_interval(frequency: &str) -> Duration {
    Duration::from_secs(match frequency {
        "frequent" => 60,
        "occasional" => 480,
        "rare" => 1200,
        _ => 180,
    })
}

#[derive(Default)]
pub(crate) struct Talk {
    script: Dialogue,
    pub(crate) next: Option<Instant>,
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
    proactive: bool,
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
    native: Option<NativeWindow>,
    native_origin: Option<(i32, i32)>,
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
    last_pointer: Option<(i32, i32)>,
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
    rows: Vec<desktop_shape::Rectangle>,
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
    #[cfg(windows)]
    let origin = desktop_win::pet_origin(layout.width, layout.height, layout.baseline);
    #[cfg(not(windows))]
    let origin = point(px(0.), px(0.));
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(origin, layout.size()))),
            show: true,
            titlebar: None,
            focus: false,
            #[cfg(windows)]
            kind: gpui::WindowKind::PopUp,
            #[cfg(target_os = "linux")]
            kind: if crate::platform::PlatformKind::detect() == crate::platform::PlatformKind::X11 {
                gpui::WindowKind::Utility
            } else {
                gpui::WindowKind::Normal
            },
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
                    #[cfg(target_os = "linux")]
                    if !pet.wayland && !window.is_window_active() {
                        desktop::check_panel_focus_later(cx);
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
    #[cfg(target_os = "linux")]
    pub(crate) fn rebase_attachment(
        &mut self,
        mut attachment: desktop::PetAttachment,
        actual_origin: (i32, i32),
    ) -> desktop::PetAttachment {
        let actual_origin = (
            actual_origin.0,
            actual_origin.1 + self.native.as_ref().map_or(0, |n| n.sprite_shift()),
        );
        if let (Some(previous), Some(anchor), Some(native)) =
            (self.native_origin, attachment.screen, self.native.as_ref())
        {
            let dx = actual_origin.0 - previous.0;
            let dy = actual_origin.1 - previous.1;
            attachment.screen = Some(native.rebase_anchor(anchor, dx, dy));
            attachment.sprite_screen = attachment
                .sprite_screen
                .map(|anchor| native.rebase_anchor(anchor, dx, dy));
        }
        self.native_origin = Some(actual_origin);
        self.last_attachment = Some(attachment);
        attachment
    }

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
            native: None,
            native_origin: None,
            wayland: platform::PlatformKind::detect() == platform::PlatformKind::Wayland,
            box_art: SkinMask::for_key(window, "box", BOX_SIZE as u32),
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
            && self.native.is_none()
            && (cfg!(windows) || self.started.elapsed() < Duration::from_secs(2))
            && let Some(native) = desktop::native_window(window, cx, "piggy-pet")
        {
            #[cfg(target_os = "linux")]
            let position = self.initial_position.or(Some((
                native.pixels(INITIAL_POSITION.0 as f32),
                native.pixels(INITIAL_POSITION.1 as f32),
            )));
            #[cfg(windows)]
            let position = self.initial_position;
            let visible = placement::visible_bounds(self.layout, &self.model.read(cx).view);
            self.native_origin = if let Some((x, y)) = position {
                let (dx, dy) = self.layout.offset();
                Some(native.move_pet_to(
                    x.saturating_sub(native.pixels(dx)),
                    y.saturating_sub(native.pixels(dy)),
                    visible,
                    self.layout.height,
                ))
            } else {
                native
                    .origin()
                    .map(|(x, y)| native.move_pet_to(x, y, visible, self.layout.height))
            };
            self.native = Some(native);
            let model = self.model.clone();
            let state = model.read(cx);
            self.prepare_art(&state.view, state.dev.art);
        }
        #[cfg(windows)]
        if let Some(native) = &mut self.native
            && native.update_scale(window)
        {
            let visible = placement::visible_bounds(self.layout, &self.model.read(cx).view);
            self.native_origin = native
                .origin()
                .map(|(x, y)| native.move_pet_to(x, y, visible, self.layout.height));
            self.visitor_art.clear();
            let state = self.model.read(cx);
            self.prepare_art(&state.view, state.dev.art);
        }
        if let Some(native) = &mut self.native {
            native.sync_level(self.model.read(cx).view.always_on_top);
        }
        // A fast pointer can leave the sprite between two client motion
        // events. Use the root position from the existing button-state
        // check while held, even when that first motion missed the window.
        #[cfg(target_os = "linux")]
        if self.press.is_some()
            && let Some((current, down)) = self.native.as_ref().and_then(|n| n.drag_pointer())
        {
            self.follow_pointer(current, cx);
            if !down && self.press.as_ref().is_some_and(|press| press.moved) {
                self.finish_drag(cx);
            }
        }
        #[cfg(windows)]
        if self.press.as_ref().is_some_and(|press| press.moved)
            && self
                .native
                .as_ref()
                .is_some_and(|native| native.drag_released())
        {
            self.finish_drag(cx);
        }
    }

    fn prepare_visitor_art(&mut self, visitors: &[DesktopVisitor], window: &Window) {
        #[cfg(windows)]
        let extent = (window.platform_scale_factor() * VISITOR_SIZE).round() as u32;
        #[cfg(unix)]
        let extent = VISITOR_SIZE as u32;
        for visitor in visitors {
            let key = visitor_art_key(visitor);
            self.visitor_art
                .entry(key.to_owned())
                .or_insert_with(|| SkinMask::for_key(window, key, extent));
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
            .native
            .as_ref()
            .map_or_else(|| size.round() as i32, |native| native.pixels(size))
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
            state.talk.next = Some(Instant::now() + bubble_interval(&state.view.bubble_frequency));
            state.touch_desktop_pet();
        });
        self.press = Some(Press {
            local: position,
            last_pointer: None,
            pointer: self.native.as_ref().and_then(|native| native.pointer()),
            origin: self.native.as_ref().and_then(|native| {
                let (x, y) = native.origin()?;
                #[cfg(target_os = "linux")]
                let y = y + native.sprite_shift();
                Some((x, y))
            }),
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
        if let Some(current) = self.native.as_ref().and_then(|n| n.pointer()) {
            self.follow_pointer(current, cx);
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

    fn follow_pointer(&mut self, current: (i32, i32), cx: &Context<Self>) {
        let (Some(press), Some(native)) = (&mut self.press, &self.native) else {
            return;
        };
        let (Some(pointer), Some((x, y))) = (press.pointer, press.origin) else {
            return;
        };
        let (dx, dy) = (current.0 - pointer.0, current.1 - pointer.1);
        if !press.moved {
            if (dx as f32).hypot(dy as f32) < native.pixels(4.) as f32 {
                return;
            }
            press.moved = true;
            self.snap.cancel();
        }
        if press.last_pointer.replace(current) == Some(current) {
            return;
        }
        let visible = placement::visible_bounds(self.layout, &self.model.read(cx).view);
        self.native_origin = Some(native.move_pet_to(x + dx, y + dy, visible, self.layout.height));
    }

    fn finish_drag(&mut self, cx: &mut Context<Self>) -> Option<&'static str> {
        let press = self.press.take()?;
        if press.moved
            && let Some((x, y)) = self.native_origin
        {
            self.model.update(cx, |state, cx| {
                let (dx, dy) = self.layout.offset();
                state.persist_pet_position(
                    x + self.native.as_ref().map_or(0, |native| native.pixels(dx)),
                    y + self.native.as_ref().map_or(0, |native| native.pixels(dy)),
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

    fn walk(
        &mut self,
        now: Duration,
        eligible: bool,
        pig: f32,
        view: &PanelView,
    ) -> Option<(bool, Duration)> {
        let native = self.native.as_ref().zip(self.native_origin);
        let margin = ((self.layout.host_width - pig) * 0.5 - 7.).max(0.);
        let sample = self
            .life
            .walk(now, eligible, if native.is_some() { 300. } else { margin });
        if let Some(sample) = sample {
            if !self.walked {
                self.walk_home = self.native_origin;
                self.walk_direction = native.map_or(-self.walk_direction, |(native, (x, _))| {
                    native.toward_center(x, self.layout.width)
                });
            }
            self.walked = true;
            let offset = sample.distance * self.walk_direction;
            if let Some((native, origin)) = native
                && let Some((home_x, home_y)) = self.walk_home
            {
                let step = native.pixels(offset);
                let desired = home_x + step;
                if origin.0 != desired {
                    let visible = placement::visible_bounds(self.layout, view);
                    self.native_origin =
                        Some(native.move_pet_to(desired, home_y, visible, self.layout.height));
                }
            } else {
                self.walk_offset = offset;
            }
            let left = (self.walk_direction < 0.) != sample.returning;
            return Some((left, sample.age));
        }
        if self.walked
            && eligible
            && let (Some((native, origin)), Some(home)) = (native, self.walk_home)
            && origin != home
        {
            let visible = placement::visible_bounds(self.layout, view);
            self.native_origin =
                Some(native.move_pet_to(home.0, home.1, visible, self.layout.height));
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

pub(crate) fn custom_skin_path(key: &str) -> Option<PathBuf> {
    if !piggy_core::skins::valid_key(key) || skin_art::bytes(key).is_some() {
        return None;
    }
    let path = save_root()?.join("skins").join(key).join("idle.png");
    path.is_file().then_some(path)
}
