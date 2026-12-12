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

/// Update source: HTTP(S) URL or a local manifest path.
pub(crate) fn update_source() -> Result<String, String> {
    if let Ok(url) = std::env::var("PIGGY_UPDATE_URL") {
        return Ok(url);
    }
    if let Some(path) = std::env::var_os("PIGGY_UPDATE_MANIFEST") {
        return Ok(PathBuf::from(path).display().to_string());
    }
    save_root()
        .map(|root| root.join("piggy.update.json").display().to_string())
        .ok_or_else(|| "未找到存档目录，无法检查更新".to_string())
}

pub(crate) fn http_get_bytes(url: &str) -> Result<Vec<u8>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .into();
    let mut response = agent
        .get(url)
        .call()
        .map_err(|error| format!("HTTP 请求失败：{error}"))?;
    response
        .body_mut()
        .read_to_vec()
        .map_err(|error| format!("读取响应失败：{error}"))
}

pub(crate) fn read_update_source(source: &str) -> Result<Vec<u8>, String> {
    if source.starts_with("http://") || source.starts_with("https://") {
        http_get_bytes(source)
    } else {
        std::fs::read(source).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                "更新源未配置".to_string()
            } else {
                format!("读取更新源失败：{error}")
            }
        })
    }
}

/// Fetch and parse the manifest; `None` means up to date.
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
pub(crate) fn install_sigterm_cleanup(root: PathBuf) {
    static INSTALL: std::sync::Once = std::sync::Once::new();
    INSTALL.call_once(|| {
        #[cfg(unix)]
        {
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

/// Per-profile data directory. `PIGGY_SAVE_DIR` overrides it for probes.
pub(crate) fn save_root() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("PIGGY_SAVE_DIR") {
        return Some(PathBuf::from(dir));
    }
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME") {
        return Some(PathBuf::from(dir).join("piggy"));
    }
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share/piggy"))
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

#[cfg(target_os = "linux")]
pub(crate) fn process_alive(pid: u32) -> bool {
    std::path::Path::new(&format!("/proc/{pid}")).exists()
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn process_alive(_pid: u32) -> bool {
    true
}

#[cfg(unix)]
pub(crate) fn kill_process(pid: u32) {
    unsafe {
        libc::kill(pid as i32, libc::SIGKILL);
    }
}

#[cfg(not(unix))]
pub(crate) fn kill_process(_pid: u32) {}

pub(crate) fn rollback_and_relaunch(
    root: &Path,
    installed: &piggy_core::update::InstalledUpdate,
    old_binary: &Path,
    reason: &str,
    pid: u32,
) {
    kill_process(pid);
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
        if pid == 0 || !process_alive(pid) {
            let clean = piggy_core::update::read_clean_exit(&root);
            if clean.is_some_and(|clean| {
                piggy_core::update::clean_exit_matches(&installed, &clean, started)
            }) {
                std::process::exit(0);
            }
            rollback_and_relaunch(&root, &installed, &old_binary, "启动后崩溃", pid);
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

#[cfg(target_os = "linux")]
pub(crate) fn spawn_update_watchdog(
    root: &Path,
    installed: &piggy_core::update::InstalledUpdate,
    old_binary: &Path,
) {
    let _ = std::process::Command::new(old_binary)
        .env("PIGGY_UPDATE_WATCHDOG", "1")
        .env("PIGGY_UPDATE_ROOT", root)
        .env("PIGGY_UPDATE_VERSION", &installed.version)
        .env("PIGGY_UPDATE_BINARY", &installed.binary)
        .env("PIGGY_UPDATE_OLD_BINARY", old_binary)
        .env("PIGGY_UPDATE_TARGET_PID", std::process::id().to_string())
        .env("PIGGY_UPDATE_STARTED_AT", now_ms().to_string())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn spawn_update_watchdog(
    _root: &Path,
    _installed: &piggy_core::update::InstalledUpdate,
    _old_binary: &Path,
) {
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
    spawn_update_watchdog(&root, &installed, &current);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let error = std::process::Command::new(&installed.binary)
            .args(std::env::args_os().skip(1))
            .exec();
        let _ = piggy_core::update::rollback_installed(
            &root,
            &installed,
            now_ms(),
            &format!("exec 失败：{error}"),
        );
    }
    #[cfg(not(unix))]
    {
        if std::process::Command::new(&installed.binary)
            .args(std::env::args_os().skip(1))
            .spawn()
            .is_err()
        {
            let _ = piggy_core::update::rollback_installed(
                &root,
                &installed,
                now_ms(),
                "新进程启动失败",
            );
        } else {
            std::process::exit(0);
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn restore_x11_position(_x: i32, _y: i32) {}

#[cfg(not(target_os = "linux"))]
pub(crate) fn restore_wayland_position(_x: i32, _y: i32) {}
