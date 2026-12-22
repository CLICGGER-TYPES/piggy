//! Header, dock and labels
//! are retained independently. Only an actual content change replaces a tree.
mod build;
pub use build::route_wheel;

use super::{
    catalog::{FurnitureCatalog, PACK_SERIES},
    juice::{Cue, UiJuice},
    play::{ControlMode, Edit, Rig},
    surface::rgb,
    *,
};
use bevy::{
    image::{CompressedImageFormats, ImageSampler, ImageType},
    text::{FontCx, FontSize, FontSource},
    window::PrimaryWindow,
};

const CREAM: u32 = 0xfffbf2;
const PAPER: u32 = 0xfffdf8;
const SAND: u32 = 0xe4d8c1;
const INK: u32 = 0x4e3b2b;
const MUTED: u32 = 0x8c7762;
const TEAL: u32 = 0x18a89a;
const MINT: u32 = 0xe6f9f6;
const PEACH: u32 = 0xff7e6b;
const GOLD: u32 = 0xf5c451;
const DISABLED: u32 = 0xf0ece2;

// These are lookup keys shared with scene definitions and dialogue, never
// platform glyphs. The atlas contains eight 72px naive-icons per row.
const ICONS: &str =
    "🏡🌿🏖💧☀🌇🌙🐷📷💗🍎🛋✅🔒↻🗑↺🐠🌐🫧🛏☕🖥📚💡🪴🧶⛱🌷🪑🏮›⇄💤🎵🍹✨💻🌊🌱🌵☁🍰🍊🎣👋🎁❤💬🎉";

#[derive(Resource)]
pub struct Type {
    font: FontSource,
    chat_font: FontSource,
    icons: Handle<Image>,
}

pub fn setup(
    mut c: Commands,
    mut fonts: ResMut<Assets<Font>>,
    mut font_cx: ResMut<FontCx>,
    mut images: ResMut<Assets<Image>>,
) {
    c.spawn(super::transit::overlay_node());
    let latin = fonts.add(Font::from_bytes(
        include_bytes!("../../assets/Nunito-ExtraBold.ttf").to_vec(),
    ));
    let chinese = fonts.add(Font::from_bytes(
        include_bytes!("../../assets/NotoSansSC-subset.ttf").to_vec(),
    ));
    // System family sources go through Parley's short-lived path cache. Copy
    // the selected face data into a memory-backed family once so repeated HUD
    // layouts reuse its Blob id after that cache prunes the path entry.
    let cjk_fallback =
        register_system_font("Noto Sans CJK SC", "Piggy Noto Sans CJK SC", &mut font_cx)
            .map(|(source, _)| source)
            .unwrap_or_else(|| FontSource::family("Noto Sans CJK SC"));
    let emoji_fallback =
        register_system_font("Noto Color Emoji", "Piggy Noto Color Emoji", &mut font_cx)
            .map(|(source, _)| source)
            .unwrap_or_else(|| FontSource::family("Noto Color Emoji"));
    let atlas = Image::from_buffer(
        include_bytes!("../../assets/island-icons.png"),
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        default(),
    )
    .expect("bundled island icon atlas");
    c.insert_resource(Type {
        font: FontSource::list([
            FontSource::Handle(latin.clone()),
            FontSource::Handle(chinese.clone()),
        ]),
        chat_font: FontSource::list([
            FontSource::Handle(latin),
            FontSource::Handle(chinese),
            cjk_fallback,
            emoji_fallback,
        ]),
        icons: images.add(atlas),
    });
}

fn register_system_font(
    family: &str,
    alias: &str,
    font_cx: &mut FontCx,
) -> Option<(FontSource, u32)> {
    let family_id = font_cx.collection.family_id(family)?;
    let context = &mut font_cx.context;
    let mut query = context.collection.query(&mut context.source_cache);
    query.set_families([family_id]);
    let mut data = None;
    query.matches_with(|font| {
        data = Some((font.blob.clone(), font.index));
        fontique::QueryStatus::Stop
    });
    drop(query);
    let (data, source_index) = data?;
    let font = read_fonts::FontRef::from_index(data.as_ref(), source_index).ok()?;
    let standalone = standalone_font_data(&font)?;
    let registered = font_cx.collection.register_fonts(
        fontique::Blob::from(standalone),
        Some(fontique::FontInfoOverride {
            family_name: Some(alias),
            ..Default::default()
        }),
    );
    drop(registered);

    // A standalone SFNT is index zero. Extracting the exact original TTC face
    // before registration avoids alias selection choosing another region.
    let alias_id = font_cx.collection.family_id(alias)?;
    let context = &mut font_cx.context;
    let mut query = context.collection.query(&mut context.source_cache);
    query.set_families([alias_id]);
    let mut alias_index = None;
    query.matches_with(|font| {
        alias_index = Some(font.index);
        fontique::QueryStatus::Stop
    });
    if alias_index != Some(0) {
        #[cfg(test)]
        eprintln!(
            "font face alias mismatch family={family:?} source_index={source_index} alias_index={alias_index:?}"
        );
        return None;
    }
    Some((FontSource::family(alias), source_index))
}

fn standalone_font_data(font: &read_fonts::FontRef<'_>) -> Option<Vec<u8>> {
    let directory = font.table_directory();
    let records = directory.table_records();
    let count = records.len();
    if count == 0 || count > u16::MAX as usize {
        return None;
    }
    let max_power = 1usize.checked_shl(usize::BITS - 1 - count.leading_zeros())?;
    let search_range = max_power.checked_mul(16)?;
    let mut output = Vec::with_capacity(12 + count * 16);
    output.extend_from_slice(&directory.sfnt_version().to_be_bytes());
    output.extend_from_slice(&(count as u16).to_be_bytes());
    output.extend_from_slice(&(search_range as u16).to_be_bytes());
    output.extend_from_slice(&((usize::BITS - 1 - count.leading_zeros()) as u16).to_be_bytes());
    output.extend_from_slice(&((count * 16 - search_range) as u16).to_be_bytes());

    let data_start = 12 + count * 16;
    let mut table_data = Vec::new();
    let mut head_offset = None;
    let mut records_bytes = Vec::with_capacity(count * 16);
    for record in records {
        while (data_start + table_data.len()) % 4 != 0 {
            table_data.push(0);
        }
        let offset = data_start.checked_add(table_data.len())?;
        let bytes = font.table_data(record.tag())?.as_bytes();
        if record.tag().to_be_bytes() == *b"head" {
            head_offset = Some(offset);
        }
        records_bytes.extend_from_slice(&record.tag().to_be_bytes());
        records_bytes.extend_from_slice(&record.checksum().to_be_bytes());
        records_bytes.extend_from_slice(&(offset as u32).to_be_bytes());
        records_bytes.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
        table_data.extend_from_slice(bytes);
    }
    output.extend_from_slice(&records_bytes);
    output.extend_from_slice(&table_data);
    let head_offset = head_offset?;
    if head_offset + 12 > output.len() {
        return None;
    }
    output[head_offset + 8..head_offset + 12].fill(0);
    let checksum = output.chunks(4).fold(0u32, |sum, chunk| {
        let mut word = [0u8; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        sum.wrapping_add(u32::from_be_bytes(word))
    });
    output[head_offset + 8..head_offset + 12]
        .copy_from_slice(&0xB1B0_AFBAu32.wrapping_sub(checksum).to_be_bytes());
    Some(output)
}

#[cfg(test)]
mod font_fallback_tests {
    use super::*;
    use bevy::text::{ComputedTextBlock, LayoutCx, RemSize, TextElement, TextPipeline};

    #[test]
    fn repeated_text_layout_reuses_real_and_fixture_fallback_faces_after_prunes() {
        let mut font_cx = FontCx::default();
        let families = ["Noto Sans CJK SC", "Noto Color Emoji"];
        let mut sources = Vec::new();
        for (index, family) in families.into_iter().enumerate() {
            if let Some(path) = system_font_path(family) {
                let is_ttc = path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("ttc"));
                font_cx.collection.load_fonts_from_paths([path]);
                let family_id = font_cx.collection.family_id(family).unwrap();
                let context = &mut font_cx.context;
                let mut query = context.collection.query(&mut context.source_cache);
                query.set_families([family_id]);
                let mut original = None;
                query.matches_with(|font| {
                    original = Some((font.blob.clone(), font.index));
                    fontique::QueryStatus::Stop
                });
                drop(query);
                let original = original.expect("system font must resolve to an original face");
                let alias = format!("Piggy Test {family}");
                let source = register_system_font(family, &alias, &mut font_cx)
                    .expect("memory alias must select the original TTC face index");
                assert_eq!(source.1, original.1);
                sources.push((source.0, Some(source.1), is_ttc, Some(original)));
            } else {
                let alias = format!("Piggy Test Fixture {index}");
                font_cx.collection.register_fonts(
                    fontique::Blob::from(
                        include_bytes!("../../assets/NotoSansSC-subset.ttf").to_vec(),
                    ),
                    Some(fontique::FontInfoOverride {
                        family_name: Some(&alias),
                        ..Default::default()
                    }),
                );
                sources.push((FontSource::family(alias), None, false, None));
            }
        }

        let fonts = Assets::<Font>::default();
        let mut pipeline = TextPipeline::default();
        let mut layout_cx = LayoutCx::default();
        for (source, expected_source_index, is_ttc, original) in sources {
            let font = TextFont {
                font: source.clone(),
                font_size: FontSize::Px(16.),
                ..default()
            };
            let alias = match &source {
                FontSource::Family(name) => name.as_str(),
                _ => panic!("fallback source must be a family"),
            };
            let family_id = font_cx.collection.family_id(alias).unwrap();
            let mut expected = None;
            let mut computed = ComputedTextBlock::default();
            for _round in 0..10 {
                for _ in 0..5 {
                    let context = &mut font_cx.context;
                    let mut query = context.collection.query(&mut context.source_cache);
                    query.set_families([family_id]);
                    let mut matched_face = None;
                    query.matches_with(|font| {
                        matched_face = Some((font.blob.clone(), font.index));
                        fontique::QueryStatus::Stop
                    });
                    drop(query);
                    let (face_blob, face_index) =
                        matched_face.expect("fallback family must match a face");
                    let face = (face_blob.id(), face_index);
                    if expected_source_index.is_some() {
                        assert_eq!(
                            face.1, 0,
                            "extracted system TTC face must become SFNT index 0"
                        );
                        if _round == 0 {
                            let (source_blob, source_index) = original.as_ref().unwrap();
                            assert_same_face_tables(
                                source_blob,
                                *source_index,
                                &face_blob,
                                face_index,
                            );
                        }
                    }
                    if is_ttc {
                        assert!(
                            expected_source_index.unwrap() > 0,
                            "CJK TTC test must cover a nonzero source face"
                        );
                    }
                    if let Some(expected) = expected {
                        assert_eq!(face, expected, "fallback face changed after prune");
                    } else {
                        expected = Some(face);
                    }

                    let text = "Piggy 房间重复排版 🐷";
                    let element = TextElement::Text {
                        text,
                        font: &font,
                        color: Color::WHITE,
                        line_height: default(),
                        letter_spacing: default(),
                    };
                    let measured = pipeline
                        .create_text_measure(
                            Entity::PLACEHOLDER,
                            &fonts,
                            std::iter::once((Entity::PLACEHOLDER, 0, element)),
                            1.,
                            &TextLayout::default(),
                            &mut computed,
                            &mut font_cx,
                            &mut layout_cx,
                            Vec2::new(800., 600.),
                            RemSize(16.),
                        )
                        .unwrap();
                    assert!(measured.max.x > 0., "text must produce a nonempty layout");
                    font_cx.source_cache.prune(2, false);
                }
            }
        }
    }

    fn system_font_path(family: &str) -> Option<std::path::PathBuf> {
        let result = std::process::Command::new("fc-match")
            .args(["-f", "%{family}\n%{file}", family])
            .output()
            .ok()?;
        if !result.status.success() {
            return None;
        }
        let output = String::from_utf8(result.stdout).ok()?;
        let mut lines = output.lines();
        let matched_family = lines.next()?.split(',').next()?.trim();
        if !matched_family.eq_ignore_ascii_case(family) {
            return None;
        }
        let path = std::path::PathBuf::from(lines.next()?.trim());
        path.is_file().then_some(path)
    }

    fn assert_same_face_tables(
        source_blob: &fontique::Blob<u8>,
        source_index: u32,
        alias_blob: &fontique::Blob<u8>,
        alias_index: u32,
    ) {
        let source = read_fonts::FontRef::from_index(source_blob.as_ref(), source_index).unwrap();
        let alias = read_fonts::FontRef::from_index(alias_blob.as_ref(), alias_index).unwrap();
        let source_tables = source.table_directory().table_records();
        let alias_tables = alias.table_directory().table_records();
        assert_eq!(source_tables.len(), alias_tables.len());
        for record in source_tables {
            let mut source_bytes = source.table_data(record.tag()).unwrap().as_bytes().to_vec();
            let mut alias_bytes = alias.table_data(record.tag()).unwrap().as_bytes().to_vec();
            if record.tag().to_be_bytes() == *b"head" {
                // The standalone SFNT requires a newly calculated adjustment.
                source_bytes[8..12].fill(0);
                alias_bytes[8..12].fill(0);
            }
            assert_eq!(
                source_bytes, alias_bytes,
                "registered memory alias must contain the exact selected TTC face tables"
            );
        }
    }
}

#[derive(Resource)]
pub struct Hud {
    pub menu: bool,
    pub block_controls: bool,
    pub chat: chat::Chat,
    pub(super) category: Category,
    pub(super) series: &'static str,
    pub(super) catalog_page: usize,
    pub(super) build_collapsed: bool,
    pub(super) filter_open: bool,
    /// A catalog card was pressed and dragged into the room; the next left
    /// release drops the in-hand item where the ghost is standing.
    pub(super) drag_place: bool,
    pub(super) portal_hint: Option<&'static str>,
    pub(super) hovered: Option<Action>,
    pub(super) pressed: Option<Action>,
}

impl Default for Hud {
    fn default() -> Self {
        let series = match std::env::var("PIGGY_OPEN_DECOR_SERIES").as_deref() {
            Ok(value) if PACK_SERIES.iter().any(|(key, _)| *key == value) => PACK_SERIES
                .iter()
                .find(|(key, _)| *key == value)
                .map_or("", |(key, _)| *key),
            _ => "",
        };
        Self {
            menu: false,
            block_controls: false,
            chat: chat::Chat::default(),
            category: Category::All,
            series,
            catalog_page: 0,
            build_collapsed: false,
            filter_open: false,
            drag_place: false,
            portal_hint: None,
            hovered: None,
            pressed: None,
        }
    }
}

impl Hud {
    pub fn blur(&mut self) {
        self.menu = false;
        self.chat.set_open(false);
        self.filter_open = false;
        self.drag_place = false;
        self.hovered = None;
        self.pressed = None;
    }
    pub fn toggle_catalog(&mut self) {
        self.build_collapsed = !self.build_collapsed;
        if self.build_collapsed {
            self.filter_open = false;
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Action {
    Menu,
    Scene(SceneId),
    Mood(Mood),
    Style(Style),
    Category(Category),
    Series(&'static str),
    FilterToggle,
    CatalogPage(usize),
    CatalogToggle,
    Breeze(bool),
    Chat,
    Input,
    Send,
    Phrase(&'static str),
    ChatPanel,
    Mode,
    Stand,
    Home,
    Build(Edit),
    Panel,
}

#[derive(Component)]
pub struct Button {
    pub action: Action,
    base: u32,
}

impl Button {
    pub fn raised(&self) -> bool {
        self.base == TEAL
    }

    pub fn colors(
        &self,
        style: Style,
        selected: bool,
        hot: bool,
        down: bool,
    ) -> (Color, Color, Color) {
        if style == Style::Aero {
            let active = selected || self.raised();
            let fill = match (active, down, hot) {
                (_, true, _) => 0xb7b5cf,
                (true, _, true) => 0xc6c5ec,
                (true, _, _) => 0xd4d4ed,
                (_, _, true) => 0xebeaf8,
                _ => 0xf7f7f9,
            };
            let edge = if active { 0x777699 } else { 0xbab9ce };
            let ink = if self.base == DISABLED {
                0x767582
            } else {
                0x32323f
            };
            return (rgb(fill).with_alpha(0.93), rgb(edge), rgb(ink));
        }
        if matches!(self.action, Action::Category(_)) {
            let fill = match (selected, down, hot) {
                (_, true, _) => 0xffe2b8,
                (true, _, _) => 0xffd9a6,
                (_, _, true) => 0xfff2dc,
                _ => 0xfff8ea,
            };
            let edge = if selected {
                0xe9ae5f
            } else if hot {
                0xe5c99b
            } else {
                0xe8d9c2
            };
            return (rgb(fill), rgb(edge), rgb(INK));
        }
        if matches!(self.action, Action::Series(_) | Action::FilterToggle) {
            let fill = match (selected, down, hot) {
                (_, true, _) => 0xc9eadf,
                (true, _, _) => 0xbfe7da,
                (_, _, true) => 0xfff4e2,
                _ => 0xfffbf2,
            };
            let edge = if selected { 0x7dbfa9 } else { SAND };
            let ink = if selected { 0x245f52 } else { INK };
            return (rgb(fill), rgb(edge), rgb(ink));
        }
        if matches!(self.action, Action::Build(Edit::New(_))) {
            let fill = match (selected, down, hot) {
                (_, true, _) => 0xffe6bd,
                (true, _, _) => 0xffefd2,
                (_, _, true) => 0xfff9ec,
                _ => 0xfffdf8,
            };
            let edge = if selected {
                0xf0b36a
            } else if hot {
                0xdcc9aa
            } else {
                SAND
            };
            return (rgb(fill), rgb(edge), rgb(INK));
        }
        let base = if selected { TEAL } else { self.base };
        let fill = match (base, down, hot) {
            (TEAL, true, _) => 0x118e82,
            (TEAL, _, true) => 0x1abaaa,
            (_, true, _) => 0xf5dfb4,
            (_, _, true) => 0xfff1d5,
            _ => base,
        };
        let edge = match base {
            MINT => TEAL,
            TEAL => 0x108f82,
            DISABLED => 0xd8c3a5,
            _ => SAND,
        };
        let ink = match base {
            TEAL => PAPER,
            DISABLED => MUTED,
            _ => INK,
        };
        (rgb(fill), rgb(edge), rgb(ink))
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Root {
    Header,
    Dock,
    Labels,
    Chat,
    Menu,
    Catalog,
    BuildBar,
    PortalHint,
}
#[derive(Component)]
pub struct Label(usize);
#[derive(Component)]
pub struct Marker(usize, usize);
#[derive(Component)]
pub struct Draft;
#[derive(Component)]
pub struct History;

impl Action {
    pub fn selected(self, game: &Game, hud: &Hud) -> bool {
        match self {
            Self::Scene(scene) => game.scene == scene,
            Self::Style(style) => game.style == style,
            Self::Category(category) => hud.category == category,
            Self::FilterToggle => hud.filter_open,
            Self::Series(series) => {
                let current = if hud.series.is_empty() {
                    "all"
                } else {
                    hud.series
                };
                current == series
            }
            Self::Mood(mood) => game.mood == mood,
            Self::Breeze(on) => game.breeze == on,
            Self::Build(Edit::New(kind)) => {
                game.editor.selection.is_some_and(|(_, t)| t.kind == kind)
            }
            _ => false,
        }
    }

    fn in_chat(self) -> bool {
        matches!(
            self,
            Self::Input | Self::Send | Self::Phrase(_) | Self::ChatPanel
        )
    }

    fn in_menu(self) -> bool {
        matches!(
            self,
            Self::Scene(_)
                | Self::Style(_)
                | Self::Category(_)
                | Self::Series(_)
                | Self::CatalogPage(_)
                | Self::Mood(_)
                | Self::Breeze(_)
        )
    }

    fn apply(self, game: &mut Game, rig: &mut Rig, hud: &mut Hud, link: Option<&mut Connection>) {
        match self {
            Self::Menu => {
                hud.menu = !hud.menu;
                hud.chat.set_open(false);
            }
            Self::Scene(scene) => {
                if scene != game.scene {
                    game.switch(scene);
                    rig.reset();
                }
            }
            Self::Mood(mood) => {
                if mood != game.mood {
                    game.mood = mood;
                    game.revision += 1;
                }
            }
            Self::Style(style) => game.set_style(style),
            Self::Category(category) => {
                hud.category = category;
                hud.catalog_page = 0;
                hud.filter_open = false;
            }
            Self::Series(series) => {
                hud.series = if series == "all" { "" } else { series };
                hud.catalog_page = 0;
                hud.filter_open = false;
            }
            Self::FilterToggle => hud.filter_open = !hud.filter_open,
            Self::CatalogPage(page) => hud.catalog_page = page,
            Self::CatalogToggle => hud.toggle_catalog(),
            Self::Breeze(breeze) => {
                if game.breeze != breeze {
                    game.breeze = breeze;
                    game.revision += 1;
                }
            }
            Self::Chat => {
                hud.menu = false;
                hud.chat.set_open(!hud.chat.open);
            }
            Self::Send => {
                if hud.chat.preedit.is_empty() && chat::send(&hud.chat.draft, game, link) {
                    hud.chat.draft.clear();
                }
            }
            Self::Phrase(text) => {
                chat::send(text, game, link);
            }
            Self::Mode => game.toggle_mode(),
            Self::Stand => {
                if game
                    .actors
                    .first()
                    .is_some_and(|a| matches!(a.activity, play::PigActivity::Showering { .. }))
                {
                    game.stop_shower_for_room_change();
                } else if let Some(a) = game.actors.first_mut() {
                    a.stand();
                }
            }
            Self::Home => rig.reset(),
            Self::Build(edit) => game.edit(edit),
            Self::Panel | Self::ChatPanel | Self::Input => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn buttons(
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut scale: ResMut<UiScale>,
    mut rig: ResMut<Rig>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut game: ResMut<Game>,
    mut hud: ResMut<Hud>,
    query: Query<(
        &Button,
        &ComputedNode,
        &UiGlobalTransform,
        &UiJuice,
        &InheritedVisibility,
    )>,
    mut link: Option<ResMut<Connection>>,
) {
    let factor = (window.width() / 1300.)
        .min(window.height() / 790.)
        .clamp(0.35, 1.45);
    if scale.0 != factor {
        scale.0 = factor;
    }
    if game.transit.is_some() {
        rig.over_ui = true;
        hud.hovered = None;
        hud.pressed = None;
        return;
    }
    if !window.focused {
        rig.over_ui = false;
        hud.hovered = None;
        hud.pressed = None;
        return;
    }
    let mut target = None;
    let mut over = false;
    let mut inside_chat = false;
    for (button, node, global, juice, inherited) in &query {
        let action = button.action;
        // Hidden drawers (closed menu, catalog, chat) must not claim the
        // cursor: their panels stay hit-testable otherwise and block room
        // picking with invisible full-width chrome.
        if !inherited.get()
            || (action.in_chat() && !hud.chat.open)
            || !juice.interactive(&hud, &game)
        {
            continue;
        }
        if action == Action::Input {
            let point = (global.to_scale_angle_translation().2 + vec2(0., node.size().y * 0.45))
                / window.scale_factor();
            if window.ime_position != point {
                window.ime_position = point;
            }
        }
        if !window
            .physical_cursor_position()
            .is_some_and(|p| node.contains_point(*global, p))
        {
            continue;
        }
        over = true;
        inside_chat |= action.in_chat();
        if !matches!(action, Action::Panel | Action::ChatPanel) && button.base != DISABLED {
            target = Some(action);
        }
    }
    rig.over_ui = over;
    hud.hovered = target;
    if mouse.just_pressed(MouseButton::Left) {
        if !over && hud.menu {
            hud.menu = false;
            rig.over_ui = true; // The dismissing click must not also place a prop.
        }
        if hud.chat.open && !inside_chat && target != Some(Action::Chat) {
            hud.chat.set_open(false);
        }
        hud.pressed = target;
    }
    if mouse.just_released(MouseButton::Left)
        && let Some(action) = hud.pressed.take()
        && target == Some(action)
    {
        if !action.in_menu() && action != Action::Menu {
            hud.menu = false;
        }
        action.apply(&mut game, &mut rig, &mut hud, link.as_deref_mut());
    }
    // Sims 4 style drag: a pressed catalog card that leaves the UI and
    // enters the room immediately puts the item in hand, so releasing the
    // button drops it right where the ghost is standing.
    if hud.drag_place && mouse.just_released(MouseButton::Left) && over {
        hud.drag_place = false;
    }
    if mouse.pressed(MouseButton::Left)
        && let Some(Action::Build(Edit::New(kind))) = hud.pressed
        && !over
    {
        game.edit(Edit::New(kind));
        hud.pressed = None;
        hud.drag_place = true;
    }
    if window.ime_enabled != hud.chat.open {
        window.ime_enabled = hud.chat.open;
    }
}

/// Leaving build mode tears down the floating catalog chrome: the filter
/// popup must not reopen on the next entry, and an unfinished card drag or
/// a cancelled selection never leaks a stale placement gesture.
pub fn reset_filter(mut hud: ResMut<Hud>, game: Res<Game>, mut was_active: Local<bool>) {
    if game.editor.selection.is_none() {
        hud.drag_place = false;
    }
    if *was_active && !game.editor.active {
        hud.filter_open = false;
    }
    *was_active = game.editor.active;
}
fn shade() -> BoxShadow {
    BoxShadow::new(rgb(0x3d3428).with_alpha(0.16), px(0), px(3), px(0), px(6))
}
// Three equal scene columns, two gaps, and both sides of the drawer padding/border.
const MENU_CELL: i32 = 176;
const MENU_GAP: i32 = 8;
const MENU_WIDTH: i32 = 3 * MENU_CELL + 2 * MENU_GAP + 2 * (18 + 2);

fn row() -> Node {
    Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        column_gap: px(7),
        border_radius: BorderRadius::MAX,
        ..default()
    }
}

fn strip(top: bool, align: AlignSelf, bottom: f32) -> (Node, UiTransform) {
    let mut node = Node {
        position_type: PositionType::Absolute,
        column_gap: px(12),
        ..row()
    };
    if top {
        node.top = px(23);
    } else {
        node.bottom = px(bottom);
    }
    let mut transform = UiTransform::IDENTITY;
    match align {
        AlignSelf::Start => node.left = px(24),
        AlignSelf::End => node.right = px(24),
        _ => {
            node.left = percent(50);
            transform = UiTransform::from_xy(percent(-50), px(0));
        }
    }
    (node, transform)
}

struct Painter<'a, 'w, 's> {
    c: &'a mut Commands<'w, 's>,
    assets: &'a Type,
    server: &'a AssetServer,
}
impl Painter<'_, '_, '_> {
    fn strip(&mut self, root: Root, align: AlignSelf, bottom: f32) -> Entity {
        self.c
            .spawn((
                root,
                strip(root == Root::Header, align, bottom),
                GlobalZIndex(5),
            ))
            .id()
    }
    fn panel(&mut self, parent: Entity, node: Node, base: u32) -> Entity {
        self.c
            .spawn((
                ChildOf(parent),
                Node {
                    border: UiRect::all(px(2)),
                    ..node
                },
                BorderColor::all(rgb(SAND)),
                BackgroundColor(rgb(base).with_alpha(0.96)),
                Button {
                    action: Action::Panel,
                    base,
                },
                UiJuice::still(),
                shade(),
            ))
            .id()
    }
    fn icon(&mut self, parent: Entity, key: &str, size: f32) {
        let Some(glyph) = key.chars().next() else {
            return;
        };
        if !ICONS.contains(glyph) && glyph != '🚿' {
            self.chat_text(parent, key, size, INK);
            return;
        }
        let glyph = if glyph == '🚿' { '🫧' } else { glyph };
        let index = ICONS.chars().position(|c| c == glyph).unwrap();
        let min = vec2((index % 8) as f32, (index / 8) as f32) * 72.;
        self.c.spawn((
            ChildOf(parent),
            ImageNode::new(self.assets.icons.clone()).with_rect(Rect {
                min,
                max: min + Vec2::splat(72.),
            }),
            Node {
                width: px(size),
                height: px(size),
                ..default()
            },
        ));
    }
    fn text(&mut self, parent: Entity, line: &str, size: f32, color: u32) {
        self.text_font(parent, line, size, color, self.assets.font.clone());
    }
    fn chat_text(&mut self, parent: Entity, line: &str, size: f32, color: u32) {
        self.text_font(parent, line, size, color, self.assets.chat_font.clone());
    }
    fn text_font(&mut self, parent: Entity, line: &str, size: f32, color: u32, font: FontSource) {
        self.c.spawn((
            ChildOf(parent),
            Text::new(line),
            TextFont {
                font,
                font_size: FontSize::Px(size),
                ..default()
            },
            TextColor(rgb(color)),
        ));
    }
    fn button(
        &mut self,
        parent: Entity,
        action: Action,
        base: u32,
        icon: &str,
        label: &str,
    ) -> Entity {
        let catalog = matches!(action, Action::Build(Edit::New(_)));
        let category = matches!(action, Action::Category(_));
        let series = matches!(action, Action::Series(_));
        let pager = matches!(action, Action::CatalogPage(_));
        let toggle = matches!(action, Action::CatalogToggle);
        let filter_toggle = matches!(action, Action::FilterToggle);
        let build_action = matches!(action, Action::Build(_)) && !catalog;
        let small = action.in_menu() || action.in_chat();
        let node = if category {
            Node {
                width: px(96),
                height: px(35),
                padding: UiRect::horizontal(px(6)),
                border_radius: BorderRadius::all(px(10)),
                column_gap: px(2),
                ..row()
            }
        } else if catalog {
            Node {
                width: px(96),
                height: px(78),
                padding: UiRect::all(px(3)),
                border_radius: BorderRadius::all(px(10)),
                column_gap: px(0),
                flex_direction: FlexDirection::Column,
                row_gap: px(1),
                overflow: Overflow::clip(),
                ..row()
            }
        } else if series {
            Node {
                width: px(54),
                height: px(26),
                padding: UiRect::all(px(0)),
                border_radius: BorderRadius::all(px(9)),
                ..row()
            }
        } else if pager {
            Node {
                width: px(22),
                height: px(162),
                padding: UiRect::all(px(0)),
                border_radius: BorderRadius::all(px(10)),
                ..row()
            }
        } else if toggle || filter_toggle {
            Node {
                height: px(24),
                padding: UiRect::horizontal(px(8)),
                border_radius: BorderRadius::MAX,
                ..row()
            }
        } else if build_action {
            Node {
                height: px(42),
                padding: UiRect::horizontal(px(13)),
                border_radius: BorderRadius::MAX,
                column_gap: px(5),
                ..row()
            }
        } else {
            Node {
                width: if action.in_menu() {
                    px(MENU_CELL)
                } else {
                    Val::Auto
                },
                height: px(if small { 42 } else { 50 }),
                padding: UiRect::horizontal(px(if small { 11 } else { 16 })),
                column_gap: px(if small { 5 } else { 7 }),
                ..row()
            }
        };
        let shadow = if base == TEAL {
            BoxShadow::new(rgb(0x0b8e82), px(0), px(4), px(0), px(0))
        } else {
            shade()
        };
        let e = self
            .c
            .spawn((
                ChildOf(parent),
                Node {
                    border: UiRect::all(px(2)),
                    flex_shrink: 0.,
                    ..node
                },
                Button { action, base },
                UiJuice::still(),
                BackgroundColor(rgb(base)),
                BorderColor::all(rgb(SAND)),
                shadow,
            ))
            .id();
        if !icon.is_empty() {
            self.icon(
                e,
                icon,
                if catalog {
                    20.
                } else if pager {
                    14.
                } else if build_action {
                    22.
                } else if small {
                    23.
                } else {
                    28.
                },
            );
        }
        if !label.is_empty() {
            self.text(
                e,
                label,
                if catalog {
                    11.
                } else if category {
                    13.
                } else if series || toggle || filter_toggle {
                    12.
                } else if pager {
                    14.
                } else if build_action {
                    15.
                } else if small {
                    16.
                } else {
                    18.
                },
                INK,
            );
        }
        match action {
            Action::Menu => {
                let chevron = self
                    .c
                    .spawn((ChildOf(e), row(), UiJuice::new(Cue::Chevron, false)))
                    .id();
                self.icon(chevron, "›", 19.);
            }
            Action::Mode => {
                let key = self
                    .c
                    .spawn((
                        ChildOf(e),
                        Node {
                            padding: UiRect::axes(px(8), px(2)),
                            border_radius: BorderRadius::all(px(9)),
                            ..row()
                        },
                        BackgroundColor(rgb(GOLD)),
                        UiJuice::still(),
                    ))
                    .id();
                self.text(key, "Tab", 15., INK);
            }
            _ => {}
        }
        e
    }

    fn head(&mut self, game: &Game, changed: bool) {
        let scene = game.scene.definition();
        let left = self.strip(Root::Header, AlignSelf::Start, 0.);
        let trigger = self.button(
            left,
            Action::Menu,
            CREAM,
            scene.icon,
            if game.style == Style::Aero {
                scene.dream_title
            } else {
                scene.title
            },
        );
        self.c.entity(trigger).insert(UiJuice::changed(changed));
    }

    fn drawer(&mut self, root: Root, top: Option<i32>, bottom: Option<i32>, width: i32) -> Entity {
        let container = self
            .c
            .spawn((
                root,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(24),
                    top: top.map_or(Val::Auto, px),
                    bottom: bottom.map_or(Val::Auto, px),
                    ..default()
                },
                GlobalZIndex(8),
            ))
            .id();
        self.panel(
            container,
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                width: px(width),
                row_gap: px(10),
                padding: UiRect::all(px(18)),
                border_radius: BorderRadius::all(px(26)),
                ..default()
            },
            CREAM,
        )
    }

    fn menu(&mut self, style: Style) {
        let menu = self.drawer(Root::Menu, Some(87), None, MENU_WIDTH);
        self.c.entity(menu).insert(UiJuice::new(Cue::Menu, false));
        let mut index = 0;
        for (title, choices) in [
            (
                "场景",
                SCENES
                    .iter()
                    .map(|s| {
                        (
                            Action::Scene(s.id),
                            s.icon,
                            if style == Style::Warm {
                                s.title
                            } else {
                                s.dream_title
                            },
                        )
                    })
                    .collect::<Vec<_>>(),
            ),
            (
                "风格",
                vec![
                    (Action::Style(Style::Warm), "🌿", "动森暖木"),
                    (Action::Style(Style::Aero), "☁", "千禧梦核"),
                ],
            ),
            (
                "时段与天气",
                vec![
                    (Action::Mood(Mood::Day), "☀", "白天"),
                    (Action::Mood(Mood::Sunset), "🌇", "黄昏"),
                    (Action::Mood(Mood::Night), "🌙", "夜晚"),
                ],
            ),
            (
                "",
                vec![
                    (Action::Breeze(false), "☁", "晴朗"),
                    if style == Style::Warm {
                        (Action::Breeze(true), "🫧", "微风气泡")
                    } else {
                        (Action::Breeze(true), "☁", "浮云微风")
                    },
                ],
            ),
        ] {
            if !title.is_empty() {
                self.text(menu, title, 16., INK);
            }
            let row_size = if title == "场景" {
                3
            } else {
                choices.len().max(1)
            };
            for row_choices in choices.chunks(row_size) {
                let line = self
                    .c
                    .spawn((
                        ChildOf(menu),
                        Node {
                            justify_content: JustifyContent::Start,
                            column_gap: px(MENU_GAP),
                            ..row()
                        },
                    ))
                    .id();
                for &(action, icon, label) in row_choices {
                    let e = self.button(line, action, PAPER, icon, label);
                    self.c
                        .entity(e)
                        .insert(UiJuice::new(Cue::Choice(index), false));
                    index += 1;
                }
            }
        }
    }

    fn portal_hint(&mut self, line: &str) {
        let root = self
            .c
            .spawn((
                Root::PortalHint,
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(50),
                    top: px(67),
                    ..default()
                },
                UiTransform::from_xy(percent(-50), px(0)),
                GlobalZIndex(12),
            ))
            .id();
        let pill = self
            .c
            .spawn((
                ChildOf(root),
                Node {
                    padding: UiRect::axes(px(15), px(8)),
                    border_radius: BorderRadius::all(px(18)),
                    ..row()
                },
                BackgroundColor(rgb(CREAM).with_alpha(0.96)),
                BorderColor::all(rgb(SAND)),
                UiJuice::still(),
                shade(),
            ))
            .id();
        self.text(pill, line, 16., INK);
    }

    fn footer(&mut self, game: &Game, dock: &Dock, old: Option<&Dock>) {
        if game.editor.active {
            // Build mode owns the top bar and bottom catalog; keep the
            // ordinary dock out of the room's way.
            return;
        }
        let bottom = 24.;
        let right = self.strip(Root::Dock, AlignSelf::End, bottom);
        self.button(right, Action::Home, CREAM, "⌂", "回家");
        let (icon, label, fill) = if game.editor.locked {
            ("🔒", "锁定", DISABLED)
        } else {
            ("🛋", "装修", TEAL)
        };
        self.button(right, Action::Build(Edit::Toggle), fill, icon, label);
        let left = self.strip(Root::Dock, AlignSelf::Start, bottom);
        let chat = self.button(
            left,
            Action::Chat,
            CREAM,
            "💬",
            &dock
                .people
                .map_or_else(|| "聊天".into(), |n| format!("聊天 · {n}人")),
        );
        self.c.entity(chat).insert(UiJuice::changed(
            old.is_some_and(|o| o.people != dock.people || o.unread != dock.unread),
        ));
        if dock.unread {
            self.c.spawn((
                ChildOf(chat),
                Node {
                    width: px(11),
                    height: px(11),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(rgb(PEACH)),
                UiJuice::still(),
            ));
        }
        let stats = self.panel(
            left,
            Node {
                height: px(50),
                padding: UiRect::horizontal(px(15)),
                ..row()
            },
            CREAM,
        );
        self.c
            .entity(stats)
            .insert(UiJuice::changed(old.is_some_and(|o| o.stats != dock.stats)));
        self.icon(stats, "💗", 25.);
        self.text(stats, &format!("{}%", dock.stats.0), 19., INK);
        self.c.spawn((
            ChildOf(stats),
            Node {
                width: px(2),
                height: px(18),
                margin: UiRect::horizontal(px(4)),
                ..default()
            },
            BackgroundColor(rgb(SAND)),
        ));
        self.icon(stats, "🍎", 25.);
        self.text(stats, &format!("{}%", dock.stats.1), 19., INK);
        let (icon, label) = match game.mode {
            ControlMode::Pig => ("🐷", "控猪"),
            ControlMode::Camera => ("📷", "镜头"),
        };
        let mode = self.button(left, Action::Mode, MINT, icon, label);
        self.c
            .entity(mode)
            .insert(UiJuice::changed(old.is_some_and(|o| o.mode != dock.mode)));
        if let Some((icon, label)) = dock.secondary {
            let center = self.strip(Root::Dock, AlignSelf::Center, bottom);
            self.button(center, Action::Stand, PAPER, icon, label);
        }
        if let Some((msg, _)) = &game.message {
            let center = self.strip(Root::Dock, AlignSelf::Center, bottom + 62.);
            let chip = self.panel(
                center,
                Node {
                    height: px(40),
                    padding: UiRect::horizontal(px(16)),
                    ..row()
                },
                CREAM,
            );
            self.text(chip, msg, 15., INK);
        }
    }

    fn chat(&mut self, game: &Game, open: bool) {
        let panel = self.drawer(
            Root::Chat,
            None,
            Some(if game.editor.active { 252 } else { 88 }),
            426,
        );
        self.c.entity(panel).insert((
            UiJuice::new(Cue::Chat, open),
            Button {
                action: Action::ChatPanel,
                base: CREAM,
            },
        ));
        let s = &game.snapshot;
        let header = if s.room_connected {
            format!(
                "联机房间 · {} · {}人",
                s.room_code.as_deref().unwrap_or("—"),
                s.visitors.len() + 1
            )
        } else {
            "出猪屋 · 单人".to_owned()
        };
        let title = self
            .c
            .spawn((
                ChildOf(panel),
                Node {
                    justify_content: JustifyContent::Start,
                    ..row()
                },
            ))
            .id();
        self.icon(title, if s.room_connected { "🌐" } else { "🏡" }, 26.);
        self.text(title, &header, 18., INK);
        let history = self
            .c
            .spawn((
                ChildOf(panel),
                History,
                Node {
                    flex_direction: FlexDirection::Column,
                    min_height: px(60),
                    max_height: px(258),
                    overflow: Overflow::scroll_y(),
                    row_gap: px(6),
                    padding: UiRect::all(px(4)),
                    ..default()
                },
                ScrollPosition(Vec2::new(0., 10000.)),
            ))
            .id();
        if s.room_chat.is_empty() {
            self.text(history, "还没有消息，和小猪打个招呼吧！", 16., MUTED);
        }
        for entry in &s.room_chat {
            let mine = entry.is_self;
            let line = self
                .c
                .spawn((
                    ChildOf(history),
                    Node {
                        max_width: px(336),
                        flex_shrink: 0.,
                        align_self: if mine {
                            AlignSelf::End
                        } else {
                            AlignSelf::Start
                        },
                        padding: UiRect::axes(px(12), px(6)),
                        border_radius: BorderRadius::all(px(16)),
                        border: UiRect::all(px(1)),
                        ..default()
                    },
                    BackgroundColor(rgb(if mine { MINT } else { PAPER })),
                    BorderColor::all(rgb(if mine { 0xb5e6dd } else { SAND })),
                ))
                .id();
            let name = if mine {
                "我".into()
            } else {
                abbreviate(&entry.sender_name, 10)
            };
            self.chat_text(line, &format!("{name}  ·  {}", entry.text), 16., INK);
        }
        let phrases = self
            .c
            .spawn((
                ChildOf(panel),
                Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..row()
                },
            ))
            .id();
        for (icon, text) in [("👋", "嗨！"), ("❤", "贴贴"), ("✨", "好看"), ("🎉", "耶")]
        {
            self.button(phrases, Action::Phrase(text), PAPER, icon, text);
        }
        let input = self.c.spawn((ChildOf(panel), row())).id();
        let field = self
            .c
            .spawn((
                ChildOf(input),
                Node {
                    height: px(44),
                    flex_grow: 1.,
                    flex_basis: px(0),
                    padding: UiRect::horizontal(px(12)),
                    border: UiRect::all(px(2)),
                    justify_content: JustifyContent::Start,
                    overflow: Overflow::clip(),
                    ..row()
                },
                BackgroundColor(rgb(PAPER)),
                BorderColor::all(rgb(TEAL)),
                shade(),
                Button {
                    action: Action::Input,
                    base: MINT,
                },
                UiJuice::still(),
            ))
            .id();
        self.c.spawn((
            ChildOf(field),
            Draft,
            Text::new(""),
            TextFont {
                font: self.assets.chat_font.clone(),
                font_size: FontSize::Px(16.),
                ..default()
            },
            TextLayout::no_wrap(),
            TextColor(rgb(INK)),
        ));
        self.button(input, Action::Send, TEAL, "", "发送");
    }
    fn markers(&mut self, actor: usize, icons: &str) {
        for (i, ch) in icons.chars().enumerate() {
            let root = self
                .c
                .spawn((
                    Root::Labels,
                    Marker(actor, i),
                    GlobalZIndex(3),
                    Node {
                        position_type: PositionType::Absolute,
                        ..default()
                    },
                ))
                .id();
            self.icon(root, &ch.to_string(), 25.);
        }
    }
    fn label(&mut self, i: usize, name: &str, bubble: Option<&str>) {
        let root = self
            .c
            .spawn((
                Root::Labels,
                Label(i),
                GlobalZIndex(2),
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
            ))
            .id();
        let root = self
            .c
            .spawn((
                ChildOf(root),
                UiTransform::from_xy(percent(-50), percent(-100)),
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(9),
                    max_width: px(265),
                    ..default()
                },
            ))
            .id();
        if let Some(bubble) = bubble.filter(|s| !s.is_empty()) {
            let balloon = self
                .c
                .spawn((
                    ChildOf(root),
                    Node {
                        padding: UiRect::axes(px(14), px(8)),
                        max_width: px(264),
                        border: UiRect::all(px(2)),
                        border_radius: BorderRadius::all(px(17)),
                        ..row()
                    },
                    UiJuice::still(),
                    BackgroundColor(rgb(PAPER)),
                    BorderColor::all(rgb(SAND)),
                    shade(),
                ))
                .id();
            self.c.spawn((
                ChildOf(balloon),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(-7),
                    border: UiRect {
                        right: px(2),
                        bottom: px(2),
                        ..default()
                    },
                    width: px(11),
                    height: px(11),
                    ..default()
                },
                UiTransform::from_rotation(Rot2::radians(std::f32::consts::FRAC_PI_4)),
                BackgroundColor(rgb(PAPER)),
                BorderColor::all(rgb(SAND)),
            ));
            let mut line = bubble;
            if let Some(ch) = line.chars().next()
                && ICONS.contains(ch)
            {
                self.icon(balloon, &ch.to_string(), 21.);
                line = line[ch.len_utf8()..].trim_start_matches(['\u{fe0f}', ' ']);
            }
            self.chat_text(balloon, line, 16., INK);
        }
        let plate = self
            .c
            .spawn((
                ChildOf(root),
                Node {
                    padding: UiRect::axes(px(12), px(3)),
                    border: UiRect::all(px(2)),
                    ..row()
                },
                UiJuice::still(),
                BackgroundColor(rgb(PAPER)),
                BorderColor::all(rgb(SAND)),
                shade(),
            ))
            .id();
        self.c.spawn((
            ChildOf(plate),
            Node {
                width: px(7),
                height: px(7),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(rgb([PEACH, TEAL, 0xb77dee, GOLD][i])),
        ));
        self.text(plate, &abbreviate(name, 12), 15., INK);
    }
}
fn abbreviate(line: &str, n: usize) -> String {
    let mut s = line.chars().take(n).collect::<String>();
    if line.chars().count() > n {
        s.push('…');
    }
    s
}

#[derive(PartialEq, Eq)]
struct Dock {
    mode: ControlMode,
    secondary: Option<(&'static str, &'static str)>,
    active: bool,
    locked: bool,
    people: Option<usize>,
    unread: bool,
    stats: (u8, u8),
}

#[derive(Default)]
pub struct Cache {
    header: Option<(Style, SceneId)>,
    chat: Option<ChatCache>,
    dock: Option<Dock>,
    message: Option<String>,
    labels: Vec<(String, Option<String>, Option<&'static str>)>,
    category: Option<Category>,
    series: Option<&'static str>,
    catalog_page: Option<usize>,
    build_collapsed: Option<bool>,
    filter_open: Option<bool>,
    catalog_active: Option<bool>,
    grid_cols: Option<usize>,
    build_bar: Option<BuildBarKey>,
    portal_hint: Option<Option<&'static str>>,
}

#[derive(PartialEq, Eq)]
struct BuildBarKey {
    active: bool,
    selection: Option<(Option<usize>, Kind)>,
    collapsed: bool,
}

#[derive(PartialEq, Eq)]
struct ChatCache {
    code: Option<String>,
    latest: Option<u64>,
    people: Option<usize>,
    building: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn render(
    mut c: Commands,
    game: Res<Game>,
    assets: Res<Type>,
    server: Res<AssetServer>,
    inventory: Option<Res<FurnitureCatalog>>,
    hud: Res<Hud>,
    window: Single<&Window, With<PrimaryWindow>>,
    roots: Query<(Entity, &Root)>,
    mut cache: Local<Cache>,
) {
    let header = (game.style, game.scene);
    let people = game
        .snapshot
        .room_connected
        .then_some(game.snapshot.visitors.len() + 1);
    let chat = ChatCache {
        code: game.snapshot.room_code.clone(),
        latest: game.snapshot.room_chat.last().map(|m| m.id),
        people,
        building: game.editor.active,
    };
    let chat_changed = cache.chat.as_ref() != Some(&chat);
    let dock = Dock {
        mode: game.mode,
        secondary: game.actors.first().and_then(|a| a.activity.secondary()),
        active: game.editor.active,
        locked: game.editor.locked,
        people,
        unread: hud.chat.unread,
        stats: (game.snapshot.happiness, game.snapshot.satiety),
    };
    let message = game.message.as_ref().map(|(s, _)| s.as_str());
    let style_changed = cache.header.map(|h| h.0) != Some(game.style);
    let head_changed = cache.header != Some(header);
    let series_filter = if hud.series.is_empty() {
        "all"
    } else {
        hud.series
    };
    let grid_cols = build::grid_cols(window.width());
    // Build mode owns the catalog drawer; toggling the editor must both
    // despawn the drawer (and its ear tab, page text and filter popup) and
    // keep it from being painted while the editor is closed.
    let category_changed = style_changed
        || cache.category != Some(hud.category)
        || cache.series != Some(hud.series)
        || cache.catalog_page != Some(hud.catalog_page)
        || cache.build_collapsed != Some(hud.build_collapsed)
        || cache.filter_open != Some(hud.filter_open)
        || cache.catalog_active != Some(game.editor.active)
        || cache.grid_cols != Some(grid_cols);
    let build_bar = BuildBarKey {
        active: game.editor.active,
        selection: game.editor.selection.map(|(id, t)| (id, t.kind)),
        collapsed: hud.build_collapsed,
    };
    let build_bar_changed = cache.build_bar.as_ref() != Some(&build_bar);
    let portal_hint_changed = cache.portal_hint != Some(hud.portal_hint);
    let dock_changed = cache.dock.as_ref() != Some(&dock) || cache.message.as_deref() != message;
    let labels_changed = !cache
        .labels
        .iter()
        .map(|(name, line, marker)| (name.as_str(), line.as_deref(), *marker))
        .eq(game.actors.iter().map(|a| {
            (
                a.name.as_str(),
                a.speech.visible_tail(34),
                a.activity.marker(),
            )
        }));
    if !chat_changed
        && !head_changed
        && !dock_changed
        && !labels_changed
        && !category_changed
        && !build_bar_changed
        && !portal_hint_changed
    {
        return;
    }
    for (entity, root) in &roots {
        if match root {
            Root::Header => head_changed,
            Root::Dock => dock_changed,
            Root::Labels => labels_changed,
            Root::Chat => chat_changed,
            Root::Catalog => category_changed,
            Root::BuildBar => build_bar_changed,
            Root::PortalHint => portal_hint_changed,
            Root::Menu => style_changed,
        } {
            c.entity(entity).despawn();
        }
    }
    let mut paint = Painter {
        c: &mut c,
        assets: &assets,
        server: &server,
    };
    if style_changed {
        paint.menu(game.style);
    }
    if category_changed {
        if game.editor.active {
            paint.catalog(
                hud.category,
                game.style,
                series_filter,
                hud.catalog_page,
                grid_cols,
                hud.build_collapsed,
                hud.filter_open,
                inventory.as_deref(),
            );
        }
        cache.category = Some(hud.category);
        cache.series = Some(hud.series);
        cache.catalog_page = Some(hud.catalog_page);
        cache.build_collapsed = Some(hud.build_collapsed);
        cache.filter_open = Some(hud.filter_open);
        cache.catalog_active = Some(game.editor.active);
        cache.grid_cols = Some(grid_cols);
    }
    if build_bar_changed {
        if game.editor.active {
            paint.build_bar(&game, inventory.as_deref(), hud.build_collapsed);
        }
        cache.build_bar = Some(build_bar);
    }
    if portal_hint_changed {
        if let Some(line) = hud.portal_hint {
            paint.portal_hint(line);
        }
        cache.portal_hint = Some(hud.portal_hint);
    }
    if chat_changed {
        paint.chat(&game, hud.chat.open);
        cache.chat = Some(chat);
    }
    if head_changed {
        paint.head(&game, cache.header.is_some());
        cache.header = Some(header);
    }
    if dock_changed {
        paint.footer(&game, &dock, cache.dock.as_ref());
        cache.dock = Some(dock);
        cache.message = message.map(str::to_owned);
    }
    if labels_changed {
        cache.labels.clear();
        for (i, a) in game.actors.iter().enumerate() {
            paint.label(i, &a.name, a.speech.visible_tail(34));
            if let Some(icons) = a.activity.marker() {
                paint.markers(i, icons);
            }
            cache.labels.push((
                a.name.clone(),
                a.speech.visible_tail(34).map(str::to_owned),
                a.activity.marker(),
            ));
        }
    }
}

pub fn update_chat(
    window: Single<&Window, With<PrimaryWindow>>,
    hud: Res<Hud>,
    wheel: Res<bevy::input::mouse::AccumulatedMouseScroll>,
    mut drafts: Query<&mut Text, With<Draft>>,
    mut logs: Query<(&ComputedNode, &UiGlobalTransform, &mut ScrollPosition), With<History>>,
    mut last: Local<String>,
) {
    if !window.focused || !hud.chat.open {
        return;
    }
    let line = hud.chat.display();
    for mut draft in &mut drafts {
        if **draft != line {
            **draft = line.clone();
        }
    }
    for (node, transform, mut scroll) in &mut logs {
        let max = (node.content_size().y - node.size().y).max(0.) * node.inverse_scale_factor();
        if node.size().y == 0. {
            continue;
        }
        let mut y = scroll.y.min(max);
        if window
            .physical_cursor_position()
            .is_some_and(|p| node.contains_point(*transform, p))
        {
            let factor = if wheel.unit == bevy::input::mouse::MouseScrollUnit::Line {
                36.
            } else {
                1.
            };
            y = (y - wheel.delta.y * factor).clamp(0., max);
        }
        if *last != line {
            y = max;
            last.clone_from(&line);
        }
        if scroll.y != y {
            scroll.y = y;
        }
    }
}

pub fn project(
    game: Res<Game>,
    scale: Res<UiScale>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    time: Res<Time>,
    mut labels: Query<(&Label, &mut UiTransform)>,
    mut markers: Query<(&Marker, &mut UiTransform), Without<Label>>,
) {
    // Move labels without invalidating text measurement or flex layout.
    for (id, mut transform) in &mut labels {
        let a = &game.actors[id.0];
        let p = a.feet + Vec3::Y * if id.0 == 0 { 1.464 } else { 1.284 };
        if let Ok(position) = camera.0.world_to_viewport(camera.1, p) {
            let pos = (position / scale.0).round();
            transform.set_if_neq(UiTransform::from_xy(px(pos.x), px(pos.y)));
        }
    }
    for (marker, mut transform) in &mut markers {
        let a = &game.actors[marker.0];
        if let Ok(p) = camera
            .0
            .world_to_viewport(camera.1, a.feet + Vec3::Y * 1.04)
        {
            let phase = time.elapsed_secs() * 2.6 + marker.1 as f32 * 2.5;
            let pos = p / scale.0
                + vec2(
                    49. + phase.sin() * 12. + marker.1 as f32 * 25.,
                    -12. + phase.cos() * 15.,
                );
            transform.set_if_neq(UiTransform::from_xy(px(pos.x.round()), px(pos.y.round())));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_catalog_tabs_do_not_claim_input() {
        let hud = Hud::default();
        let mut game = Game::default();
        let tabs = UiJuice::new(Cue::Catalog, true);
        assert!(!tabs.interactive(&hud, &game));

        game.editor.active = true;
        assert!(tabs.interactive(&hud, &game));
    }

    #[test]
    fn catalog_toggle_flips_the_collapsed_drawer_state() {
        let mut hud = Hud::default();
        let mut game = Game::default();
        let mut rig = Rig::default();
        assert!(!hud.build_collapsed);
        Action::CatalogToggle.apply(&mut game, &mut rig, &mut hud, None);
        assert!(hud.build_collapsed);
        Action::CatalogToggle.apply(&mut game, &mut rig, &mut hud, None);
        assert!(!hud.build_collapsed);
    }

    #[test]
    fn filter_popup_toggles_and_closes_after_choosing_a_style() {
        let mut hud = Hud::default();
        let mut game = Game::default();
        let mut rig = Rig::default();
        assert!(!hud.filter_open);
        Action::FilterToggle.apply(&mut game, &mut rig, &mut hud, None);
        assert!(hud.filter_open);
        assert!(Action::FilterToggle.selected(&game, &hud));
        Action::Series("sweet_bakery").apply(&mut game, &mut rig, &mut hud, None);
        assert!(!hud.filter_open);
        assert_eq!(hud.series, "sweet_bakery");
        assert_eq!(hud.catalog_page, 0);
        assert!(Action::Series("sweet_bakery").selected(&game, &hud));
        Action::FilterToggle.apply(&mut game, &mut rig, &mut hud, None);
        assert!(hud.filter_open);
        Action::Series("all").apply(&mut game, &mut rig, &mut hud, None);
        assert!(!hud.filter_open);
        assert_eq!(hud.series, "");
        assert!(Action::Series("all").selected(&game, &hud));
        Action::FilterToggle.apply(&mut game, &mut rig, &mut hud, None);
        Action::CatalogToggle.apply(&mut game, &mut rig, &mut hud, None);
        assert!(hud.build_collapsed);
        assert!(!hud.filter_open);
    }

    #[test]
    fn menu_is_exclusive_and_selects_values_without_cycling_or_resetting_them() {
        let mut game = Game::default();
        game.sync(Snapshot::default());
        let mut hud = Hud::default();
        let mut rig = Rig::default();
        Action::Chat.apply(&mut game, &mut rig, &mut hud, None);
        assert!(hud.chat.open);
        Action::Menu.apply(&mut game, &mut rig, &mut hud, None);
        assert!(hud.menu && !hud.chat.open);
        for choice in [
            Action::Scene(SceneId::Riverside),
            Action::Style(Style::Warm),
            Action::Mood(Mood::Sunset),
            Action::Breeze(false),
        ] {
            choice.apply(&mut game, &mut rig, &mut hud, None);
            let revision = game.revision;
            choice.apply(&mut game, &mut rig, &mut hud, None);
            assert!(choice.selected(&game, &hud));
            assert_eq!(revision, game.revision);
        }
        let selection = Some((None, item(Kind::Rug, 2, 3, 0)));
        game.editor.selection = selection;
        let category = Action::Category(Category::Soft);
        category.apply(&mut game, &mut rig, &mut hud, None);
        assert!(category.selected(&game, &hud));
        assert_eq!(game.editor.selection, selection);
        Action::Menu.apply(&mut game, &mut rig, &mut hud, None);
        assert!(!hud.menu);
        assert_eq!(
            (game.scene, game.style, game.mood, game.breeze),
            (SceneId::Riverside, Style::Warm, Mood::Sunset, false)
        );
    }

    #[test]
    fn entering_and_exiting_build_mode_spawns_then_fully_removes_catalog_chrome() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(AssetPlugin::default())
            .init_asset::<Image>()
            .init_asset::<Font>();
        let mut fonts = Assets::<Font>::default();
        let font = fonts.add(Font::from_bytes(Vec::new()));
        let mut images = Assets::<Image>::default();
        let icons = images.add(Image::default());
        app.insert_resource(fonts);
        app.insert_resource(images);
        app.insert_resource(Type {
            font: FontSource::Handle(font.clone()),
            chat_font: FontSource::Handle(font),
            icons,
        });
        app.insert_resource(
            FurnitureCatalog::from_json(include_str!("../../assets/furniture/catalog.json"))
                .expect("bundled furniture catalog must remain loadable"),
        );
        let mut game = Game::default();
        game.sync(Snapshot::default());
        app.insert_resource(game);
        app.insert_resource(Hud::default());
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        app.add_systems(Update, (render, reset_filter));
        app.update();

        let count = |app: &mut App, root: Root| {
            let mut state = app.world_mut().query::<&Root>();
            state.iter(app.world()).filter(|r| **r == root).count()
        };
        let series_buttons = |app: &mut App| {
            let mut state = app.world_mut().query::<&Button>();
            state
                .iter(app.world())
                .filter(|b| matches!(b.action, Action::Series("classic")))
                .count()
        };
        // Normal play: no catalog chrome at all.
        assert_eq!(count(&mut app, Root::Catalog), 0);
        assert_eq!(count(&mut app, Root::BuildBar), 0);
        assert_eq!(series_buttons(&mut app), 0);

        // Enter build mode and open the filter popup: the drawer, the ear
        // tab, the popup series choices and the top build bar all exist.
        app.world_mut().resource_mut::<Game>().edit(Edit::Toggle);
        app.world_mut().resource_mut::<Hud>().filter_open = true;
        app.update();
        assert_eq!(count(&mut app, Root::Catalog), 1);
        assert_eq!(count(&mut app, Root::BuildBar), 1);
        assert_eq!(series_buttons(&mut app), 1);

        // Exit build mode: every catalog and build bar entity is gone and
        // the filter popup is reset so it cannot leak into the next entry.
        app.world_mut().resource_mut::<Game>().edit(Edit::Toggle);
        app.update();
        assert_eq!(count(&mut app, Root::Catalog), 0);
        assert_eq!(count(&mut app, Root::BuildBar), 0);
        assert_eq!(series_buttons(&mut app), 0);
        assert!(!app.world().resource::<Hud>().filter_open);

        // Re-entering paints a fresh drawer instead of resurrecting old UI.
        app.world_mut().resource_mut::<Game>().edit(Edit::Toggle);
        app.update();
        assert_eq!(count(&mut app, Root::Catalog), 1);
        assert_eq!(count(&mut app, Root::BuildBar), 1);
    }

    #[test]
    fn classic_series_selects_and_pages_independently_of_the_pack_filter() {
        let mut hud = Hud::default();
        let mut game = Game::default();
        let mut rig = Rig::default();
        Action::Series("classic").apply(&mut game, &mut rig, &mut hud, None);
        assert_eq!(hud.series, "classic");
        assert!(Action::Series("classic").selected(&game, &hud));
        assert!(!Action::Series("all").selected(&game, &hud));
        Action::Series("cozy_home").apply(&mut game, &mut rig, &mut hud, None);
        assert!(!Action::Series("classic").selected(&game, &hud));
        assert_eq!(hud.catalog_page, 0);
    }
}
