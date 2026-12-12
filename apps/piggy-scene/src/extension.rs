//! The 3D window owns room layouts only. Player state comes from GPUI's
//! private socket, or a local fixture in standalone mode.
mod effects;
mod environment;
mod furniture;
mod hud;
mod layout;
mod model;
mod play;
mod skins;
mod surface;

use bevy::{
    camera::ScalingMode,
    post_process::bloom::Bloom,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
use layout::*;
use piggy_core::extension_ipc::{Message, Peer, Role, Snapshot, VisitorSnapshot};
use std::{
    collections::HashMap,
    io,
    os::{fd::AsFd, unix::net::UnixStream},
    path::PathBuf,
    time::Instant,
};

#[derive(Clone, Copy, Debug, Hash, Default, PartialEq, Eq)]
enum Mood {
    #[default]
    Day,
    Sunset,
    Night,
}

#[derive(Resource)]
struct Connection(Peer);

#[derive(Resource, Default)]
struct Session {
    captures: Option<PathBuf>,
    demo: bool,
}

#[derive(Resource)]
struct Game {
    snapshot: Snapshot,
    scene: SceneId,
    mood: Mood,
    style: Style,
    layouts: Layouts,
    editor: Editor,
    grid: Grid,
    revision: u64,
    effects: HashMap<usize, effects::PropState>,
    actors: Vec<play::Actor>,
    message: Option<(String, f32)>,
    ripple: Option<(Vec3, f32)>,
    ready: bool,
    invalid_file: bool,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            snapshot: default(),
            scene: default(),
            mood: default(),
            style: default(),
            layouts: default(),
            editor: default(),
            grid: Grid::new(preset(SceneId::Loft, Style::Aero)),
            revision: 0,
            effects: default(),
            actors: vec![],
            message: None,
            ripple: None,
            ready: false,
            invalid_file: false,
        }
    }
}
const LOCK: &str = "有小伙伴在串门，送客后再装修哦～";

impl Game {
    fn items(&self) -> &[Item] {
        self.layouts
            .get(&self.scene)
            .map_or_else(|| preset(self.scene, self.style), Vec::as_slice)
    }
    fn set_style(&mut self, style: Style) {
        if self.style != style {
            self.style = style;
            if self.layouts.contains_key(&self.scene) {
                self.revision += 1;
            } else {
                self.switch(self.scene);
            }
        }
    }
    fn hint(&mut self, msg: impl Into<String>) {
        self.message = Some((msg.into(), 3.6));
    }
    fn sync(&mut self, s: Snapshot) {
        let reload = !self.ready || self.snapshot.save_dir != s.save_dir;
        let was_active = self.editor.active;
        self.editor.sync(&s);
        if !self.editor.locked && self.message.as_ref().is_some_and(|(line, _)| line == LOCK) {
            self.message = None;
        }
        if was_active && self.editor.locked {
            self.hint(LOCK);
            self.revision += 1;
        }
        self.snapshot = s;
        if reload {
            self.ready = true;
            self.invalid_file = false;
            self.layouts = match self.snapshot.save_dir.as_deref().map(|p| load(p.as_ref())) {
                Some(Ok(data)) => data,
                Some(Err(err)) => {
                    self.invalid_file = true;
                    warn!("Cannot read room_layout.json: {err}");
                    self.hint("布局读取失败，已保留原文件");
                    default()
                }
                None => default(),
            };
            self.switch(self.scene);
        }
        self.sync_actors();
    }
    fn switch(&mut self, scene: SceneId) {
        self.editor.close();
        self.effects.clear();
        self.scene = scene;
        self.grid = Grid::new(self.items());
        self.actors.clear();
        self.ripple = None;
        self.sync_actors();
        self.revision += 1;
    }
    fn allowed(&self, id: Option<usize>, t: Item) -> bool {
        self.ready
            && self.editor.active
            && !self.editor.locked
            && t.fits(self.items(), id)
            && (t.kind == Kind::Rug || !self.actors.iter().any(|a| t.contains(tile(a.pos))))
    }
    fn commit(&mut self, items: Vec<Item>) {
        if !self.ready || !self.editor.active || self.editor.locked || !valid(&items) {
            return;
        }
        let mut next = self.layouts.clone();
        if items == preset(self.scene, self.style) {
            next.remove(&self.scene);
        } else {
            next.insert(self.scene, items);
        }
        if self.invalid_file {
            self.hint("原布局文件损坏，已暂停写入");
            return;
        }
        if let Some(root) = &self.snapshot.save_dir {
            if let Err(err) = save(root.as_ref(), &next) {
                warn!("Cannot write layout: {err}");
                self.hint("保存失败，家具仍在原位");
                return;
            }
        } else {
            self.hint("未指定存档目录，本次摆放仅在窗口内有效");
        }
        self.layouts = next;
        self.grid = Grid::new(self.items());
        self.editor.selection = None;
        self.effects.clear();
        for actor in &mut self.actors {
            actor.reset(&self.grid);
        }
        self.revision += 1;
    }
}
fn visit(s: &mut Snapshot) {
    s.has_visitors = true;
    s.visitors = [
        ("薄荷", "mint", "这里好舒服呀"),
        ("星星", "wizard", "一起看星星！"),
        ("小麦", "chef", "饼干烤好啦～"),
    ]
    .into_iter()
    .map(|(name, skin, line)| VisitorSnapshot {
        player_id: skin.into(),
        name: name.into(),
        skin: skin.into(),
        action: "idle".into(),
        bubble: Some(line.into()),
    })
    .collect();
}
fn receive(
    mut link: ResMut<Connection>,
    session: Res<Session>,
    mut game: ResMut<Game>,
    mut exit: MessageWriter<AppExit>,
) {
    match link.0.poll(Instant::now()) {
        Ok(messages) => {
            for msg in messages {
                match msg {
                    Message::Snapshot(mut s) => {
                        if session.demo {
                            visit(&mut s)
                        }
                        game.sync(s);
                    }
                    Message::Shutdown => {
                        exit.write(AppExit::Success);
                        break;
                    }
                    _ => {}
                }
            }
        }
        Err(e) => {
            if e.kind() != io::ErrorKind::UnexpectedEof {
                warn!("3D IPC: {e}");
            }
            exit.write(AppExit::Success);
        }
    }
}

pub(crate) fn run() -> io::Result<()> {
    let args: Vec<_> = std::env::args_os().collect();
    let extension = args.iter().any(|s| s == "--extension");
    let mut app = App::new();
    let mut game = Game::default();
    let mut session = Session {
        demo: args.iter().any(|s| s == "--demo-visitors"),
        ..default()
    };
    if extension {
        let stream = UnixStream::from(io::stdin().as_fd().try_clone_to_owned()?);
        stream.peer_addr()?;
        let mut peer = Peer::new(stream, Role::Extension, Instant::now())?;
        peer.poll(Instant::now())?;
        app.insert_resource(Connection(peer))
            .add_systems(PreUpdate, receive);
    } else {
        if let Some(i) = args.iter().position(|s| s == "--screenshot-dir") {
            let path = PathBuf::from(
                args.get(i + 1)
                    .ok_or_else(|| io::Error::other("missing screenshot directory"))?,
            );
            std::fs::create_dir_all(&path)?;
            session.captures = Some(path);
            app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_secs_f64(1. / 24.),
            ))
            .add_systems(PreUpdate, capture);
        }
        let mut snap = Snapshot {
            name: "团子".into(),
            skin: "default".into(),
            happiness: 96,
            satiety: 82,
            ..default()
        };
        if session.captures.is_none() {
            snap.save_dir = super::save_root().and_then(|p| p.into_os_string().into_string().ok());
            if session.demo {
                visit(&mut snap);
            }
        }
        game.sync(snap);
    }
    let resolution = if session.captures.is_some() {
        (1680, 1080)
    } else {
        (1152, 756)
    };
    let exit = app
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "小猪的 3D 小屋".into(),
                        name: Some("piggy-3d".into()),
                        resolution: resolution.into(),
                        ..default()
                    }),
                    ..default()
                })
                .disable::<super::AudioPlugin>()
                .disable::<super::GilrsPlugin>()
                .disable::<super::AnimationPlugin>(),
        )
        .insert_resource(session)
        .insert_resource(game)
        .init_resource::<model::Library>()
        .init_resource::<play::Rig>()
        .add_systems(Startup, (camera, hud::setup))
        .add_systems(
            Update,
            (
                hud::buttons,
                play::controls,
                lighting,
                play::picking,
                play::walk,
                model::rebuild,
                model::preview,
                model::shimmer,
                effects::animate,
                play::cast,
                play::animate,
                hud::render,
            )
                .chain(),
        )
        .add_systems(PostUpdate, hud::project.after(TransformSystems::Propagate))
        .run();
    if exit.is_error() {
        Err(io::Error::other("3D world exited with an error"))
    } else {
        Ok(())
    }
}

fn lighting(
    game: Res<Game>,
    mut camera: Single<(
        &mut bevy::core_pipeline::tonemapping::Tonemapping,
        &mut bevy::render::view::ColorGrading,
        &mut bevy::light::EnvironmentMapLight,
        &mut Bloom,
    )>,
    mut last: Local<Option<(Style, Mood)>>,
) {
    use bevy::core_pipeline::tonemapping::Tonemapping;
    if *last == Some((game.style, game.mood)) {
        return;
    }
    *last = Some((game.style, game.mood));
    let aero = game.style == Style::Aero;
    *camera.0 = if aero {
        Tonemapping::TonyMcMapface
    } else {
        Tonemapping::Linear
    };
    camera.1.global.exposure = if aero { 0.39 } else { 0. };
    camera.1.global.post_saturation = if aero { 1.27 } else { 1. };
    camera.2.intensity = if aero {
        match game.mood {
            Mood::Day => 428.,
            Mood::Sunset => 265.,
            Mood::Night => 104.,
        }
    } else {
        0.
    };
    camera.3.intensity = if aero { 0.086 } else { 0.105 };
}
fn camera(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    use surface::rgb;
    commands.spawn((
        Camera3d::default(),
        Msaa::Sample4,
        bevy::render::view::ColorGrading::default(),
        bevy::light::EnvironmentMapLight::hemispherical_gradient(
            &mut images,
            rgb(0xe0faff),
            rgb(0x97ceef),
            rgb(0x354b73),
        ),
        bevy::core_pipeline::tonemapping::Tonemapping::TonyMcMapface,
        bevy::pbr::ScreenSpaceTransmission::default(),
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: 12.,
                min_height: 9.6,
            },
            ..OrthographicProjection::default_3d()
        }),
        Bloom {
            intensity: 0.075,
            ..Bloom::NATURAL
        },
        Transform::from_xyz(8., 10., 14.).looking_at(Vec3::Y, Vec3::Y),
    ));
}

fn capture(
    time: Res<Time>,
    mut commands: Commands,
    mut game: ResMut<Game>,
    session: Res<Session>,
    mut frame: Local<u32>,
    mut exit: MessageWriter<AppExit>,
) {
    const FILES: [&str; 8] = [
        "01-aero-loft-day",
        "02-aero-loft-night",
        "03-aero-garden",
        "04-aero-riverside",
        "05-sims-interaction",
        "06-aero-build-mode",
        "07-aero-visitors-locked",
        "08-warm-style-toggle",
    ];
    *frame += 1;
    if *frame < 80 {
        return;
    }
    let stage = (*frame - 80) / 22;
    let phase = (*frame - 80) % 22;
    if stage as usize == FILES.len() {
        exit.write(AppExit::Success);
        return;
    }
    if phase == 0 {
        match stage {
            1 => {
                game.mood = Mood::Night;
                game.revision += 1;
            }
            2 => {
                game.mood = Mood::Day;
                game.switch(SceneId::Garden);
            }
            3 => game.switch(SceneId::Riverside),
            4 => {
                game.switch(SceneId::Loft);
                let sofa = game
                    .items()
                    .iter()
                    .position(|t| t.kind == Kind::Sofa)
                    .unwrap();
                game.go(IVec2::ZERO, Some(sofa));
            }
            5 => {
                game.edit(play::Edit::Toggle);
                game.edit(play::Edit::New(Kind::Aquarium));
                game.editor.selection = Some((None, item(Kind::Aquarium, 8, 10, 0)));
            }
            6 => {
                let mut s = game.snapshot.clone();
                visit(&mut s);
                game.sync(s);
            }
            7 => {
                let mut s = game.snapshot.clone();
                s.has_visitors = false;
                s.visitors.clear();
                game.sync(s);
                game.set_style(Style::Warm);
            }
            _ => {}
        }
    }
    if phase == 15 {
        if stage == 4
            && !matches!(game.actors[0].activity, play::PigActivity::Sitting {started,..} if time.elapsed_secs()-started>0.75)
        {
            *frame -= 1;
            return;
        }
        let path = session
            .captures
            .as_ref()
            .unwrap()
            .join(format!("{}.png", FILES[stage as usize]));
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
}
