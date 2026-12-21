//! The 3D window owns room layouts only. Player state comes from GPUI's
//! private socket, or a local fixture in standalone mode.
mod bench;
mod catalog;
mod chat;
mod effects;
mod environment;
mod furniture;
mod glb;
mod house;
mod hud;
mod interactions;
mod juice;
mod layout;
mod model;
mod play;
mod portals;
mod skins;
mod surface;
mod transit;

use bevy::{
    asset::AssetPlugin,
    camera::ScalingMode,
    prelude::*,
    render::{
        RenderPlugin,
        renderer::RenderAdapterInfo,
        settings::{PowerPreference, RenderCreation, WgpuSettings},
        view::screenshot::{Screenshot, save_to_disk},
    },
    window::PresentMode,
};
pub use interactions::Interaction;
use layout::*;
use piggy_core::extension_ipc::{Message, Peer, Role, Snapshot, VisitorSnapshot};
use std::{collections::HashMap, io, path::PathBuf, time::Instant};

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
    home_rooms: bool,
    home_room_matrix: bool,
    dream_rooms: bool,
    sims_hud_qa: bool,
    demo: bool,
}

#[derive(Resource)]
struct Game {
    snapshot: Snapshot,
    scene: SceneId,
    mood: Mood,
    breeze: bool,
    style: Style,
    layouts: Layouts,
    editor: Editor,
    mode: play::ControlMode,
    grid: Grid,
    revision: u64,
    effects: HashMap<usize, effects::PropState>,
    actors: Vec<play::Actor>,
    message: Option<(String, f32)>,
    ripple: Option<(Vec3, f32)>,
    ready: bool,
    invalid_file: bool,
    transit: Option<transit::Travel>,
    portal_guard: Option<(SceneId, f32)>,
}

impl Default for Game {
    fn default() -> Self {
        let scene = SceneId::default();
        let style = Style::default();
        Self {
            snapshot: default(),
            scene,
            mood: default(),
            breeze: true,
            style,
            layouts: default(),
            editor: default(),
            mode: default(),
            grid: Grid::in_scene(scene, preset(scene, style)),
            revision: 0,
            effects: default(),
            actors: vec![],
            message: None,
            ripple: None,
            ready: false,
            invalid_file: false,
            transit: None,
            portal_guard: None,
        }
    }
}
const LOCK: &str = "有小伙伴在串门，送客后再装修哦～";

fn resolve_asset_dir_from(
    piggy_asset_dir: Option<&str>,
    bevy_asset_root: Option<&str>,
    exe_dir: Option<&std::path::Path>,
    manifest_dir: &str,
) -> String {
    if let Some(dir) = piggy_asset_dir.filter(|dir| !dir.is_empty()) {
        return dir.to_owned();
    }
    if let Some(root) = bevy_asset_root.filter(|root| !root.is_empty()) {
        let root_path = std::path::Path::new(root);
        let nested = root_path.join("assets");
        if nested.is_dir() {
            return nested.to_string_lossy().into_owned();
        }
        return root.to_owned();
    }
    if let Some(dir) = exe_dir {
        for candidate in [dir.join("assets"), dir.join("libexec").join("assets")] {
            if candidate.is_dir() {
                return candidate.to_string_lossy().into_owned();
            }
        }
    }
    let manifest_assets = std::path::Path::new(manifest_dir).join("assets");
    if manifest_assets.is_dir() {
        return manifest_assets.to_string_lossy().into_owned();
    }
    "assets".to_owned()
}

fn resolve_asset_dir() -> String {
    let piggy_asset_dir = std::env::var("PIGGY_ASSET_DIR").ok();
    let bevy_asset_root = std::env::var("BEVY_ASSET_ROOT").ok();
    let exe_path = std::env::current_exe().ok();
    let exe_dir = exe_path.as_deref().and_then(std::path::Path::parent);
    resolve_asset_dir_from(
        piggy_asset_dir.as_deref(),
        bevy_asset_root.as_deref(),
        exe_dir,
        env!("CARGO_MANIFEST_DIR"),
    )
}

fn load_furniture_catalog(mut catalog: ResMut<catalog::FurnitureCatalog>) {
    let json = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/furniture/catalog.json"
    ));
    if let Ok(loaded) = catalog::FurnitureCatalog::from_json(json) {
        *catalog = loaded;
    }
}

/// Drop retired catalog IDs from saved layouts and refresh layout metadata.
fn sanitize_layouts(layouts: &mut Layouts, catalog: &catalog::FurnitureCatalog) -> bool {
    let mut changed = false;
    for items in layouts.values_mut() {
        let before = items.len();
        items.retain(|item| {
            item.kind
                .glb_id()
                .is_none_or(|id| catalog.items().iter().any(|entry| entry.id.as_str() == id))
        });
        changed |= items.len() != before;
        for item in items.iter_mut() {
            let Some(id) = item.kind.glb_id() else {
                continue;
            };
            let Some(entry) = catalog.items().iter().find(|entry| entry.id.as_str() == id) else {
                continue;
            };
            if let Some(kind) = catalog.kind(entry)
                && item.kind != kind
            {
                item.kind = kind;
                changed = true;
            }
        }
    }
    changed
}

fn hydrate_furniture_layouts(catalog: Res<catalog::FurnitureCatalog>, mut game: ResMut<Game>) {
    let changed = sanitize_layouts(&mut game.layouts, &catalog);
    if changed {
        game.grid = Grid::in_scene(game.scene, game.items());
        game.revision += 1;
    }
}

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
        self.stop_shower_for_room_change();
        self.editor.close();
        self.effects.clear();
        self.scene = scene;
        self.transit = None;
        self.portal_guard = None;
        self.grid = Grid::in_scene(self.scene, self.items());
        self.actors.clear();
        self.ripple = None;
        self.sync_actors();
        self.revision += 1;
    }
    fn allowed(&self, id: Option<usize>, t: Item) -> bool {
        self.ready
            && self.editor.active
            && !self.editor.locked
            && t.fits_in(self.scene, self.items(), id)
            && (t.surface != Surface::Floor
                || t.kind.is_rug()
                || !self.actors.iter().any(|a| t.contains(tile(a.pos))))
    }
    fn commit(&mut self, items: Vec<Item>) {
        self.commit_keeping(items, false);
    }
    fn commit_keeping(&mut self, items: Vec<Item>, keep_selection: bool) {
        if !self.ready || !self.editor.active || self.editor.locked || !valid_in(self.scene, &items)
        {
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
        self.grid = Grid::in_scene(self.scene, self.items());
        if !keep_selection {
            self.editor.selection = None;
        }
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
    bench::configure(&mut app, &args)?;
    let mut game = Game::default();
    if let Some(i) = args.iter().position(|s| s == "--style") {
        let value = args
            .get(i + 1)
            .ok_or_else(|| io::Error::other("missing style"))?;
        game.set_style(serde_json::from_value(
            value.to_string_lossy().as_ref().into(),
        )?);
    }
    let mut session = Session {
        demo: args.iter().any(|s| s == "--demo-visitors"),
        sims_hud_qa: std::env::var_os("PIGGY_SIMS_HUD_QA").is_some(),
        ..default()
    };
    if extension {
        #[cfg(unix)]
        let stream = {
            use std::os::{fd::AsFd, unix::net::UnixStream};
            let stream = UnixStream::from(io::stdin().as_fd().try_clone_to_owned()?);
            stream.peer_addr()?;
            stream
        };
        #[cfg(windows)]
        let stream = {
            let required = |name| {
                std::env::var(name).map_err(|_| io::Error::other("missing scene credentials"))
            };
            piggy_core::extension_ipc::loopback::connect(
                &required("PIGGY_3D_IPC_ADDR")?,
                &required("PIGGY_3D_IPC_TOKEN")?,
            )?
        };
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
            session.home_room_matrix = args.iter().any(|s| s == "--home-room-matrix");
            session.dream_rooms = args.iter().any(|s| s == "--dream-rooms");
            session.home_rooms = session.dream_rooms
                || session.home_room_matrix
                || args.iter().any(|s| s == "--home-rooms");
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
        snap.save_dir = super::save_root().and_then(|p| p.into_os_string().into_string().ok());
        if session.captures.is_none() && session.demo {
            visit(&mut snap);
        }
        game.sync(snap);
    }
    // Standalone QA and launchers can request the decoration surface at
    // startup. The dock button remains the normal interaction path.
    if std::env::var_os("PIGGY_OPEN_DECOR_HUD").is_some() && !game.editor.locked {
        game.editor.toggle();
    }
    let resolution = if session.captures.is_some() {
        (1680, 1080)
    } else {
        (1152, 756)
    };
    let scripted = session.captures.is_some()
        || args
            .iter()
            .any(|a| a == "--bench" || a == "--bench-seconds");
    let exit = app
        .insert_resource(frame_policy(scripted))
        .init_resource::<hud::Hud>()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    // Prefer packaged sibling `assets` (e.g. `libexec/assets`) on
                    // end-user installs, while still resolving crate assets in dev
                    // builds launched from `target/debug` or another cwd.
                    file_path: resolve_asset_dir(),
                    ..default()
                })
                .set(RenderPlugin {
                    render_creation: RenderCreation::Automatic(Box::new(WgpuSettings {
                        power_preference: if piggy_core::gpu::integrated_requested() {
                            PowerPreference::LowPower
                        } else {
                            PowerPreference::HighPerformance
                        },
                        ..default()
                    })),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "出猪屋".into(),
                        name: Some("piggy-3d".into()),
                        #[cfg(windows)]
                        window_level: super::platform::ScenePlatform::detect().window_level(),
                        #[cfg(unix)]
                        window_level: bevy::window::WindowLevel::Normal,
                        // Start at native DPI. The selected adapter sets the budget before rendering.
                        resolution: bevy::window::WindowResolution::new(resolution.0, resolution.1),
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
        .init_resource::<catalog::FurnitureCatalog>()
        .init_resource::<play::Rig>()
        .add_systems(
            Startup,
            (
                load_furniture_catalog,
                camera,
                hud::setup,
                hydrate_furniture_layouts,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                chat::input,
                hud::buttons,
                hud::catalog_wheel,
                play::controls,
                hud::reset_filter,
                lighting,
                play::picking,
                play::walk,
                transit::overlay,
                play::speech,
                hydrate_furniture_layouts,
                model::rebuild,
                (
                    glb::attach,
                    glb::cleanup_pending,
                    glb::materials,
                    glb::ghost_tint,
                )
                    .chain(),
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                model::pad,
                model::preview,
                model::shimmer,
                effects::animate,
                model::walls,
                (play::cast, play::blink).chain(),
                play::animate,
                hud::render,
                hud::update_chat,
                juice::animate,
            )
                .chain(),
        )
        .add_systems(PostUpdate, hud::project.after(TransformSystems::Propagate))
        .run();
    if exit.is_error() {
        Err(io::Error::other("出猪屋异常退出"))
    } else {
        Ok(())
    }
}

fn frame_policy(scripted: bool) -> bevy::winit::WinitSettings {
    use bevy::winit::{UpdateMode, WinitSettings};
    use std::time::Duration;
    if scripted {
        WinitSettings::continuous()
    } else {
        WinitSettings {
            focused_mode: UpdateMode::Continuous,
            unfocused_mode: UpdateMode::reactive_low_power(Duration::from_millis(250)),
        }
    }
}

fn lighting(
    game: Res<Game>,
    mut camera: Single<(
        &mut bevy::core_pipeline::tonemapping::Tonemapping,
        &mut bevy::render::view::ColorGrading,
    )>,
    mut last: Local<Option<Style>>,
) {
    use bevy::core_pipeline::tonemapping::Tonemapping;
    if *last == Some(game.style) {
        return;
    }
    *last = Some(game.style);
    let aero = game.style == Style::Aero;
    *camera.0 = if aero {
        Tonemapping::TonyMcMapface
    } else {
        Tonemapping::Linear
    };
    camera.1.global.exposure = if aero { 0.18 } else { 0. };
    camera.1.global.post_saturation = if aero { 0.94 } else { 1. };
}

#[derive(Debug, PartialEq, Eq)]
struct Quality {
    shadow_size: usize,
    native_scale: bool,
    msaa: Msaa,
    filtering: bevy::light::ShadowFilteringMethod,
}

impl Quality {
    fn present_mode(&self, wayland_vulkan: bool, setting: Option<&str>) -> PresentMode {
        match setting {
            Some("fifo") => PresentMode::Fifo,
            Some("mailbox") => PresentMode::Mailbox,
            // On discrete Vulkan/Wayland, replace queued frames instead of
            // blocking on a full FIFO. Keep the battery-friendly cap elsewhere.
            _ if wayland_vulkan && self.native_scale => PresentMode::Mailbox,
            _ => PresentMode::Fifo,
        }
    }

    fn for_adapter(kind: wgpu_types::DeviceType) -> Self {
        use bevy::light::ShadowFilteringMethod;
        use wgpu_types::DeviceType;
        if kind == DeviceType::DiscreteGpu {
            Self {
                shadow_size: 2048,
                native_scale: true,
                msaa: Msaa::Sample4,
                filtering: ShadowFilteringMethod::Gaussian,
            }
        } else {
            Self {
                // WARP and virtual adapters have a much smaller raster budget.
                shadow_size: match kind {
                    DeviceType::Cpu | DeviceType::VirtualGpu => 512,
                    _ => 1024,
                },
                native_scale: false,
                msaa: Msaa::Off,
                filtering: ShadowFilteringMethod::Hardware2x2,
            }
        }
    }
}

fn camera(
    mut commands: Commands,
    adapter: Res<RenderAdapterInfo>,
    mut window: Single<&mut Window>,
    mut shadows: ResMut<bevy::light::DirectionalLightShadowMap>,
) {
    let quality = Quality::for_adapter(adapter.device_type);
    if !quality.native_scale {
        // winit can already have sized the window using the monitor DPI.
        // Preserve the intended logical dimensions at one physical pixel per unit.
        let (width, height) = (window.width(), window.height());
        window.resolution.set_scale_factor_override(Some(1.));
        window.resolution.set(width, height);
    }
    window.present_mode = quality.present_mode(
        adapter.backend == wgpu_types::Backend::Vulkan
            && std::env::var_os("WAYLAND_DISPLAY").is_some(),
        std::env::var("PIGGY_PRESENT").ok().as_deref(),
    );
    shadows.size = quality.shadow_size;
    info!(
        "3D quality: {:?}, shadows={}, msaa={:?}, scale={}, present={:?}",
        adapter.device_type,
        shadows.size,
        quality.msaa,
        window.scale_factor(),
        window.present_mode
    );
    commands.spawn((
        Camera3d::default(),
        quality.msaa,
        bevy::camera::Hdr,
        bevy::core_pipeline::prepass::DepthPrepass,
        quality.filtering,
        bevy::render::view::ColorGrading::default(),
        bevy::core_pipeline::tonemapping::Tonemapping::TonyMcMapface,
        bevy::render::view::DebandDither::Disabled,
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: 12.,
                min_height: 9.6,
            },
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_xyz(8., 10., 14.).looking_at(Vec3::Y, Vec3::Y),
    ));
}

#[allow(clippy::too_many_arguments)]
fn capture(
    time: Res<Time>,
    mut commands: Commands,
    mut game: ResMut<Game>,
    gameplay_catalog: Res<catalog::FurnitureCatalog>,
    mut hud_state: ResMut<hud::Hud>,
    mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>,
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
    if session.sims_hud_qa {
        *frame += 1;
        let tick = *frame;
        let shots = session.captures.as_ref().unwrap();
        // A bare Xvnc server has no window manager to grant focus; keep the
        // build preview alive so the scripted QA frames match real play.
        if let Ok(mut window) = windows.single_mut() {
            window.focused = true;
        }
        if tick == 1 {
            game.set_style(Style::Warm);
            game.mood = Mood::Day;
            if !game.editor.active {
                game.edit(play::Edit::Toggle);
            }
            hud_state.category = Category::All;
            hud_state.series = "";
            hud_state.catalog_page = 0;
            hud_state.build_collapsed = false;
            hud_state.filter_open = false;
            game.editor.selection = None;
            game.revision += 1;
        } else if tick == 90 {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(shots.join("sims_v2_01_leftright.png")));
        } else if tick == 100 {
            hud_state.filter_open = true;
        } else if tick == 135 {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(shots.join("sims_v2_02_filter_open.png")));
        } else if tick == 145 {
            hud_state.filter_open = false;
            let kind = gameplay_catalog
                .items()
                .iter()
                .find(|entry| entry.id.as_str() == "cozy_home_couch")
                .and_then(|entry| gameplay_catalog.kind(entry))
                .unwrap_or(Kind::Sofa);
            game.edit(play::Edit::New(kind));
            let mut best: Option<(i32, Item)> = None;
            for rotation in [1u8, 0, 3, 2] {
                for x in -4..22 {
                    for z in -4..20 {
                        let candidate = item(kind, x, z, rotation);
                        if game.allowed(None, candidate) {
                            let distance = (x - 9).abs() + (z - 8).abs();
                            if best.as_ref().is_none_or(|(old, _)| distance < *old) {
                                best = Some((distance, candidate));
                            }
                        }
                    }
                }
                if best.is_some() {
                    break;
                }
            }
            if let Some((_, placed)) = best {
                game.editor.selection = Some((None, placed));
            }
        } else if tick == 200 {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(shots.join("sims_v2_03_placing.png")));
        } else if tick == 210 {
            game.edit(play::Edit::Cancel);
            hud_state.toggle_catalog();
        } else if tick == 260 {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(shots.join("sims_v2_04_collapsed.png")));
        } else if tick == 270 {
            exit.write(AppExit::Success);
        }
        return;
    }
    *frame += 1;
    // --screenshot-dir DIR --home-rooms uses the real room renderer and HUD
    // without loading an existing player's room_layout.json.
    if session.home_rooms {
        const ROOMS: [(SceneId, Style, &str); 8] = [
            (SceneId::Loft, Style::Aero, "room-aero-loft-game"),
            (SceneId::ParlorOne, Style::Aero, "room-aero-parlor-one-game"),
            (SceneId::ParlorTwo, Style::Aero, "room-aero-parlor-two-game"),
            (
                SceneId::ParlorThree,
                Style::Aero,
                "room-aero-parlor-three-game",
            ),
            (SceneId::Upstairs, Style::Aero, "room-aero-upstairs-game"),
            (SceneId::Basement, Style::Aero, "room-aero-basement-game"),
            (SceneId::Porch, Style::Aero, "room-aero-porch-game"),
            (SceneId::Loft, Style::Warm, "room-warm-loft-game"),
        ];
        const MATRIX: [(SceneId, Style, &str); 12] = [
            (SceneId::Loft, Style::Warm, "wood_main_hall"),
            (SceneId::ParlorTwo, Style::Warm, "wood_kitchen"),
            (SceneId::ParlorOne, Style::Warm, "wood_bathroom"),
            (SceneId::Upstairs, Style::Warm, "wood_bedroom"),
            (SceneId::ParlorThree, Style::Warm, "wood_study"),
            (SceneId::Basement, Style::Warm, "wood_basement"),
            (SceneId::Loft, Style::Aero, "aero_main_hall"),
            (SceneId::ParlorTwo, Style::Aero, "aero_kitchen"),
            (SceneId::ParlorOne, Style::Aero, "aero_bathroom"),
            (SceneId::Upstairs, Style::Aero, "aero_bedroom"),
            (SceneId::ParlorThree, Style::Aero, "aero_study"),
            (SceneId::Basement, Style::Aero, "aero_basement"),
        ];
        const DREAM_ROOMS: [(SceneId, Style, &str); 9] = [
            (SceneId::Loft, Style::Warm, "wood_main_hall"),
            (SceneId::Basement, Style::Warm, "wood_basement"),
            (SceneId::Loft, Style::Aero, "dream_main_hall"),
            (SceneId::ParlorTwo, Style::Aero, "dream_kitchen"),
            (SceneId::ParlorOne, Style::Aero, "dream_bathroom"),
            (SceneId::Upstairs, Style::Aero, "dream_bedroom"),
            (SceneId::ParlorThree, Style::Aero, "dream_study"),
            (SceneId::Basement, Style::Aero, "dream_basement"),
            (SceneId::Porch, Style::Aero, "dream_porch"),
        ];
        let Some(tick) = frame.checked_sub(90) else {
            return;
        };
        let index = (tick / 16) as usize;
        let rooms: &[(SceneId, Style, &str)] = if session.dream_rooms {
            &DREAM_ROOMS
        } else if session.home_room_matrix {
            &MATRIX
        } else {
            &ROOMS
        };
        let Some(&(scene, style, name)) = rooms.get(index) else {
            exit.write(AppExit::Success);
            return;
        };
        match tick % 16 {
            // The first verification shot must show the untouched startup state.
            0 if !session.dream_rooms || index != 0 => {
                game.switch(scene);
                game.set_style(style);
            }
            10 => {
                let path = session
                    .captures
                    .as_ref()
                    .unwrap()
                    .join(format!("{name}.png"));
                commands
                    .spawn(Screenshot::primary_window())
                    .observe(save_to_disk(path));
            }
            _ => {}
        }
        return;
    }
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
            0 => game.set_style(Style::Aero),
            1 => {
                game.mood = Mood::Night;
                game.revision += 1;
            }
            2 => {
                game.mood = Mood::Day;
                game.switch(SceneId::Garden);
            }
            3 => {
                game.switch(SceneId::Riverside);
                game.mode = play::ControlMode::Camera;
            }
            4 => {
                game.mode = play::ControlMode::Pig;
                game.switch(SceneId::Loft);
                let sofa = game
                    .items()
                    .iter()
                    .position(|t| t.kind == Kind::Sofa)
                    .unwrap();
                game.go(IVec2::ZERO, Some(sofa), time.elapsed_secs());
            }
            5 => {
                game.switch(SceneId::Loft);
                game.edit(play::Edit::Toggle);
                game.edit(play::Edit::New(Kind::Aquarium));
                game.editor.selection = Some((None, item(Kind::Aquarium, 5, 3, 0)));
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

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu_types::DeviceType;

    #[test]
    fn startup_matches_the_warm_loft_including_navigation() {
        let game = Game::default();
        assert_eq!(Style::default(), Style::Warm);
        assert_eq!(
            (game.style, game.scene, game.mood),
            (Style::Warm, SceneId::Loft, Mood::Day)
        );
        let items = preset(SceneId::Loft, Style::Warm);
        assert_eq!(game.items(), items);
        let grid = Grid::in_scene(SceneId::Loft, items);
        for x in GRID_MIN_X..GRID_MIN_X + WIDTH {
            for z in GRID_MIN_Z..GRID_MIN_Z + DEPTH {
                let tile = ivec2(x, z);
                assert_eq!(game.grid.open(tile), grid.open(tile));
            }
        }
    }

    #[test]
    fn legacy_style_and_globe_names_survive_the_theme_change() {
        for value in ["aero", "Aero", "dream"] {
            assert_eq!(
                serde_json::from_value::<Style>(value.into()).unwrap(),
                Style::Aero
            );
        }
        for value in ["aero_globe", "AeroGlobe"] {
            let kind: Kind = serde_json::from_value(value.into()).unwrap();
            assert_eq!(kind, Kind::AeroGlobe);
            assert_eq!(serde_json::to_value(kind).unwrap(), "aero_globe");
        }
    }

    #[test]
    fn background_only_throttles_interactive_windows() {
        use bevy::winit::UpdateMode;
        let play = frame_policy(false);
        assert_eq!(play.focused_mode, UpdateMode::Continuous);
        assert_eq!(
            play.unfocused_mode,
            UpdateMode::reactive_low_power(std::time::Duration::from_millis(250))
        );
        assert_eq!(frame_policy(true).unfocused_mode, UpdateMode::Continuous);
    }

    #[test]
    fn integrated_and_unknown_adapters_keep_the_light_budget() {
        let light = Quality::for_adapter(DeviceType::IntegratedGpu);
        assert_eq!(light.shadow_size, 1024);
        assert!(!light.native_scale);
        assert_eq!(light.msaa, Msaa::Off);
        assert_eq!(light.present_mode(true, None), PresentMode::Fifo);
        assert_eq!(Quality::for_adapter(DeviceType::Other), light);
    }

    #[test]
    fn software_and_virtual_adapters_minimize_shadow_work_at_one_to_one_scale() {
        for kind in [DeviceType::Cpu, DeviceType::VirtualGpu] {
            let quality = Quality::for_adapter(kind);
            assert_eq!(quality.shadow_size, 512);
            assert!(!quality.native_scale);
            assert_eq!(quality.msaa, Msaa::Off);
            assert_eq!(
                quality.filtering,
                bevy::light::ShadowFilteringMethod::Hardware2x2
            );
            assert_eq!(quality.present_mode(true, None), PresentMode::Fifo);
        }
    }

    #[test]
    fn packaged_sibling_assets_override_compile_time_manifest_dir() {
        let temp =
            std::env::temp_dir().join(format!("piggy-scene-assets-test-{}", std::process::id()));
        let sibling_assets = temp.join("assets");
        let _ = std::fs::remove_dir_all(&temp);
        std::fs::create_dir_all(&sibling_assets).unwrap();

        let resolved = resolve_asset_dir_from(
            None,
            None,
            Some(&temp),
            "/nonexistent/github/runner/apps/piggy-scene",
        );
        assert_eq!(resolved, sibling_assets.to_string_lossy());

        let _ = std::fs::remove_dir_all(&temp);
    }

    #[test]
    fn discrete_quality_and_wayland_presentation_follow_the_actual_adapter() {
        let high = Quality::for_adapter(DeviceType::DiscreteGpu);
        assert_eq!(high.shadow_size, 2048);
        assert!(high.native_scale);
        assert_eq!(high.msaa, Msaa::Sample4);
        assert_eq!(high.present_mode(true, None), PresentMode::Mailbox);
        assert_eq!(high.present_mode(false, None), PresentMode::Fifo);
        assert_eq!(high.present_mode(true, Some("fifo")), PresentMode::Fifo);
    }
}
