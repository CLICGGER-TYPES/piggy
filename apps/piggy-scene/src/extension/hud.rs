//! Screen-space controls and projected labels. Hit testing uses the same
//! computed UI geometry as rendering, including the monitor's scale factor.
use super::{
    play::{Edit, Rig},
    surface::rgb,
    *,
};
use bevy::{
    image::{CompressedImageFormats, ImageSampler, ImageType},
    text::{FontSize, FontSource},
    window::PrimaryWindow,
};
use std::collections::HashMap;

const CREAM: u32 = 0xfffbef;
const INK: u32 = 0x354a48;
const TEAL: u32 = 0x207866;
const ACTIVE: u32 = 0x226759;
const PAPER: u32 = 0xfff9ea;
const DISABLED: u32 = 0xd4d8ce;
const ICONS: &str = "🏡🌿🏖☀🌇🌙🛋🛏☕💻📚💡🪴🧶⛱🌷🪑🏮🌵⛲🍰🍊🎣🔒🗑💤🌱🌊👋💗❤🍎🎁✨📷☁";

#[derive(Resource)]
pub struct Type {
    font: FontSource,
    icons: HashMap<char, Handle<Image>>,
}

pub fn setup(mut c: Commands, mut fonts: ResMut<Assets<Font>>, mut images: ResMut<Assets<Image>>) {
    let font = fonts.add(Font::from_bytes(
        include_bytes!("../../assets/NotoSansSC-subset.ttf").to_vec(),
    ));
    let face = ttf_parser::Face::parse(include_bytes!("../../assets/WorldEmoji.ttf"), 0).unwrap();
    let icons = ICONS
        .chars()
        .filter_map(|ch| {
            let glyph = face.glyph_raster_image(face.glyph_index(ch)?, 128)?;
            let image = Image::from_buffer(
                glyph.data,
                ImageType::Extension("png"),
                CompressedImageFormats::NONE,
                true,
                ImageSampler::linear(),
                default(),
            )
            .ok()?;
            Some((ch, images.add(image)))
        })
        .collect();
    c.insert_resource(Type {
        font: FontSource::list([
            FontSource::Handle(font),
            FontSource::families(
                "'Noto Sans CJK SC', 'Microsoft YaHei', 'Noto Color Emoji', sans-serif",
            ),
        ]),
        icons,
    });
}

#[derive(Component, Clone, Copy, Eq, PartialEq)]
pub enum Action {
    Scene(SceneId),
    Mood(Mood),
    Home,
    Build(Edit),
    Panel,
}
#[derive(Component)]
pub struct Button {
    action: Action,
    base: u32,
}
#[derive(Component)]
pub struct Root;
#[derive(Component)]
pub struct Label(usize);

pub fn buttons(
    window: Single<&Window, With<PrimaryWindow>>,
    mut scale: ResMut<UiScale>,
    mut rig: ResMut<Rig>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut game: ResMut<Game>,
    mut query: Query<(
        &Button,
        &ComputedNode,
        &UiGlobalTransform,
        &mut BackgroundColor,
    )>,
) {
    let factor = (window.width() / 1330.)
        .min(window.height() / 798.)
        .clamp(0.45, 1.42);
    if scale.0 != factor {
        scale.0 = factor;
    }
    rig.over_ui = false;
    let mut target = None;
    for (button, node, transform, mut color) in &mut query {
        let hit = window
            .physical_cursor_position()
            .is_some_and(|p| node.contains_point(*transform, p));
        let base = button.base;
        let mut tint = rgb(base);
        if hit {
            rig.over_ui = true;
            if button.action != Action::Panel {
                target = Some(button.action);
                if base != DISABLED {
                    tint = rgb(if matches!(base, TEAL | ACTIVE) {
                        0x308c77
                    } else {
                        0xffe7b0
                    });
                }
            }
        }
        if color.0 != tint {
            color.0 = tint;
        }
    }
    let Some(action) = target else { return };
    if action == Action::Build(Edit::Toggle) && game.editor.locked {
        game.hint(LOCK);
    }
    if mouse.just_pressed(MouseButton::Left) {
        match action {
            Action::Scene(scene) => {
                if scene != game.scene {
                    game.switch(scene);
                    rig.reset();
                }
            }
            Action::Mood(mood) => {
                game.mood = mood;
                game.revision += 1;
            }
            Action::Home => rig.reset(),
            Action::Build(edit) => game.edit(edit),
            Action::Panel => {}
        }
    }
}
fn shade() -> BoxShadow {
    BoxShadow::new(rgb(0x372d28).with_alpha(0.179), px(0), px(4), px(0), px(13))
}
fn row() -> Node {
    Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        column_gap: px(6),
        border_radius: BorderRadius::MAX,
        ..default()
    }
}
fn strip(top: bool, right: bool) -> Node {
    let mut n = Node {
        position_type: PositionType::Absolute,
        padding: UiRect::all(px(6)),
        column_gap: px(3),
        ..row()
    };
    if top {
        n.top = px(25)
    } else {
        n.bottom = px(25)
    }
    if right {
        n.right = px(26)
    } else {
        n.left = px(26)
    }
    n
}
fn center(bottom: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: percent(50),
        bottom: px(bottom),
        padding: UiRect::axes(px(16), px(9)),
        ..row()
    }
}
fn middle() -> UiTransform {
    UiTransform::from_xy(percent(-50), px(0))
}

struct Painter<'a, 'w, 's> {
    c: &'a mut Commands<'w, 's>,
    assets: &'a Type,
}
impl Painter<'_, '_, '_> {
    fn panel(&mut self, node: Node, base: u32) -> Entity {
        self.c
            .spawn((
                Root,
                node,
                BackgroundColor(rgb(base)),
                Button {
                    action: Action::Panel,
                    base,
                },
                GlobalZIndex(5),
                shade(),
            ))
            .id()
    }
    fn icon(&mut self, parent: Entity, key: &str, size: f32) {
        if let Some(image) = key.chars().next().and_then(|ch| self.assets.icons.get(&ch)) {
            self.c.spawn((
                ChildOf(parent),
                ImageNode::new(image.clone()),
                Node {
                    width: px(size * 1.06),
                    height: px(size),
                    ..default()
                },
            ));
        }
    }
    fn text(&mut self, parent: Entity, line: &str, size: f32, color: u32) {
        self.c.spawn((
            ChildOf(parent),
            Text::new(line),
            TextFont {
                font: self.assets.font.clone(),
                font_size: FontSize::Px(size),
                ..default()
            },
            TextColor(rgb(color)),
        ));
    }
    fn button(&mut self, parent: Entity, action: Action, base: u32, icon: &str, label: &str) {
        let catalog = matches!(action, Action::Build(Edit::New(_)));
        let node = if catalog {
            Node {
                width: px(82),
                height: px(75),
                border_radius: BorderRadius::all(px(15)),
                flex_direction: FlexDirection::Column,
                row_gap: px(3),
                ..row()
            }
        } else {
            Node {
                height: px(42),
                padding: UiRect::axes(px(15), px(3)),
                ..row()
            }
        };
        let e = self
            .c
            .spawn((
                ChildOf(parent),
                node,
                Button { action, base },
                BackgroundColor(rgb(base)),
            ))
            .id();
        self.icon(e, icon, if catalog { 31. } else { 23. });
        self.text(
            e,
            label,
            if catalog { 15. } else { 17. },
            if matches!(base, TEAL | ACTIVE) {
                CREAM
            } else {
                INK
            },
        );
    }
    fn head(&mut self, game: &Game) {
        let scenes = self.panel(strip(true, false), CREAM);
        for s in &SCENES {
            self.button(
                scenes,
                Action::Scene(s.id),
                if s.id == game.scene { TEAL } else { CREAM },
                s.icon,
                s.title,
            );
        }
        let moods = self.panel(strip(true, true), CREAM);
        for (kind, icon, label) in [
            (Mood::Day, "☀", "白天"),
            (Mood::Sunset, "🌇", "黄昏"),
            (Mood::Night, "🌙", "夜晚"),
        ] {
            self.button(
                moods,
                Action::Mood(kind),
                if game.mood == kind { ACTIVE } else { CREAM },
                icon,
                label,
            );
        }
    }
    fn footer(&mut self, game: &Game) {
        let locked = game.editor.locked;
        let (icon, text, tint) = if locked {
            ("🔒", "来客锁定", DISABLED)
        } else if game.editor.active {
            ("🛋", "完成装修", TEAL)
        } else {
            ("🛋", "装修模式", TEAL)
        };
        let mut controls = strip(false, true);
        if game.editor.active {
            controls.bottom = px(124);
        }
        let e = self.panel(controls, CREAM);
        self.button(e, Action::Home, CREAM, "📷", "重置视角");
        self.button(e, Action::Build(Edit::Toggle), tint, icon, text);
        if game.editor.active {
            let cmd = self.panel(
                Node {
                    bottom: px(124),
                    ..strip(false, false)
                },
                CREAM,
            );
            self.button(cmd, Action::Build(Edit::Rotate), CREAM, "", "↻ 旋转");
            self.button(cmd, Action::Build(Edit::Stash), CREAM, "🗑", "收起");
            self.button(cmd, Action::Build(Edit::Reset), CREAM, "", "↺ 恢复默认");
            let catalog = self.panel(
                Node {
                    column_gap: px(5),
                    border_radius: BorderRadius::all(px(23)),
                    padding: UiRect::all(px(8)),
                    ..center(19.)
                },
                PAPER,
            );
            self.c.entity(catalog).insert(middle());
            for k in CATALOG {
                let (name, icon, _, _) = k.info();
                let active = game.editor.selection.is_some_and(|(_, t)| t.kind == k);
                self.button(
                    catalog,
                    Action::Build(Edit::New(k)),
                    if active { TEAL } else { 0xf3e9d5 },
                    icon,
                    name,
                );
            }
        } else {
            let stats = self.panel(
                Node {
                    height: px(52),
                    column_gap: px(8),
                    padding: UiRect::axes(px(18), px(8)),
                    ..strip(false, false)
                },
                CREAM,
            );
            let s = &game.snapshot;
            self.icon(stats, "💗", 22.);
            self.text(stats, &format!("心情  {}%", s.happiness), 17., INK);
            self.c.spawn((
                ChildOf(stats),
                Node {
                    width: px(1),
                    height: px(17),
                    margin: UiRect::horizontal(px(6)),
                    ..default()
                },
                BackgroundColor(rgb(0xd9d5c2)),
            ));
            self.icon(stats, "🍎", 21.);
            self.text(stats, &format!("饱食  {}%", s.satiety), 17., INK);
        }
        let hint = if let Some((msg, _)) = &game.message {
            msg.as_str()
        } else if game.editor.active {
            if game.editor.selection.is_some() {
                "左键放置    R 旋转    Esc 取消"
            } else {
                "选择新家具，或点选房间内的家具移动"
            }
        } else {
            "点击移动或互动    ·    右键环绕    ·    滚轮缩放    ·    中键平移"
        };
        let bottom = if game.editor.active { 131. } else { 32. };
        let e = self
            .c
            .spawn((
                Root,
                center(bottom),
                middle(),
                GlobalZIndex(6),
                BackgroundColor(rgb(0x203f40).with_alpha(0.82)),
            ))
            .id();
        self.text(
            e,
            hint,
            if game.message.is_some() { 17. } else { 15. },
            CREAM,
        );
    }
    fn label(&mut self, i: usize, name: &str, bubble: Option<&str>) {
        let root = self
            .c
            .spawn((
                Root,
                Label(i),
                GlobalZIndex(2),
                Node {
                    position_type: PositionType::Absolute,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(9),
                    max_width: px(265),
                    ..default()
                },
                UiTransform::from_xy(percent(-50), percent(-100)),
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
                        border_radius: BorderRadius::all(px(17)),
                        ..row()
                    },
                    BackgroundColor(rgb(CREAM)),
                    shade(),
                ))
                .id();
            self.c.spawn((
                ChildOf(balloon),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(-4),
                    width: px(11),
                    height: px(11),
                    ..default()
                },
                UiTransform::from_rotation(Rot2::radians(std::f32::consts::FRAC_PI_4)),
                BackgroundColor(rgb(CREAM)),
            ));
            let mut line = bubble;
            if let Some(ch) = line.chars().next()
                && self.assets.icons.contains_key(&ch)
            {
                self.icon(balloon, &ch.to_string(), 21.);
                line = line[ch.len_utf8()..].trim_start_matches(['\u{fe0f}', ' ']);
            }
            self.text(balloon, &abbreviate(line, 34), 16., INK);
        }
        let plate = self
            .c
            .spawn((
                ChildOf(root),
                Node {
                    padding: UiRect::axes(px(13), px(4)),
                    ..row()
                },
                BackgroundColor(rgb(if i == 0 { 0x1b6257 } else { 0x4b465c }).with_alpha(0.945)),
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
            BackgroundColor(rgb([0xffcf67, 0x8cefd0, 0xcdabff, 0xffad85][i])),
        ));
        self.text(plate, &abbreviate(name, 12), 15., 0xffffff);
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
pub struct Key {
    scene: SceneId,
    mood: Mood,
    active: bool,
    locked: bool,
    kind: Option<Kind>,
    hint: Option<String>,
    labels: Vec<(String, Option<String>)>,
    stats: (u8, u8),
}
pub fn render(
    mut c: Commands,
    game: Res<Game>,
    assets: Res<Type>,
    roots: Query<Entity, With<Root>>,
    mut last: Local<Option<Key>>,
) {
    let key = Key {
        scene: game.scene,
        mood: game.mood,
        active: game.editor.active,
        locked: game.editor.locked,
        kind: game.editor.selection.map(|(_, t)| t.kind),
        hint: game.message.as_ref().map(|(msg, _)| msg.clone()),
        labels: game
            .actors
            .iter()
            .map(|a| (a.name.clone(), a.bubble().map(String::from)))
            .collect(),
        stats: (game.snapshot.happiness, game.snapshot.satiety),
    };
    if last.as_ref() == Some(&key) {
        return;
    }
    for e in &roots {
        c.entity(e).despawn();
    }
    let mut paint = Painter {
        c: &mut c,
        assets: &assets,
    };
    paint.head(&game);
    paint.footer(&game);
    for (i, (name, bubble)) in key.labels.iter().enumerate() {
        paint.label(i, name, bubble.as_deref());
    }
    *last = Some(key);
}

pub fn project(
    game: Res<Game>,
    scale: Res<UiScale>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut labels: Query<(&Label, &mut Node)>,
) {
    for (id, mut node) in &mut labels {
        let a = &game.actors[id.0];
        let p = a.pos + Vec3::Y * if id.0 == 0 { 1.388 } else { 1.284 };
        if let Ok(position) = camera.0.world_to_viewport(camera.1, p) {
            let pos = (position / scale.0).round();
            node.left = px(pos.x);
            node.top = px(pos.y);
        }
    }
}
