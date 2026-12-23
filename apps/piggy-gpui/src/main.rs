// GPUI entry point shared with the legacy panel launcher.
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, TryRecvError};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

mod app;
mod autostart;
mod desktop;
mod desktop_pet;
mod desktop_placement;
mod desktop_shape;
mod desktop_visuals;
#[cfg(target_os = "linux")]
mod desktop_x11;
#[cfg(target_os = "linux")]
use desktop_x11::PetX11 as NativeWindow;
#[cfg(target_os = "windows")]
mod desktop_win;
#[cfg(target_os = "windows")]
use desktop_win::NativeWindow;
mod dev;
mod notify;
mod pages;
mod runtime_3d;
mod sound;
#[cfg(windows)]
mod startup;
mod tray;
mod update_helpers;
mod work_events_server;

use chrono::{Datelike, Local, TimeZone};
use gpui::{
    AnyElement, App, Application, Bounds, Context, Div, Entity, Focusable, FontWeight, KeyBinding,
    Timer, Window, WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowOptions, div,
    point, prelude::*, px, rgb, size,
};
use piggy_core::dex_catalog::{DexEntry, FISH, FORMS, SKINS};
use piggy_core::extensions::EXTENSIONS;
use piggy_core::fishing::{
    FISH_BAG_CAP, RODS, SPOTS, award_manual_fish, bait_boost, buy_bait, buy_rod, buy_spot,
    catch_auto_fish, feed_fish, fish_entry_measure, fish_escape_chance, fish_feed_gain,
    fish_fight_params, fishing_roll, owned_rods, owned_spots, pick_fish_with_boost, select_bait,
    sell_fish, sell_fish_selected, switch_rod, switch_spot,
};
use piggy_core::growth::level_progress;
use piggy_core::interests::{CERTIFICATE_AFTER, INTERESTS, Interest, InterestActivity};
use piggy_core::items::{ITEMS, ItemKind, item_by_key};
use piggy_core::jobs::{JOBS, Job, WorkActivity};
use piggy_core::offline::{OfflineReport, settle_offline_with_fishing, settle_online};
use piggy_core::profile::{
    Personality, Zodiac, personality_by_key, stage_label, valid_birthday, zodiac_for,
};
use piggy_core::save::{self, NativeSave, ProgressBarStyle, SaveStore};
use piggy_core::school::{SUBJECTS, StudyActivity, Subject, stage_for_next_lesson};
use piggy_core::travel::{TRIPS, Trip, TripActivity, souvenir_by_key, trip_by_key};
use piggy_ui::components::text_field::{
    Backspace, Copy, Cut, Delete, End, Home, Left, Paste, Right, SelectAll, SelectLeft, SelectRight,
};
use piggy_ui::components::{
    MeterColor, NoticeKind, PanelFrame, TextField, TileStyle, action_area, app_header, app_tile,
    button, emoji_label, emoji_span, empty_state, filter_chip, icon_label, inline_label,
    key_value_row, labelled_bar, mini_button, notice, panel_content, panel_shell_width,
    section_title, segment_button, segmented_control, switch, tile_grid,
};
use piggy_ui::theme::{self, TileColor};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use pages::{Grid, Pager, Tiles, pager_height};
mod helpers;
mod log_rotate;
mod panel;
mod platform;
mod types;
pub(crate) use helpers::*;
pub(crate) use types::*;

const HOME_PAGE_SIZE: usize = 9;
/// Home content is three 72px rows plus title, dots, and version.
const HOME_HEIGHT: f32 = 336.0;
const BOX_HEIGHT: f32 = 192.0;
const NAMING_HEIGHT: f32 = 222.0;
/// Minimum 3x3 grid panel height (mirrors dsh-piggy `.dp-nine-grid`).
const NINE_GRID_HEIGHT: f32 = 305.0;
/// Status page content height before optional notices and memories.
const STATUS_HEIGHT: f32 = 392.0;
const NOTICE_HEIGHT: f32 = 39.0;
/// Resident card height (header, 5 fields, footer).
const CARD_HEIGHT: f32 = 408.0;
/// Pomodoro page height (hero, options, stats).
const POMODORO_HEIGHT: f32 = 412.;
/// Rest after a finished pomodoro.
const POMODORO_BREAK_MINUTES: u32 = 5;
/// Destinations occupy three rows plus the page dots.
const TRAVEL_HEIGHT: f32 = NINE_GRID_HEIGHT + 20.;
/// Fishing page height (spots + rods).
const FISHING_HEIGHT: f32 = 424.;
const FISH_CONFIRM_HEIGHT: f32 = 78.0;
const FISH_UNDO_MS: i64 = 30_000;
/// Extensions page height (installed + not installed).
/// Online page: two entry paths, room roster and reconnect/fatal cards.
const ONLINE_HEIGHT: f32 = 305.;
const BAG_CONFIRM_HEIGHT: f32 = 124.0;

pub(crate) static PROCESS_START: OnceLock<Instant> = OnceLock::new();

const LEGACY_PANEL: bool = matches!(env!("CARGO_BIN_NAME").as_bytes(), b"piggy-gpui");

fn startup_error(message: &str) {
    eprintln!("{message}");
    #[cfg(windows)]
    startup::report(message);
}

fn main() {
    #[cfg(windows)]
    startup::install();
    let mut launch = match desktop::Launch::parse(std::env::args_os().skip(1), LEGACY_PANEL) {
        Ok(Some(launch)) => launch,
        Ok(None) => {
            println!("piggy [--panel-only | --pet-only | --open-panel] [--save-dir <path>]");
            return;
        }
        Err(error) => {
            startup_error(&format!("小猪：{error}"));
            std::process::exit(2);
        }
    };
    let default_profile = launch.save_dir.is_none()
        && (std::env::var_os("PIGGY_SAVE_DIR").is_none()
            || std::env::var_os("PIGGY_DEFAULT_PROFILE").is_some());
    if let Some(path) = launch.save_dir.take().or_else(packaged_save_root) {
        // Do this before starting background threads and preserve the directory
        // when restarting after a full update.
        unsafe {
            std::env::set_var("PIGGY_SAVE_DIR", path);
            if default_profile {
                std::env::set_var("PIGGY_DEFAULT_PROFILE", "1");
            }
        }
    }
    // Mutter can downscale XWayland clients at fractional DPI. Keep native
    // Wayland by default, and only opt the desktop pet into X11 on request.
    #[cfg(target_os = "linux")]
    if launch.show_pet()
        && std::env::var("PIGGY_BACKEND").as_deref() == Ok("x11")
        && std::env::var_os("DISPLAY").is_some_and(|s| !s.is_empty())
        && let Some(display) = std::env::var_os("WAYLAND_DISPLAY")
    {
        // SAFETY: no worker threads have been started yet.
        unsafe {
            std::env::set_var("PIGGY_3D_WAYLAND_DISPLAY", display);
            std::env::remove_var("WAYLAND_DISPLAY");
        }
    }
    piggy_core::gpu::prefer_integrated_vulkan();
    let _ = PROCESS_START.set(Instant::now());
    let Some(root) = save_root() else {
        startup_error("小猪：找不到存档目录。");
        return;
    };
    #[cfg(windows)]
    {
        startup::set_directory(&root);
    }
    wait_for_update_parent();
    let lock = piggy_core::panel_lock::PanelLock::acquire(&root, std::process::id(), now_ms());
    if !lock.owned() {
        let message = if lock.owner_pid().is_some() {
            "小猪已经在运行。"
        } else {
            "小猪无法打开存档，或小猪已经在运行。"
        };
        startup_error(message);
        #[cfg(target_os = "linux")]
        let _ = notify::send_system("小猪", message);
        return;
    }

    log_rotate::trim_at_startup(&root);

    let mut model = PiggyPanel::from_lock(Some(root.clone()), lock);
    model.work_events.default_profile = default_profile;
    #[cfg(target_os = "linux")]
    install_sigterm_cleanup(root);
    #[cfg(windows)]
    let application = match Application::try_new() {
        Ok(app) => app,
        Err(error) => {
            startup_error(&format!("小猪无法初始化 GPUI：{error:#}"));
            return;
        }
    };
    #[cfg(not(windows))]
    let application = Application::new();
    tray::spawn();
    application
        .with_assets(pages::skin_art::SkinAssets)
        .run(move |cx: &mut App| {
            cx.bind_keys([
                KeyBinding::new("backspace", Backspace, None),
                KeyBinding::new("delete", Delete, None),
                KeyBinding::new("left", Left, None),
                KeyBinding::new("right", Right, None),
                KeyBinding::new("shift-left", SelectLeft, None),
                KeyBinding::new("shift-right", SelectRight, None),
                KeyBinding::new("ctrl-a", SelectAll, None),
                KeyBinding::new("ctrl-v", Paste, None),
                KeyBinding::new("ctrl-c", Copy, None),
                KeyBinding::new("ctrl-x", Cut, None),
                KeyBinding::new("home", Home, None),
                KeyBinding::new("end", End, None),
            ]);
            let model = cx.new(|_| model);
            desktop::start(launch, model, cx);
        });
}

fn packaged_save_root() -> Option<PathBuf> {
    if std::env::var_os("PIGGY_SAVE_DIR").is_some() {
        return None;
    }
    let executable = std::env::current_exe().ok()?;
    portable_save_root(executable.parent()?)
}

fn portable_save_root(directory: &Path) -> Option<PathBuf> {
    // Setup imports into the per-user data root. Its marker is outside the
    // managed archive trees, so an in-app upgrade retains the same profile.
    if directory.join("piggy.install.ini").is_file() {
        return None;
    }
    let saves = directory.join("save-data");
    if !saves.is_dir() && !directory.join("libexec").is_dir() {
        return None;
    }
    // Probe the real save location. An existing directory can have different
    // ACLs from its parent. The anonymous file is deleted on close on Windows
    // and unlinked immediately on Unix, even if the write fails.
    std::fs::create_dir_all(&saves).ok()?;
    tempfile::tempfile_in(&saves).ok()?.write_all(&[0]).ok()?;
    Some(saves)
}

#[cfg(test)]
mod tests;
