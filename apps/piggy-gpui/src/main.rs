//! M1 panel: the cream card, the home tile grid, the shared app header, and
//! the status page. Remaining app bodies are placeholders until their M1 commit.

use std::borrow::Cow;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, TryRecvError};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

mod app;
mod autostart;
mod notify;
mod pages;
mod sound;
mod tray;
mod update_helpers;

use update_helpers::UpdateRetryState;

use chrono::{Datelike, Local, TimeZone};
use gpui::{
    AnyElement, App, Application, Bounds, Context, Div, Entity, Focusable, FontWeight, KeyBinding,
    Timer, Window, WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowOptions, div,
    point, prelude::*, px, rgb, size,
};
use piggy_core::dex_catalog::{DexEntry, FISH, FORMS, SKINS};
use piggy_core::dialogue::{line_for, mood_for, reply_to};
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
use piggy_core::jobs::{JOBS, Job, WorkActivity, trait_label as job_trait_label};
use piggy_core::offline::{OfflineReport, settle_due_activity, settle_offline};
use piggy_core::profile::{
    Personality, Zodiac, personality_by_key, stage_label, valid_birthday, zodiac_for,
};
use piggy_core::save::{NativeSave, SaveStore};
use piggy_core::school::{SUBJECTS, StudyActivity, Subject, stage_for_next_lesson, trait_label};
use piggy_core::travel::{
    TRIPS, TripActivity, best_rarity, pick_souvenir, souvenir_by_key, trip_by_key,
};
use piggy_ui::components::text_field::{
    Backspace, Copy, Cut, Delete, End, Home, Left, Paste, Right, SelectAll, SelectLeft, SelectRight,
};
use piggy_ui::components::{
    MeterColor, NoticeKind, TextField, action_area, app_header, button, empty_state, filter_chip,
    key_value_row, labelled_bar, mini_button, notice, panel_content, panel_shell_width,
    section_title, segment_button, segmented_control, switch, tile, tile_grid, tile_with_badge,
};
use piggy_ui::theme::{self, TileColor};
use serde::{Deserialize, Serialize};
use serde_json::Value;

mod helpers;
mod log_rotate;
mod panel;
mod platform;
mod types;
pub(crate) use helpers::*;
pub(crate) use types::*;

const HOME_PAGE_SIZE: usize = 9;
/// Home content is three 72px rows plus title, dots, and version.
const HOME_HEIGHT: f32 = 334.0;
/// Old panel minimum height.
const APP_HEIGHT: f32 = 120.0;
/// Status page content height (five meters, traits, weight, sign-in, actions).
const STATUS_HEIGHT: f32 = 405.0;
const NOTICE_HEIGHT: f32 = 39.0;
/// Resident card height (header, 5 fields, footer).
const CARD_HEIGHT: f32 = 430.0;
/// Bag base height for one row of items (header, chips, grid row).
const BAG_BASE_HEIGHT: f32 = 168.0;
const STATS_HEIGHT: f32 = 700.0;
/// Study page height for nine subject rows.
const STUDY_HEIGHT: f32 = 470.0;
const INTERESTS_HEIGHT: f32 = 560.0;
/// Work page height with a scrolling job list.
const WORK_HEIGHT: f32 = 500.0;
/// Pomodoro page height (hero, options, stats).
const POMODORO_HEIGHT: f32 = 420.0;
/// Rest after a finished pomodoro.
const POMODORO_BREAK_MINUTES: u32 = 5;
/// Travel page height with a scrolling destination list.
const TRAVEL_HEIGHT: f32 = 500.0;
/// Skins page height with a scrolling skin list.
const SKINS_HEIGHT: f32 = 500.0;
/// Fishing page height (spots + rods).
const FISHING_HEIGHT: f32 = 830.0;
const FISH_CONFIRM_HEIGHT: f32 = 78.0;
const FISH_ROWS_SHOWN: usize = 10;
const FISH_UNDO_MS: i64 = 30_000;
/// Extensions page height (installed + not installed).
const EXTENSIONS_HEIGHT: f32 = 600.0;
/// Online page: two entry paths, room roster and reconnect/fatal cards.
const ONLINE_HEIGHT: f32 = 620.0;
const BAG_ROW_HEIGHT: f32 = 81.0;
const BAG_CONFIRM_HEIGHT: f32 = 124.0;
const STATUS_HISTORY_HEIGHT: f32 = 112.0;

pub(crate) static PROCESS_START: OnceLock<Instant> = OnceLock::new();

fn main() {
    piggy_core::gpu::prefer_integrated_vulkan();
    let _ = PROCESS_START.set(Instant::now());
    if let Some(root) = save_root() {
        log_rotate::trim_at_startup(&root);
    }
    tray::spawn();
    if std::env::var("PIGGY_UPDATE_WATCHDOG").as_deref() == Ok("1") {
        run_update_watchdog();
    }
    maybe_exec_installed_update();
    let saved_position = save_root()
        .map(|root| root.join("piggy.save.json"))
        .and_then(|path| read_window_position(&path));
    let env_x = std::env::var("PIGGY_X")
        .ok()
        .and_then(|value| value.parse::<f32>().ok());
    let env_y = std::env::var("PIGGY_Y")
        .ok()
        .and_then(|value| value.parse::<f32>().ok());
    let x = env_x
        .or(saved_position.map(|position| position.0))
        .unwrap_or(100.0);
    let y = env_y
        .or(saved_position.map(|position| position.1))
        .unwrap_or(100.0);
    let restore_position = if env_x.is_none() && env_y.is_none() {
        saved_position.map(|(saved_x, saved_y)| (saved_x.round() as i32, saved_y.round() as i32))
    } else {
        None
    };

    Application::new().run(move |cx: &mut App| {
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
        // Emoji are the icon set; bundle the font so a clean Linux box and
        // the AppImage do not depend on Noto Color Emoji being installed.
        // M4.1 RSS attribution: PIGGY_NO_EMOJI_FONT skips the bundled emoji
        // font so its parse/atlas cost can be measured. Unset in normal runs.
        if std::env::var_os("PIGGY_NO_EMOJI_FONT").is_none()
            && let Err(error) = cx
                .text_system()
                .add_fonts(vec![Cow::Borrowed(
                    include_bytes!("../assets/NotoColorEmoji.ttf") as &[u8],
                )])
        {
            eprintln!("failed to load bundled emoji font: {error}");
        }

        let (window_x, window_y) =
            crate::platform::PlatformKind::detect().initial_window_origin(x, y);
        let bounds = Bounds::new(
            point(px(window_x), px(window_y)),
            size(px(theme::PANEL_WIDTH), px(HOME_HEIGHT)),
        );
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                focus: true,
                show: true,
                is_movable: true,
                is_resizable: false,
                window_background: WindowBackgroundAppearance::Transparent,
                window_decorations: Some(WindowDecorations::Client),
                app_id: Some("piggy-panel".into()),
                ..Default::default()
            },
            |window, cx| {
                window.request_decorations(WindowDecorations::Client);
                window.on_window_should_close(cx, |_, _| {
                    mark_update_clean_exit();
                    true
                });
                let panel = cx.new(|_| PiggyPanel::new());
                panel.update(cx, |panel, cx| {
                    panel.start_tray_control(window, cx);
                    panel.watch_window_bounds(window, cx);
                    panel.start_update_heartbeat(cx);
                    panel.start_rollback_retry(cx);
                    if !panel.view.proxy.trim().is_empty() {
                        unsafe {
                            std::env::set_var("HTTPS_PROXY", panel.view.proxy.trim());
                        }
                    }
                    if std::env::var("PIGGY_ROOM_AUTO").is_ok_and(|value| !value.trim().is_empty())
                    {
                        panel.route = Route::App(AppKey::Online);
                        window.resize(size(px(panel.panel_width()), px(panel.height_for())));
                        panel.ensure_online_ticker(cx);
                    }
                });
                cx.on_app_quit(|_| {
                    mark_update_clean_exit();
                    async {}
                })
                .detach();
                cx.on_window_closed(|cx| {
                    mark_update_clean_exit();
                    cx.quit();
                })
                .detach();
                if let Some((x, y)) = restore_position {
                    crate::platform::restore_position(x, y);
                }
                panel
            },
        )
        .expect("open piggy panel window");
        cx.activate(true);
    });
}

#[cfg(test)]
mod tests;
