//! The island HUD has one palette for both worlds. Header, dock and labels
//! are retained independently. Only an actual content change replaces a tree.
use super::{
    play::{ControlMode, Edit, Rig},
    surface::rgb,
    *,
};
use bevy::{
    image::{CompressedImageFormats, ImageSampler, ImageType},
    text::{FontSize, FontSource},
    window::PrimaryWindow,
};

const CREAM: u32 = 0xfaf7f0;
const PAPER: u32 = 0xfffdf8;
const SAND: u32 = 0xe5d2b7;
const INK: u32 = 0x5a4632;
const MUTED: u32 = 0x8c7762;
const TEAL: u32 = 0x1ab5a3;
const MINT: u32 = 0xe6f9f6;
const PEACH: u32 = 0xff8b7b;
const GOLD: u32 = 0xf5c451;
const DISABLED: u32 = 0xf0ece2;

// These are lookup keys shared with scene definitions and dialogue, never
// platform glyphs. The atlas contains eight 72px naive-icons per row.
const ICONS: &str =
    "🏡🌿🏖💧☀🌇🌙🐷📷💗🍎🛋✅🔒↻🗑↺🐠🌐🫧🛏☕🖥📚💡🪴🧶⛱🌷🪑🏮›⇄💤🎵🍹✨💻🌊🌱🌵☁🍰🍊🎣👋🎁❤";

#[derive(Resource)]
pub struct Type {
    font: FontSource,
    icons: Handle<Image>,
}

pub fn setup(mut c: Commands, mut fonts: ResMut<Assets<Font>>, mut images: ResMut<Assets<Image>>) {
    let latin = fonts.add(Font::from_bytes(
        include_bytes!("../../assets/Nunito-ExtraBold.ttf").to_vec(),
    ));
    let chinese = fonts.add(Font::from_bytes(
        include_bytes!("../../assets/NotoSansSC-subset.ttf").to_vec(),
    ));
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
            FontSource::Handle(latin),
            FontSource::Handle(chinese),
            FontSource::families(
                "'Noto Sans CJK SC', 'Microsoft YaHei', 'Noto Color Emoji', sans-serif",
            ),
        ]),
        icons: images.add(atlas),
    });
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Action {
    Scene,
    Mood,
    Style,
    Mode,
    Stand,
    Home,
    Build(Edit),
    Panel,
}
#[derive(Component)]
pub struct Button {
    action: Action,
    base: u32,
    lift: f32,
}
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Root {
    Header,
    Dock,
    Labels,
}
#[derive(Component)]
pub struct Label(usize);
#[derive(Component)]
pub struct Marker(usize, usize);

impl Action {
    fn apply(self, game: &mut Game, rig: &mut Rig) {
        match self {
            Self::Scene => {
                game.switch(match game.scene {
                    SceneId::Loft => SceneId::Garden,
                    SceneId::Garden => SceneId::Riverside,
                    SceneId::Riverside => SceneId::Loft,
                });
                rig.reset();
            }
            Self::Mood => {
                game.mood = match game.mood {
                    Mood::Day => Mood::Sunset,
                    Mood::Sunset => Mood::Night,
                    Mood::Night => Mood::Day,
                };
                game.revision += 1;
            }
            Self::Style => game.set_style(match game.style {
                Style::Aero => Style::Warm,
                Style::Warm => Style::Aero,
            }),
            Self::Mode => game.toggle_mode(),
            Self::Stand => game.actors[0].stand(),
            Self::Home => rig.reset(),
            Self::Build(edit) => game.edit(edit),
            Self::Panel => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn buttons(
    window: Single<&Window, With<PrimaryWindow>>,
    mut scale: ResMut<UiScale>,
    mut rig: ResMut<Rig>,
    mouse: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    mut game: ResMut<Game>,
    mut pressed: Local<Option<Action>>,
    mut query: Query<(
        &mut Button,
        &ComputedNode,
        &UiGlobalTransform,
        &mut UiTransform,
        &mut BackgroundColor,
        &mut BoxShadow,
    )>,
) {
    let factor = (window.width() / 1300.)
        .min(window.height() / 790.)
        .clamp(0.35, 1.45);
    if scale.0 != factor {
        scale.0 = factor;
    }
    let cursor = window.physical_cursor_position();
    let mut target = None;
    let mut over = false;
    for (mut button, node, global, mut transform, mut color, mut shadow) in &mut query {
        let hit = cursor.is_some_and(|p| node.contains_point(*global, p));
        over |= hit;
        if button.action == Action::Panel || button.base == DISABLED {
            continue;
        }
        if hit {
            target = Some(button.action);
        }
        let down = hit && mouse.pressed(MouseButton::Left);
        let primary = button.base == TEAL;
        let tint = match (primary, down, hit) {
            (true, true, _) => 0x11a89b,
            (true, _, true) => 0x32c8b5,
            (_, true, _) => 0xf5dfb4,
            (_, _, true) => 0xfff1c8,
            _ => button.base,
        };
        color.set_if_neq(BackgroundColor(rgb(tint)));
        let lift =
            (button.lift + (if hit { 1. } else { -1. }) * time.delta_secs() / 0.15).clamp(0., 1.);
        if lift != button.lift {
            button.lift = lift;
        }
        let y = if down {
            2.
        } else {
            -2. * lift * lift * (3. - 2. * lift)
        };
        transform.set_if_neq(UiTransform::from_xy(px(0), px(y)));
        if primary && shadow.0[0].y_offset != px(4. - y) {
            shadow.0[0].y_offset = px(4. - y);
        }
    }
    rig.over_ui = over;
    if mouse.just_pressed(MouseButton::Left) {
        *pressed = target;
    }
    if mouse.just_released(MouseButton::Left)
        && let Some(action) = pressed.take()
        && Some(action) == target
    {
        action.apply(&mut game, &mut rig);
    }
}

fn shade() -> BoxShadow {
    BoxShadow::new(rgb(0x3d3428).with_alpha(0.16), px(0), px(3), px(0), px(6))
}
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
                    lift: 0.,
                },
                shade(),
            ))
            .id()
    }
    fn icon(&mut self, parent: Entity, key: &str, size: f32) {
        let Some(index) = key
            .chars()
            .next()
            .and_then(|key| ICONS.chars().position(|c| c == key))
        else {
            return;
        };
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
        let primary = base == TEAL;
        let border = match base {
            MINT => TEAL,
            TEAL => 0x11a89b,
            DISABLED => 0xd8c3a5,
            _ => SAND,
        };
        let node = if catalog {
            Node {
                width: px(76),
                height: px(77),
                border_radius: BorderRadius::all(px(17)),
                flex_direction: FlexDirection::Column,
                row_gap: px(2),
                ..row()
            }
        } else {
            Node {
                height: px(50),
                padding: UiRect::horizontal(px(16)),
                ..row()
            }
        };
        let shadow = if primary {
            BoxShadow::new(rgb(0x0b8e82), px(0), px(4), px(0), px(0))
        } else if catalog {
            BoxShadow::default()
        } else {
            shade()
        };
        let e = self
            .c
            .spawn((
                ChildOf(parent),
                Node {
                    border: UiRect::all(px(if catalog && base == MINT { 3 } else { 2 })),
                    ..node
                },
                Button {
                    action,
                    base,
                    lift: 0.,
                },
                BackgroundColor(rgb(base)),
                BorderColor::all(rgb(border)),
                shadow,
            ))
            .id();
        self.icon(e, icon, if catalog { 37. } else { 28. });
        self.text(
            e,
            label,
            if catalog { 15. } else { 18. },
            if primary {
                PAPER
            } else if base == DISABLED {
                MUTED
            } else {
                INK
            },
        );
        match action {
            Action::Scene | Action::Mood => self.icon(e, "›", 18.),
            Action::Style => self.icon(e, "⇄", 21.),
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
                    ))
                    .id();
                self.text(key, "Tab", 15., INK);
            }
            _ => {}
        }
    }
    fn head(&mut self, game: &Game) {
        let scene = game.scene.definition();
        let left = self.strip(Root::Header, AlignSelf::Start, 0.);
        self.button(
            left,
            Action::Scene,
            PAPER,
            scene.icon,
            if game.style == Style::Aero {
                scene.aero_title
            } else {
                scene.title
            },
        );
        let center = self.strip(Root::Header, AlignSelf::Center, 0.);
        let (icon, label) = match game.style {
            Style::Aero => ("💧", "Aero 场景"),
            Style::Warm => ("🌿", "暖木场景"),
        };
        self.button(center, Action::Style, PAPER, icon, label);
        let right = self.strip(Root::Header, AlignSelf::End, 0.);
        let (icon, label) = match game.mood {
            Mood::Day => ("☀", "白天"),
            Mood::Sunset => ("🌇", "黄昏"),
            Mood::Night => ("🌙", "夜晚"),
        };
        self.button(right, Action::Mood, PAPER, icon, label);
    }
    fn footer(&mut self, game: &Game) {
        let building = game.editor.active;
        let bottom = if building { 130. } else { 24. };
        let right = self.strip(Root::Dock, AlignSelf::End, bottom);
        self.button(right, Action::Home, PAPER, "📷", "重置");
        let (icon, label, fill) = if game.editor.locked {
            ("🔒", "锁定", DISABLED)
        } else if building {
            ("✅", "完成", TEAL)
        } else {
            ("🛋", "装修", TEAL)
        };
        self.button(right, Action::Build(Edit::Toggle), fill, icon, label);
        let left = self.strip(Root::Dock, AlignSelf::Start, bottom);
        if building {
            self.button(left, Action::Build(Edit::Rotate), PAPER, "↻", "旋转");
            self.button(left, Action::Build(Edit::Stash), PAPER, "🗑", "收起");
            self.button(left, Action::Build(Edit::Reset), PAPER, "↺", "重置布局");
            let drawer = self.strip(Root::Dock, AlignSelf::Center, 18.);
            let catalog = self.panel(
                drawer,
                Node {
                    column_gap: px(6),
                    border_radius: BorderRadius::all(px(24)),
                    padding: UiRect::all(px(10)),
                    ..row()
                },
                CREAM,
            );
            for kind in CATALOG {
                let (label, icon, _, _) = kind.info();
                let selected = game.editor.selection.is_some_and(|(_, t)| t.kind == kind);
                self.button(
                    catalog,
                    Action::Build(Edit::New(kind)),
                    if selected { MINT } else { PAPER },
                    icon,
                    label,
                );
            }
        } else {
            let stats = self.panel(
                left,
                Node {
                    height: px(50),
                    padding: UiRect::horizontal(px(15)),
                    ..row()
                },
                PAPER,
            );
            self.icon(stats, "💗", 25.);
            self.text(stats, &format!("{}%", game.snapshot.happiness), 19., INK);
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
            self.text(stats, &format!("{}%", game.snapshot.satiety), 19., INK);
            let (icon, label) = match game.mode {
                ControlMode::Pig => ("🐷", "控猪"),
                ControlMode::Camera => ("📷", "镜头"),
            };
            self.button(left, Action::Mode, MINT, icon, label);
        }
        if let Some((icon, label)) = game.actors.first().and_then(|a| a.activity.secondary()) {
            let center = self.strip(Root::Dock, AlignSelf::Center, bottom);
            self.button(center, Action::Stand, PAPER, icon, label);
            return;
        }
        let hint = if let Some((msg, _)) = &game.message {
            msg.as_str()
        } else if game.editor.locked {
            LOCK
        } else if building {
            if game.editor.selection.is_some() {
                "左键放置    R 旋转    Esc 取消"
            } else {
                "选择新家具，或点选房间内的家具移动"
            }
        } else {
            match game.mode {
                ControlMode::Pig => "WASD 走动   ·   点击互动   ·   右键环绕   ·   滚轮缩放",
                ControlMode::Camera => "WASD 平移   ·   点击移动小猪   ·   右键环绕   ·   滚轮缩放",
            }
        };
        let center = self.strip(Root::Dock, AlignSelf::Center, bottom + 5.);
        let chip = self.panel(
            center,
            Node {
                height: px(40),
                padding: UiRect::horizontal(px(16)),
                ..row()
            },
            CREAM,
        );
        if hint == LOCK {
            self.icon(chip, "🔒", 23.);
        }
        self.text(
            chip,
            hint,
            15.,
            if game.message.is_some() || game.editor.locked {
                INK
            } else {
                MUTED
            },
        );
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
            self.text(balloon, &abbreviate(line, 34), 16., INK);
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
    kind: Option<Kind>,
    stats: (u8, u8),
}

#[derive(Default)]
pub struct Cache {
    header: Option<(Style, SceneId, Mood)>,
    dock: Option<Dock>,
    message: Option<String>,
    labels: Vec<(String, Option<String>, Option<&'static str>)>,
}

pub fn render(
    mut c: Commands,
    game: Res<Game>,
    assets: Res<Type>,
    roots: Query<(Entity, &Root)>,
    mut cache: Local<Cache>,
) {
    let header = (game.style, game.scene, game.mood);
    let dock = Dock {
        mode: game.mode,
        secondary: game.actors.first().and_then(|a| a.activity.secondary()),
        active: game.editor.active,
        locked: game.editor.locked,
        kind: game.editor.selection.map(|(_, t)| t.kind),
        stats: (game.snapshot.happiness, game.snapshot.satiety),
    };
    let message = game.message.as_ref().map(|(s, _)| s.as_str());
    let head_changed = cache.header != Some(header);
    let dock_changed = cache.dock.as_ref() != Some(&dock) || cache.message.as_deref() != message;
    let labels_changed = !cache
        .labels
        .iter()
        .map(|(name, line, marker)| (name.as_str(), line.as_deref(), *marker))
        .eq(game
            .actors
            .iter()
            .map(|a| (a.name.as_str(), a.bubble(), a.activity.marker())));
    if !head_changed && !dock_changed && !labels_changed {
        return;
    }
    for (entity, root) in &roots {
        if match root {
            Root::Header => head_changed,
            Root::Dock => dock_changed,
            Root::Labels => labels_changed,
        } {
            c.entity(entity).despawn();
        }
    }
    let mut paint = Painter {
        c: &mut c,
        assets: &assets,
    };
    if head_changed {
        paint.head(&game);
        cache.header = Some(header);
    }
    if dock_changed {
        paint.footer(&game);
        cache.dock = Some(dock);
        cache.message = message.map(str::to_owned);
    }
    if labels_changed {
        cache.labels.clear();
        for (i, a) in game.actors.iter().enumerate() {
            paint.label(i, &a.name, a.bubble());
            if let Some(icons) = a.activity.marker() {
                paint.markers(i, icons);
            }
            cache.labels.push((
                a.name.clone(),
                a.bubble().map(str::to_owned),
                a.activity.marker(),
            ));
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
