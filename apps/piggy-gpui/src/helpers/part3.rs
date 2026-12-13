use crate::*;

pub(crate) fn record_status_sample(save: &mut NativeSave, now: i64) {
    let Some(pig) = save.pig.as_object() else {
        return;
    };
    let satiety = pig.get("satiety").and_then(Value::as_u64).unwrap_or(0) as u8;
    let happiness = pig.get("happiness").and_then(Value::as_u64).unwrap_or(0) as u8;
    let cleanliness = pig.get("cleanliness").and_then(Value::as_u64).unwrap_or(0) as u8;
    let Some(owner) = save.owner.as_object_mut() else {
        return;
    };
    let mut stats = owner
        .get("stats")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let mut history = stats
        .get("statusHistory")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let last = history.last();
    let last_at = last
        .and_then(|entry| entry.get("at"))
        .and_then(Value::as_i64)
        .unwrap_or(0);
    let last_values = last.map(|entry| {
        (
            entry.get("satiety").and_then(Value::as_u64).unwrap_or(0) as u8,
            entry.get("happiness").and_then(Value::as_u64).unwrap_or(0) as u8,
            entry
                .get("cleanliness")
                .and_then(Value::as_u64)
                .unwrap_or(0) as u8,
        )
    });
    if last_values == Some((satiety, happiness, cleanliness))
        && now.saturating_sub(last_at) < 5 * 60_000
    {
        return;
    }
    history.push(serde_json::json!({
        "at": now,
        "satiety": satiety,
        "happiness": happiness,
        "cleanliness": cleanliness,
    }));
    if history.len() > 500 {
        let keep = history.split_off(history.len() - 500);
        history = keep;
    }
    stats.insert("statusHistory".to_string(), Value::Array(history));
    owner.insert("stats".to_string(), Value::Object(stats));
}

#[cfg(test)]
pub(crate) fn status_history_hourly(save: &Option<NativeSave>, now: i64) -> Option<Vec<[u8; 3]>> {
    let save = save.as_ref()?;
    let history = save
        .owner
        .get("stats")
        .and_then(|stats| stats.get("statusHistory"))
        .and_then(Value::as_array)?;
    let mut samples = Vec::new();
    for entry in history {
        let Some(at) = entry.get("at").and_then(Value::as_i64) else {
            continue;
        };
        if at > now || now.saturating_sub(at) > 24 * 3_600_000 {
            continue;
        }
        samples.push((
            at,
            [
                entry.get("satiety").and_then(Value::as_u64).unwrap_or(0) as u8,
                entry.get("happiness").and_then(Value::as_u64).unwrap_or(0) as u8,
                entry
                    .get("cleanliness")
                    .and_then(Value::as_u64)
                    .unwrap_or(0) as u8,
            ],
        ));
    }
    if samples.is_empty() {
        return None;
    }
    samples.sort_by_key(|(at, _)| *at);
    let now_hour = now.div_euclid(3_600_000);
    let start_hour = now_hour - 23;
    let mut slots: [Option<[u8; 3]>; 24] = [None; 24];
    for (at, values) in samples {
        let hour = at.div_euclid(3_600_000);
        if hour >= start_hour && hour <= now_hour {
            slots[(hour - start_hour) as usize] = Some(values);
        }
    }
    let first = slots.iter().flatten().next().copied();
    let mut out = Vec::with_capacity(24);
    let mut last = first;
    for slot in slots {
        if let Some(values) = slot {
            last = Some(values);
        }
        out.push(last.unwrap_or([0, 0, 0]));
    }
    Some(out)
}

/// Track every coin delta that goes through the single save path.
pub(crate) fn record_coin_stats(
    candidate: &mut NativeSave,
    previous: &Option<NativeSave>,
    previous_coins: i64,
    now: i64,
) {
    let new_coins = candidate
        .owner
        .get("coins")
        .and_then(Value::as_i64)
        .unwrap_or(previous_coins);
    let delta = new_coins - previous_coins;
    if delta == 0 {
        return;
    }
    let old_stats = previous
        .as_ref()
        .and_then(|save| save.owner.get("stats"))
        .cloned()
        .unwrap_or_else(|| Value::Object(Default::default()));
    let income = old_stats
        .get("coinIncome")
        .or_else(|| old_stats.get("coinsEarned"))
        .and_then(Value::as_i64)
        .unwrap_or(0)
        + delta.max(0);
    let expense = old_stats
        .get("coinExpense")
        .and_then(Value::as_i64)
        .unwrap_or(0)
        + (-delta).max(0);
    let Some(owner) = candidate.owner.as_object_mut() else {
        return;
    };
    let mut stats = owner
        .get("stats")
        .filter(|stats| stats.is_object())
        .cloned()
        .unwrap_or_else(|| Value::Object(Default::default()));
    if let Some(stats) = stats.as_object_mut() {
        stats.insert("coinIncome".to_string(), Value::from(income));
        stats.insert("coinExpense".to_string(), Value::from(expense));
        let mut history = old_stats
            .get("coinHistory")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        history.push(serde_json::json!({"at": now, "delta": delta}));
        if history.len() > 500 {
            let keep = history.split_off(history.len() - 500);
            history = keep;
        }
        stats.insert("coinHistory".to_string(), Value::Array(history));
        owner.insert("stats".to_string(), Value::Object(stats.clone()));
    }
}

/// Write a small support report next to the save; never includes save contents.
pub(crate) fn write_diagnostics(
    root: &Path,
    save: Option<&piggy_core::save::NativeSave>,
    backup_count: usize,
    update_status: Option<&str>,
) -> std::io::Result<PathBuf> {
    let report = serde_json::json!({
        "version": piggy_core::VERSION,
        "generated_at_ms": now_ms(),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "save_schema": save.map(|save| save.schema_version),
        "save_format": save.map(|save| save.format.clone()),
        "backups": backup_count,
        "update_status": update_status,
        "logs": crate::log_rotate::diagnostic_snapshot(root),
    });
    std::fs::create_dir_all(root)?;
    let path = root.join("piggy.diagnostics.json");
    let temp = path.with_extension(format!("tmp-{}", std::process::id()));
    std::fs::write(&temp, serde_json::to_vec_pretty(&report)?)?;
    std::fs::rename(&temp, &path)?;
    Ok(path)
}

pub(crate) fn event_window_ms() -> i64 {
    std::env::var("PIGGY_EVENT_WINDOW_SECS")
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(60)
        .max(1)
        * 1000
}

pub(crate) fn panel_action_cooldown_ms() -> i64 {
    std::env::var("PIGGY_PANEL_ACTION_COOLDOWN_MS")
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .or_else(|| {
            std::env::var("PIGGY_ACTION_COOLDOWN_MS")
                .ok()
                .and_then(|value| value.parse::<i64>().ok())
        })
        .unwrap_or(800)
        .max(0)
}

pub(crate) fn action_allowed(last_ms: i64, now_ms: i64, cooldown_ms: i64) -> bool {
    last_ms == 0 || now_ms.saturating_sub(last_ms) >= cooldown_ms
}

pub(crate) fn read_ping_from(path: &Path) -> Option<(i64, String, i64, String, String)> {
    let value: serde_json::Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    let seq = value.get("seq")?.as_i64()?;
    let kind = value
        .get("kind")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("clicked")
        .to_string();
    let ts = value.get("ts")?.as_i64()?;
    let nonce = value
        .get("nonce")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string();
    let signature = value
        .get("sig")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string();
    Some((seq, kind, ts, nonce, signature))
}

pub(crate) fn read_scene_ping() -> Option<(i64, String, i64, String, String)> {
    read_ping_from(&save_root()?.join("piggy.scene-ping.json"))
}

/// Clean the lock before exiting on SIGTERM/SIGINT. `flock` would release on
/// process death anyway, but removing the file keeps the scene's view tidy.
#[cfg(target_os = "linux")]
pub(crate) fn install_sigterm_cleanup(root: PathBuf) {
    static INSTALL: std::sync::Once = std::sync::Once::new();
    INSTALL.call_once(|| {
        use signal_hook::consts::{SIGINT, SIGTERM};
        if let Ok(mut signals) = signal_hook::iterator::Signals::new([SIGTERM, SIGINT]) {
            std::thread::spawn(move || {
                if let Some(signal) = signals.forever().next() {
                    crate::work_events_server::cleanup_on_signal();
                    mark_update_clean_exit();
                    piggy_core::panel_lock::cleanup_if_owned(&root, std::process::id());
                    // Never run Vulkan driver atexit hooks on this worker
                    // while the UI thread may still be presenting a frame.
                    signal_hook::low_level::exit(128 + signal);
                }
            });
        }
    });
}

/// Load native save, importing a legacy `state.json` when allowed and needed.
pub(crate) fn load_startup_save(
    store: Option<&SaveStore>,
    allow_import: bool,
    now: i64,
) -> (Option<NativeSave>, Option<String>) {
    let Some(store) = store else {
        return (None, None);
    };
    match store.read_native_with_recovery(now) {
        Ok((Some(save), Some(_))) => (
            Some(save),
            Some("存档损坏，已从备份恢复（损坏文件已留档）".to_string()),
        ),
        Ok((Some(save), None)) => (Some(save), None),
        Ok((None, _)) if allow_import && store.legacy_path().is_file() => {
            match store.import_legacy_file(now) {
                Ok(save) => (
                    Some(save),
                    Some("已从旧版 state.json 导入存档（已备份）".to_string()),
                ),
                Err(error) => (
                    None,
                    Some(format!("旧档导入失败，保留 state.json 未改动：{error}")),
                ),
            }
        }
        Ok((None, _)) if allow_import => match store.create_first_run(now) {
            Ok(save) => (Some(save), None),
            Err(error) => (None, Some(format!("创建新存档失败：{error}"))),
        },
        Ok((None, _)) => (None, None),
        Err(error) => (None, Some(format!("存档读取失败，使用演示数据：{error}"))),
    }
}

pub(crate) use piggy_core::save::save_root;

pub(crate) fn open_web_link(link: &str) -> bool {
    if !update_helpers::web_link(link) {
        return false;
    }
    #[cfg(target_os = "linux")]
    let mut command = {
        let mut command = std::process::Command::new("xdg-open");
        command.arg(link);
        command
    };
    #[cfg(windows)]
    let mut command = {
        use std::os::windows::process::CommandExt;
        // Keep untrusted manifest text out of cmd's command line. Expansion
        // inside quotes preserves query strings, percent escapes and '&'.
        if link.contains(['"', '\0']) {
            return false;
        }
        let mut command = std::process::Command::new("cmd.exe");
        command
            .creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW)
            .env("PIGGY_WEB_LINK", link)
            .raw_arg(r#"/D /V:OFF /C start "" "%PIGGY_WEB_LINK%""#);
        command
    };
    command.status().is_ok_and(|status| status.success())
}

#[cfg(target_os = "linux")]
pub(crate) fn restore_wayland_position(x: i32, y: i32) {
    if std::env::var_os("NIRI_SOCKET").is_some() {
        std::thread::spawn(move || {
            for _ in 0..10 {
                std::thread::sleep(Duration::from_millis(200));
                let output = std::process::Command::new("niri")
                    .args([
                        "msg",
                        "action",
                        "move-floating-window",
                        "-x",
                        &x.to_string(),
                        "-y",
                        &y.to_string(),
                    ])
                    .output();
                if let Ok(output) = output
                    && output.status.success()
                {
                    break;
                }
            }
        });
    } else {
        eprintln!(
            "piggy: Wayland compositor controls window position; requested ({x},{y}) ignored"
        );
    }
}

#[cfg(target_os = "linux")]
pub(crate) fn restore_x11_position(x: i32, y: i32) {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{AtomEnum, ConfigureWindowAux, ConnectionExt};

    std::thread::spawn(move || {
        for _ in 0..10 {
            std::thread::sleep(Duration::from_millis(200));
            let Ok((connection, screen)) = x11rb::connect(None) else {
                return;
            };
            let root = connection.setup().roots[screen].root;
            let tree = match connection.query_tree(root) {
                Ok(cookie) => match cookie.reply() {
                    Ok(reply) => reply,
                    Err(_) => continue,
                },
                Err(_) => continue,
            };
            for window in tree.children {
                let property = match connection.get_property(
                    false,
                    window,
                    AtomEnum::WM_CLASS,
                    AtomEnum::STRING,
                    0,
                    1024,
                ) {
                    Ok(cookie) => match cookie.reply() {
                        Ok(reply) => reply,
                        Err(_) => continue,
                    },
                    Err(_) => continue,
                };
                if !property
                    .value
                    .split(|byte| *byte == 0)
                    .any(|part| part == b"piggy-panel")
                {
                    continue;
                }
                let aux = ConfigureWindowAux::new().x(x).y(y);
                let _ = connection.configure_window(window, &aux);
                let _ = connection.flush();
            }
        }
    });
}

pub(crate) fn update_rollback_grace_ms() -> i64 {
    std::env::var("PIGGY_UPDATE_ROLLBACK_MS")
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(10_000)
        .max(1_000)
}

/// Called by the installed binary once the panel has been constructed.
pub(crate) fn mark_update_healthy(root: &Path) {
    let Some(installed) = piggy_core::update::read_installed_update(root) else {
        return;
    };
    let Ok(current) = std::env::current_exe() else {
        return;
    };
    if current == installed.binary && installed.version == piggy_core::VERSION {
        let _ = piggy_core::update::mark_healthy(root, &installed, now_ms());
    }
}

pub(crate) fn update_watchdog_ms(name: &str, default: i64, minimum: i64) -> i64 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(default)
        .max(minimum)
}

#[cfg(unix)]
fn kill_process(pid: u32, _expected: &Path) {
    unsafe {
        libc::kill(pid as i32, libc::SIGKILL);
    }
}

#[cfg(windows)]
fn kill_process(pid: u32, expected: &Path) {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::{Foundation::CloseHandle, System::Threading::*};

    let mut path = vec![0u16; 32768];
    let mut len = path.len() as u32;
    // SAFETY: Query and terminate through the same handle. A reused PID
    // must never cause the watchdog to close an unrelated application.
    unsafe {
        let process = OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE | PROCESS_SYNCHRONIZE,
            0,
            pid,
        );
        if process.is_null() {
            return;
        }
        if QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut len) != 0
            && std::ffi::OsString::from_wide(&path[..len as usize]) == expected.as_os_str()
            && TerminateProcess(process, 1) != 0
        {
            WaitForSingleObject(process, 3000);
        }
        CloseHandle(process);
    }
}

pub(crate) fn rollback_and_relaunch(
    root: &Path,
    installed: &piggy_core::update::InstalledUpdate,
    old_binary: &Path,
    reason: &str,
    pid: u32,
) {
    if pid != 0 {
        kill_process(pid, &installed.binary);
    }
    let _ = piggy_core::update::rollback_installed(root, installed, now_ms(), reason);
    if old_binary.exists() {
        let _ = std::process::Command::new(old_binary)
            .env_remove("PIGGY_UPDATE_WATCHDOG")
            .env("PIGGY_NO_UPDATE_EXEC", "1")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }
}

/// Child process that watches the exec'd update until it proves responsive.
pub(crate) fn run_update_watchdog() -> ! {
    let Some(root) = std::env::var_os("PIGGY_UPDATE_ROOT").map(PathBuf::from) else {
        std::process::exit(1);
    };
    let Some(version) = std::env::var_os("PIGGY_UPDATE_VERSION") else {
        std::process::exit(1);
    };
    let Some(binary) = std::env::var_os("PIGGY_UPDATE_BINARY").map(PathBuf::from) else {
        std::process::exit(1);
    };
    let Some(old_binary) = std::env::var_os("PIGGY_UPDATE_OLD_BINARY").map(PathBuf::from) else {
        std::process::exit(1);
    };
    let pid = std::env::var("PIGGY_UPDATE_TARGET_PID")
        .ok()
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(0);
    let started = std::env::var("PIGGY_UPDATE_STARTED_AT")
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or_else(now_ms);
    let installed = piggy_core::update::InstalledUpdate {
        version: version.to_string_lossy().to_string(),
        binary,
        installed_at: started,
    };
    let window = update_watchdog_ms("PIGGY_UPDATE_WATCHDOG_MS", 0, 0);
    let grace = update_watchdog_ms("PIGGY_UPDATE_STARTUP_GRACE_MS", 5_000, 500);
    let heartbeat_timeout = update_watchdog_ms("PIGGY_UPDATE_HEARTBEAT_MS", 8_000, 500);
    let deadline = if window > 0 {
        started.saturating_add(window.max(2_000))
    } else {
        i64::MAX
    };
    let grace_end = started.saturating_add(grace);
    loop {
        let now = now_ms();
        if now >= deadline {
            std::process::exit(0);
        }
        if pid == 0 || !piggy_core::panel_lock::pid_alive(pid) {
            let clean = piggy_core::update::read_clean_exit(&root);
            if clean.is_some_and(|clean| {
                piggy_core::update::clean_exit_matches(&installed, &clean, started)
            }) {
                std::process::exit(0);
            }
            rollback_and_relaunch(&root, &installed, &old_binary, "启动后崩溃", 0);
            std::process::exit(0);
        }
        if now >= grace_end {
            let heartbeat = piggy_core::update::read_heartbeat(&root);
            let stale = heartbeat.is_none_or(|heartbeat| {
                heartbeat.version != installed.version
                    || heartbeat.binary != installed.binary
                    || now.saturating_sub(heartbeat.at) > heartbeat_timeout
            });
            if stale {
                rollback_and_relaunch(&root, &installed, &old_binary, "心跳超时", pid);
                std::process::exit(0);
            }
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

fn spawn_update_watchdog(
    root: &Path,
    installed: &piggy_core::update::InstalledUpdate,
    old_binary: &Path,
    target_pid: u32,
) {
    let _ = std::process::Command::new(old_binary)
        .env("PIGGY_UPDATE_WATCHDOG", "1")
        .env("PIGGY_UPDATE_ROOT", root)
        .env("PIGGY_UPDATE_VERSION", &installed.version)
        .env("PIGGY_UPDATE_BINARY", &installed.binary)
        .env("PIGGY_UPDATE_OLD_BINARY", old_binary)
        .env("PIGGY_UPDATE_TARGET_PID", target_pid.to_string())
        .env("PIGGY_UPDATE_STARTED_AT", now_ms().to_string())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}

/// Staged updates run from the profile, outside the package. Keep the
/// bundled scene and public key reachable across subsequent restarts.
pub(crate) fn launch_update(
    root: &Path,
    installed: &piggy_core::update::InstalledUpdate,
) -> std::io::Result<()> {
    let current = std::env::current_exe()?;
    let mut command = std::process::Command::new(&installed.binary);
    command.args(std::env::args_os().skip(1));
    if let Some(dir) = current.parent() {
        for (key, file) in [
            (
                "PIGGY_3D_RUNTIME",
                dir.join(format!(
                    "libexec/piggy-scene{}",
                    std::env::consts::EXE_SUFFIX
                )),
            ),
            ("PIGGY_UPDATE_PUBKEY_FILE", dir.join("piggy.update.pub")),
        ] {
            if std::env::var_os(key).is_none() && file.is_file() {
                command.env(key, file);
            }
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        spawn_update_watchdog(root, installed, &current, std::process::id());
        Err(command.exec())
    }
    #[cfg(windows)]
    {
        // Unlike exec, spawn can start the child before the profile lock is
        // released. Let only the staged child wait for this handoff.
        let child = command
            .env("PIGGY_UPDATE_PARENT", std::process::id().to_string())
            .spawn()?;
        spawn_update_watchdog(root, installed, &current, child.id());
        Ok(())
    }
}

#[cfg(windows)]
pub(crate) fn wait_for_update_parent() {
    if let Some(parent) = std::env::var("PIGGY_UPDATE_PARENT")
        .ok()
        .and_then(|s| s.parse::<u32>().ok())
    {
        let deadline = Instant::now() + Duration::from_secs(4);
        while piggy_core::panel_lock::pid_alive(parent) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(25));
        }
    }
}

pub(crate) fn mark_update_clean_exit() {
    let Some(root) = save_root() else {
        return;
    };
    let Some(installed) = piggy_core::update::read_installed_update(&root) else {
        return;
    };
    let Ok(current) = std::env::current_exe() else {
        return;
    };
    if current == installed.binary && installed.version == piggy_core::VERSION {
        let _ = piggy_core::update::mark_clean_exit(&root, &installed, now_ms());
    }
}

pub(crate) fn maybe_exec_installed_update() {
    if std::env::var_os("PIGGY_NO_UPDATE_EXEC").is_some() {
        return;
    }
    let Some(root) = save_root() else {
        return;
    };
    let Some(installed) = piggy_core::update::read_installed_update(&root) else {
        return;
    };
    let Ok(current) = std::env::current_exe() else {
        return;
    };
    if !piggy_core::update::should_restart_into(&installed, piggy_core::VERSION, &current) {
        return;
    }
    let now = now_ms();
    let attempt = piggy_core::update::read_attempt(&root);
    let health = piggy_core::update::read_health(&root);
    if piggy_core::update::rollback_due(
        &installed,
        attempt.as_ref(),
        health.as_ref(),
        now,
        update_rollback_grace_ms(),
    ) {
        let _ = piggy_core::update::rollback_installed(&root, &installed, now, "启动超时");
        return;
    }
    let _ = piggy_core::update::write_attempt(&root, &installed, now);
    match launch_update(&root, &installed) {
        Ok(()) => std::process::exit(0),
        Err(error) => {
            let _ = piggy_core::update::rollback_installed(
                &root,
                &installed,
                now_ms(),
                &format!("启动失败：{error}"),
            );
        }
    }
}
