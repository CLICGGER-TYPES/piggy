use crate::*;
use gpui::{MouseButton, ObjectFit, Pixels, Point, Render, Subscription, img};
use piggy_core::dialogue::event_line;
use piggy_core::motion::{PetMotion, PetMotionState};
use piggy_core::voice::VoiceEvent;

const WIDTH: f32 = 254.0;
const HEIGHT: f32 = 280.0;
const PIG_SIZE: f32 = 144.0;
const BASELINE: f32 = 258.0;
const INITIAL_POSITION: (i32, i32) = (455, 135);
const REACTION_TIME: Duration = Duration::from_secs(5);

pub(crate) struct PetFeedback {
    state: PetMotionState,
    line: String,
    started: Instant,
}

pub(crate) struct DesktopPet {
    model: Entity<PiggyPanel>,
    _observe: Subscription,
    started: Instant,
    last_feedback: Option<Instant>,
    motion: PetMotion,
    press: Option<Press>,
    x11: Option<desktop_x11::PetX11>,
    mask: Option<SkinMask>,
    last_input_origin: Option<(i32, i32)>,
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
    skin: String,
    extent: u32,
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
                    loop {
                        Timer::after(Duration::from_millis(40)).await;
                        if view
                            .update_in(cx, |pet, window, cx| {
                                if pet.x11.is_none()
                                    && started.elapsed() < Duration::from_secs(2)
                                    && let Some(x11) = desktop_x11::PetX11::find(
                                        "piggy-pet",
                                        window.scale_factor(),
                                    )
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
                            })
                            .is_err()
                        {
                            break;
                        }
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
            mask: None,
            last_input_origin: None,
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

impl Render for DesktopPet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = self.started.elapsed();
        let model = self.model.read(cx);
        let walking = model.view.desktop_walk && !model.view.dead && model.view.hatched;
        let sick = model.view.needed_cure.is_some() || model.view.health <= 1;
        let sleeping = model.view.dead
            || !model.view.hatched
            || model
                .save
                .as_ref()
                .and_then(|save| save.pig.get("sleeping"))
                .and_then(Value::as_bool)
                == Some(true);
        let scale = model.view.scene_scale;
        let bubble_scale = model.view.bubble_scale;
        let quiet = model.view.quiet;
        let skin = model.view.current_skin.clone();
        let bubble = model.desktop_feedback.as_ref().and_then(|feedback| {
            let age = feedback.started.elapsed();
            if age >= REACTION_TIME {
                return None;
            }
            if self.last_feedback != Some(feedback.started) {
                self.motion
                    .react(feedback.state, now, REACTION_TIME.saturating_sub(age));
                self.last_feedback = Some(feedback.started);
            }
            Some(feedback.line.clone())
        });
        let line = (!quiet)
            .then(|| {
                bubble.or_else(|| {
                    let cycle = now.as_secs() % 22;
                    (sick || cycle < 5).then(|| {
                        let mood = mood_for(
                            model.view.satiety,
                            model.view.happiness,
                            if sick { 1 } else { model.view.health },
                        );
                        line_for(mood, (now.as_secs() / 22) as usize).to_string()
                    })
                })
            })
            .flatten();
        let active = self.walk(
            now,
            walking
                && !sleeping
                && !sick
                && self
                    .last_feedback
                    .is_none_or(|started| started.elapsed() >= REACTION_TIME),
        );
        let frame = self.motion.advance(now, active, sleeping, sick);
        let time = frame.elapsed.as_secs_f32();
        let phase = match frame.state {
            PetMotionState::Eat | PetMotionState::Play | PetMotionState::Bathe => 12.,
            PetMotionState::Walk => 14.,
            PetMotionState::Sleep | PetMotionState::Sick => 1.8,
            _ => 2.8,
        };
        let float = (time * phase).sin() * if active { 4. } else { 2.5 };
        let pig = PIG_SIZE * f32::from(scale) / 100.;
        let width = if self
            .x11
            .as_ref()
            .is_some_and(desktop_x11::PetX11::needs_bounding_shape)
        {
            pig
        } else {
            pig * (1. + (time * 2.).sin() * 0.015)
        };
        let offset = (WIDTH - pig) / 2. + self.walk_offset as f32;
        let y = BASELINE - pig;
        let text_size = 13. * f32::from(bubble_scale) / 100.;
        let bubble = line.map(|text| {
            let text_width: f32 = text
                .chars()
                .map(|ch| if ch.is_ascii() { 0.6 } else { 1. })
                .sum::<f32>()
                * text_size;
            let width = (text_width + 30.).clamp(86., WIDTH - 24.);
            let lines = (text_width / (width - 26.)).ceil().max(1.);
            let height = (lines * text_size * 1.35 + 18.).ceil();
            let bounds = ((WIDTH - width) / 2., (y - height).max(4.), width, height);
            (text, bounds)
        });
        let custom = custom_skin_path(&skin);
        let extent = self
            .x11
            .as_ref()
            .map_or(pig.round() as i32, |x11| x11.pixels(pig))
            .max(1) as u32;
        if self
            .mask
            .as_ref()
            .is_none_or(|mask| mask.skin != skin || mask.extent != extent)
        {
            let decoded = pages::skin_art::bytes(&skin)
                .and_then(|bytes| image::load_from_memory(bytes).ok())
                .or_else(|| custom.as_ref().and_then(|path| image::open(path).ok()))
                .or_else(|| {
                    pages::skin_art::bytes("default")
                        .and_then(|bytes| image::load_from_memory(bytes).ok())
                });
            self.last_input_origin = None;
            self.mask = decoded.map(|image| {
                let rows = desktop_x11::image_rows(&image, extent);
                let top = rows
                    .first()
                    .map_or(0., |row| f32::from(row.y) * pig / extent as f32);
                let bottom = rows
                    .last()
                    .map_or(pig, |row| (f32::from(row.y) + 1.) * pig / extent as f32);
                let left = rows
                    .iter()
                    .map(|row| row.x)
                    .min()
                    .map_or(0., |value| f32::from(value) * pig / extent as f32);
                let right = rows
                    .iter()
                    .map(|row| i32::from(row.x) + i32::from(row.width))
                    .max()
                    .map_or(pig, |value| value as f32 * pig / extent as f32);
                SkinMask {
                    rows,
                    skin: skin.clone(),
                    extent,
                    left,
                    right,
                    top,
                    bottom,
                }
            });
        }
        if let Some(mask) = &self.mask {
            if let Some(x11) = &mut self.x11 {
                x11.shape(
                    &mask.rows,
                    offset,
                    y + float,
                    bubble.as_ref().map(|(_, bounds)| *bounds),
                );
            } else if platform::PlatformKind::detect() == platform::PlatformKind::Wayland {
                let origin = (offset.round() as i32, (y + float).round() as i32);
                if self.last_input_origin != Some(origin) {
                    let input: Vec<_> = mask
                        .rows
                        .iter()
                        .map(|row| {
                            Bounds::new(
                                point(
                                    px((origin.0 + i32::from(row.x)) as f32),
                                    px((origin.1 + i32::from(row.y)) as f32),
                                ),
                                size(px(f32::from(row.width)), px(f32::from(row.height))),
                            )
                        })
                        .collect();
                    window.set_input_region(&input);
                    self.last_input_origin = Some(origin);
                }
            }
        }
        let top = y + self.mask.as_ref().map_or(0., |mask| mask.top);
        let top = bubble
            .as_ref()
            .map_or(top, |(_, (_, bubble_y, _, _))| top.min(*bubble_y));
        let bottom = y + self.mask.as_ref().map_or(pig, |mask| mask.bottom);
        let gap = desktop_placement::GAP;
        let native_top = (top - gap).max(0.);
        let native_bottom = (bottom + gap).min(HEIGHT);
        let left = self.mask.as_ref().map_or(0., |mask| mask.left);
        let right = self.mask.as_ref().map_or(pig, |mask| mask.right);
        let screen = self
            .x11
            .as_ref()
            .and_then(|x11| x11.screen_anchor(offset + left, top, right - left, bottom - top));
        if screen.is_some() || platform::PlatformKind::detect() == platform::PlatformKind::Wayland {
            let pet = desktop::PetAttachment {
                parent: window.window_handle(),
                anchor: Bounds::new(
                    point(px(offset), px(native_top)),
                    size(px(pig), px(native_bottom - native_top)),
                ),
                screen,
            };
            cx.defer(move |cx| desktop::update_attachment(pet, cx));
        }
        let art = pages::skin_art::embedded_path(&skin)
            .map(gpui::ImageSource::from)
            .or_else(|| custom.map(Into::into))
            .unwrap_or_else(|| "piggy-skin/default".into());
        div()
            .size_full()
            .relative()
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.finish_drag(cx);
                }),
            )
            .on_mouse_move(cx.listener(|this, event, window, _| this.drag(event, window)))
            .when_some(bubble, |root, (text, (x, y, width, height))| {
                root.child(
                    div()
                        .absolute()
                        .left(px(x))
                        .top(px(y))
                        .w(px(width))
                        .h(px(height))
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(16.))
                        .border_1()
                        .border_color(rgb(theme::BORDER_LIGHT))
                        .bg(rgb(theme::BG_INPUT))
                        .text_color(rgb(theme::TEXT_BODY))
                        .text_size(px(text_size))
                        .line_height(gpui::relative(1.35))
                        .text_center()
                        .child(text),
                )
            })
            .child(
                div()
                    .absolute()
                    .left(px(offset))
                    .top(px(y))
                    .size(px(pig))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, event: &gpui::MouseDownEvent, _, _| {
                            this.begin_drag(event.position)
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            if this.finish_drag(cx) {
                                this.model.update(cx, |state, cx| {
                                    state.desktop_care(false);
                                    cx.notify();
                                });
                                cx.defer(desktop::toggle_panel);
                            }
                        }),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, _, _, cx| {
                            this.model.update(cx, |state, cx| {
                                state.desktop_care(true);
                                cx.notify();
                            });
                        }),
                    )
                    .child(
                        img(art)
                            .absolute()
                            .top(px(float))
                            .left(px((pig - width) / 2.))
                            .w(px(width))
                            .h(px(pig))
                            .object_fit(ObjectFit::Contain),
                    ),
            )
    }
}

fn custom_skin_path(key: &str) -> Option<PathBuf> {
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
    pub(crate) fn desktop_care(&mut self, feed: bool) {
        let now = now_ms();
        if !action_allowed(self.desktop_action_at, now, panel_action_cooldown_ms()) {
            return;
        }
        self.desktop_action_at = now;
        if self.view.dead || !self.view.hatched {
            self.pet_line(PetMotionState::Speak, "打开面板看看小猪吧。".into());
            return;
        }
        let result = if feed {
            let food = self
                .view
                .inventory
                .iter()
                .find(|(key, count)| {
                    *count > 0 && item_by_key(key).is_some_and(|item| item.kind == ItemKind::Food)
                })
                .map(|(key, _)| key.clone());
            if let Some(food) = food {
                self.use_bag_item(&food)
            } else {
                self.pet_line(PetMotionState::Speak, "背包里没有食物了。".into());
                "背包里没有食物了。".into()
            }
        } else {
            self.pet_from_scene()
        };
        if self.retry_save.is_some() {
            self.pet_line(
                PetMotionState::Speak,
                "这次没保存下来，在面板里重试吧。".into(),
            );
        }
        self.dialogue_reply = Some(result);
    }

    pub(crate) fn react_to_care(&mut self, kind: &str) {
        let Some(line) = event_line(kind) else { return };
        let state = match kind {
            "fed" => PetMotionState::Eat,
            "bathed" => PetMotionState::Bathe,
            "petted" | "played" => PetMotionState::Play,
            _ => PetMotionState::Speak,
        };
        self.pet_line(state, line.into());
    }

    pub(crate) fn pet_line(&mut self, state: PetMotionState, line: String) {
        if !self.view.quiet
            && let Some(sink) = &mut self.voice_sink
        {
            sink.on_voice_event(&VoiceEvent::PetLine(line.clone()));
        }
        self.desktop_feedback = Some(PetFeedback {
            state,
            line,
            started: Instant::now(),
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
