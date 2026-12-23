use super::*;

// Motion effects only transform the resident's cached stage/skin art.
pub(super) fn body_key(keys: &[String; Pose::ALL.len()], pose: Pose, dead: bool) -> &str {
    if dead { "grave" } else { &keys[pose as usize] }
}

pub(super) fn body_layer(
    image: Arc<gpui::RenderImage>,
    (x, y, w, h): Rect,
    layout: PetLayout,
    transform: Transform,
    origin: (f32, f32),
    opacity: f32,
) -> Div {
    placed((0., 0., layout.host_width, layout.height))
        .opacity(opacity)
        .child(
            gpui::canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    // Flexbox aligns to whole pixels. The canvas leaves the
                    // sprite's origin and scale fractional for GPU sampling.
                    let base = Bounds::new(bounds.origin + point(px(x), px(y)), size(px(w), px(h)));
                    paint_sprite(window, base, image, transform, origin);
                },
            )
            .size_full(),
        )
}

pub(super) fn paint_sprite(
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
    let result = if transform.degrees == 0. {
        window.paint_image_subpixel(sprite, image)
    } else {
        window.paint_image_rotated(
            sprite,
            image,
            pivot,
            gpui::Radians(transform.degrees.to_radians()),
        )
    };
    if let Err(error) = result {
        static REPORTED: std::sync::Once = std::sync::Once::new();
        REPORTED.call_once(|| startup_error(&format!("无法绘制桌宠图像：{error:#}")));
    }
}

pub(super) fn load_hand_frames() -> [SkinMask; 5] {
    hand_sheet(include_bytes!("../../assets/animations/pet-hand/hand.webp"))
}

pub(super) fn load_shoo_hand_frames() -> [SkinMask; 3] {
    hand_sheet(include_bytes!(
        "../../assets/animations/pet-hand/shoo-hand.webp"
    ))
}

fn hand_sheet<const N: usize>(bytes: &[u8]) -> [SkinMask; N] {
    let sheet = image::load_from_memory(bytes).expect("bundled hand sheet decodes");
    assert_eq!((sheet.width(), sheet.height()), (256 * N as u32, 256));
    std::array::from_fn(|index| {
        let frame = sheet.crop_imm(index as u32 * 256, 0, 256, 256);
        SkinMask::from_image(frame, 0)
    })
}

pub(super) fn render_image(mut rgba: image::RgbaImage) -> Arc<gpui::RenderImage> {
    for pixel in rgba.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    Arc::new(gpui::RenderImage::new(vec![image::Frame::new(rgba)]))
}

pub(super) fn hand_geometry(
    pose: SnapPose,
    (left, top, right, bottom): (f32, f32, f32, f32),
) -> (Rect, (f32, f32)) {
    let ratio = (bottom - top) / 78.90625;
    let edge = 514. * (105. / 500.) * ratio;
    if pose.hand_kind == HandKind::Shoo {
        let pivot = (103. / 256., 0.94);
        // Match the petting hand scale so waving and patting feel like one hand.
        let x = (left + right) / 2. + (pose.hand_x - 4.) * ratio - pivot.0 * edge;
        let y = top + (pose.hand_y + 10.) * ratio - pivot.1 * edge;
        return ((x, y, edge, edge), pivot);
    }
    let pivot = (18. / 514., pose.wrist / 514.);
    let x = (left + right) / 2. + (pose.hand_x - 59.) * ratio - pivot.0 * edge;
    let y = bottom + (pose.hand_y - 109.453125) * ratio - pivot.1 * edge;
    ((x, y, edge, edge), pivot)
}

pub(super) fn placed((x, y, width, height): Rect) -> Div {
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(width))
        .h(px(height))
}

pub(super) fn input_changed<const N: usize>(
    previous: &[Option<Rect>; N],
    next: &[Option<Rect>; N],
) -> bool {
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
pub(super) fn popup_geometry(top: f32, bottom: f32, height: f32) -> (f32, f32) {
    let inset = (top - desktop_placement::GAP).max(0.).round();
    let end = (bottom + desktop_placement::GAP).min(height).round();
    (inset, end - inset)
}

pub(super) fn input_bounds(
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

pub(super) fn visitor_art_key(visitor: &DesktopVisitor) -> &str {
    match visitor.action.as_str() {
        "box" => "box",
        "grave" => "grave",
        _ if skin_art::bytes(&visitor.skin).is_some() => &visitor.skin,
        _ => "default",
    }
}

pub(super) struct VisitorFrame<'a> {
    visitor: &'a DesktopVisitor,
    pub(super) art: &'a SkinMask,
    pub(super) sprite: Rect,
    name: Option<Rect>,
    scale: f32,
    bubble: Rect,
    reaction: Rect,
    pub(super) motion: Transform,
}

impl<'a> VisitorFrame<'a> {
    pub(super) fn new(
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

    pub(super) fn overlays(&self) -> impl Iterator<Item = Rect> {
        [
            self.name,
            self.visitor.bubble.as_ref().map(|_| self.bubble),
            self.status().map(|_| self.reaction),
        ]
        .into_iter()
        .flatten()
    }

    pub(super) fn render(&self, cx: &mut Context<DesktopPet>) -> Div {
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

pub(super) fn centered_pill(available: f32, center: f32, y: f32, width: f32, height: f32) -> Rect {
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

pub(super) fn name_pill_width(text: &str, scale: f32, max_width: f32) -> f32 {
    let units = text
        .chars()
        .map(|ch| if ch.is_ascii() { 0.62 } else { 1.05 })
        .sum::<f32>();
    let text_w = (units * 9.5 * scale).ceil();
    let pad = (18. * scale).max(16.).ceil();
    let min_w = (28. * scale).max(26.).ceil().min(max_width);
    (text_w + pad).clamp(min_w, max_width)
}

pub(super) fn visitor_bounds(left: f32, name: &str, scale: f32, baseline: f32) -> [Rect; 3] {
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

pub(super) fn visitor_pill(rect: Rect, text: &str, lines: usize, scale: f32) -> Div {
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

pub(super) fn pill(bounds: Rect) -> Div {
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

pub(super) fn activity_pill(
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
                    .font_family(if cfg!(windows) {
                        "Consolas"
                    } else {
                        "DejaVu Sans Mono"
                    })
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
    pub(super) style: SpeechStyle,
    pub(super) text: String,
    pub(super) size: gpui::Size<Pixels>,
    pub(super) alpha: f32,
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
pub(super) struct SpeechStyle {
    font: f32,
    pub(super) line: f32,
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) limit: f32,
    pub(super) max_width: f32,
    min_width: f32,
}

impl SpeechStyle {
    pub(super) fn new(scale: f32) -> Self {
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

    pub(super) fn bounds(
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

    pub(super) fn measure(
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

    pub(super) fn render(self, bounds: Rect, text: String, alpha: f32) -> Div {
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

pub(super) fn box_shadow(edge: f32) -> Div {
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

pub(super) fn particles(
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
    // The desktop silhouette must be independent of the panel font preference.
    #[cfg(windows)]
    pub(super) fn emoji(_window: &Window, glyph: &str) -> Option<image::DynamicImage> {
        piggy_ui::components::bundled_emoji(glyph).map(image::DynamicImage::ImageRgba8)
    }

    #[cfg(not(windows))]
    pub(super) fn emoji(window: &Window, glyph: &str) -> Option<image::DynamicImage> {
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
        // Some font backends can return an empty color glyph without an
        // error. Use the bundled artwork instead of an invisible first pet.
        if !bgra.chunks_exact(4).any(|pixel| pixel[3] >= 16) {
            return None;
        }
        for pixel in bgra.chunks_exact_mut(4) {
            pixel.swap(0, 2);
        }
        let rgba = image::RgbaImage::from_raw(size.width.0 as u32, size.height.0 as u32, bgra)?;
        Some(rgba.into())
    }

    pub(super) fn for_key(window: &Window, key: &str, extent: u32) -> Self {
        let art = match key {
            "box" => Self::emoji(window, "📦"),
            "grave" => Self::emoji(window, "🪦"),
            _ => None,
        }
        .unwrap_or_else(|| Self::load(key));
        Self::from_image(art, extent)
    }

    pub(super) fn load(key: &str) -> image::DynamicImage {
        skin_art::asset_bytes(key)
            .and_then(|bytes| image::load_from_memory(bytes).ok())
            .or_else(|| custom_skin_path(key).and_then(|path| image::open(path).ok()))
            .unwrap_or_else(|| {
                image::load_from_memory(skin_art::bytes("default").expect("bundled pig"))
                    .expect("bundled pig decodes")
            })
    }

    pub(super) fn from_image(source: image::DynamicImage, extent: u32) -> Self {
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

    pub(super) fn resize_mask(&mut self, extent: u32) {
        if self.extent == extent {
            return;
        }
        self.extent = extent;
        self.rows = desktop_shape::image_rows(&self.source, extent);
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
