//! Isolated launches of the two historical releases. These archives are
//! pinned by both exact byte length and SHA-256; cached archives are checked
//! again before every extraction.

use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

const GH_RELEASES: &str = "https://github.com/CLICGGER-TYPES/piggy/releases/download";
const MAX_UNPACKED: u64 = 512 * 1024 * 1024;

#[derive(Clone, Copy)]
struct Release {
    version: &'static str,
    #[allow(dead_code)]
    linux: Artifact,
    #[allow(dead_code)]
    windows: Artifact,
}

#[derive(Clone, Copy)]
struct Artifact {
    name: &'static str,
    size: u64,
    sha256: &'static str,
}

const RELEASES: [Release; 2] = [
    Release {
        version: "0.1.0",
        linux: Artifact {
            name: "piggy-0.1.0-linux-x86_64.tar.gz",
            size: 82_451_108,
            sha256: "7c1615878c7f40fa77e68d89cdd0d0628d8e782ad1251a240fa90f2456a8d871",
        },
        windows: Artifact {
            name: "piggy-0.1.0-windows-x86_64.zip",
            size: 72_516_440,
            sha256: "847cbbb871ef551a31c8d017b56e3a7d1b927663fd15cafc977f56c42b44b0a9",
        },
    },
    Release {
        version: "0.1.2",
        linux: Artifact {
            name: "piggy-0.1.2-linux-x86_64.tar.gz",
            size: 82_667_762,
            sha256: "fe102af6273f156a9f004b310c9f3f04edc288af20fe26215f5e574bd3ecae2f",
        },
        windows: Artifact {
            name: "piggy-0.1.2-windows-x86_64.zip",
            size: 72_761_921,
            sha256: "c9de05556a7ae62693d555486d1ff727c28cc9eb1e394f336d7a9ce2bbc52c85",
        },
    },
];

pub(crate) fn supported(version: &str) -> bool {
    release(version).is_some()
}

fn release(version: &str) -> Option<&'static Release> {
    let version = version.trim().strip_prefix('v').unwrap_or(version.trim());
    RELEASES.iter().find(|item| item.version == version)
}

#[cfg(target_os = "linux")]
fn current_artifact(release: &Release) -> &Artifact {
    &release.linux
}

#[cfg(target_os = "windows")]
fn current_artifact(release: &Release) -> &Artifact {
    &release.windows
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn current_artifact(_release: &Release) -> &Artifact {
    unreachable!("history launches are supported on Linux and Windows only")
}

fn check_cancelled(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::SeqCst) {
        return Err(super::DOWNLOAD_CANCELLED.into());
    }
    Ok(())
}

pub(crate) fn launch(version: &str, root: &Path, cancel: &AtomicBool) -> Result<(), String> {
    check_cancelled(cancel)?;
    let release = release(version).ok_or_else(|| format!("不支持历史版本：{version}"))?;
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    return Err("历史版本目前仅支持 Linux 和 Windows".into());
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    launch_release(release, root, cancel)
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn launch_release(release: &Release, root: &Path, cancel: &AtomicBool) -> Result<(), String> {
    let artifact = current_artifact(release);
    let history_root = root.join("history-versions");
    ensure_directory(&history_root)?;
    let version_root = history_root.join(release.version);
    ensure_directory(&version_root)?;
    let launch_guard = LaunchGuard::acquire(&version_root)?;
    let save_dir = ensure_save_snapshot(root, &version_root)?;
    let existing_child =
        piggy_core::panel_lock::PanelLock::acquire(&save_dir, std::process::id(), crate::now_ms());
    if !existing_child.owned() {
        return Err("该历史版本的独立存档正在使用".into());
    }
    drop(existing_child);

    check_cancelled(cancel)?;
    let archive_path = verified_archive(&version_root, release.version, artifact, cancel)?;
    check_cancelled(cancel)?;
    let run_temp = tempfile::Builder::new()
        .prefix(&format!("history-run-{}-", release.version))
        .tempdir_in(&version_root)
        .map_err(|e| format!("创建历史版本临时目录失败：{e}"))?;
    let run_dir = run_temp.path().to_path_buf();
    let executable = unpack_verified(&archive_path, artifact, &run_dir)?;

    let mut command = Command::new(&executable);
    command
        .arg("--save-dir")
        .arg(&save_dir)
        .current_dir(&run_dir)
        .stdin(Stdio::null());
    restrict_environment(&mut command);
    check_cancelled(cancel)?;
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            return Err(format!("启动 v{} 失败：{error}", release.version));
        }
    };
    std::thread::sleep(std::time::Duration::from_millis(250));
    if let Some(status) = child
        .try_wait()
        .map_err(|e| format!("检查历史版本进程失败：{e}"))?
    {
        return Err(format!(
            "v{} 启动后立即退出（状态：{status}）",
            release.version
        ));
    }
    std::thread::Builder::new()
        .name(format!("piggy-history-{}", release.version))
        .spawn(move || {
            let _guard = launch_guard;
            let _run_temp = run_temp;
            let _ = child.wait();
        })
        .map_err(|error| format!("无法监控历史版本进程：{error}"))?;
    Ok(())
}

struct LaunchGuard {
    _lock: piggy_core::panel_lock::PanelLock,
}

impl LaunchGuard {
    fn acquire(version_root: &Path) -> Result<Self, String> {
        let lock_root = version_root.join("launch-state");
        ensure_directory(&lock_root)?;
        let lock = piggy_core::panel_lock::PanelLock::acquire(
            &lock_root,
            std::process::id(),
            crate::now_ms(),
        );
        if !lock.owned() {
            return Err("该历史版本已在运行".into());
        }
        Ok(Self { _lock: lock })
    }
}

fn ensure_directory(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            Err("历史版本路径不能是符号链接".into())
        }
        Ok(metadata) if metadata.is_dir() => Ok(()),
        Ok(_) => Err("历史版本路径不是目录".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir(path).map_err(|e| format!("创建历史版本目录失败：{e}"))
        }
        Err(error) => Err(format!("检查历史版本目录失败：{error}")),
    }
}

fn ensure_save_snapshot(root: &Path, version_root: &Path) -> Result<PathBuf, String> {
    let destination = version_root.join("save-data");
    let ready = version_root.join("save-data.ready");
    if fs::symlink_metadata(&ready)
        .is_ok_and(|meta| meta.is_file() && !meta.file_type().is_symlink())
    {
        ensure_directory(&destination)?;
        return Ok(destination);
    }
    if fs::symlink_metadata(&destination).is_ok() {
        return Err("历史存档副本未完成初始化；为避免覆盖，请检查 history-versions 目录".into());
    }
    let staging = version_root.join(format!("save-data.tmp-{}", std::process::id()));
    if fs::symlink_metadata(&staging).is_ok() {
        return Err("发现未完成的历史存档副本；为避免覆盖，请检查 history-versions 目录".into());
    }
    fs::create_dir(&staging).map_err(|e| format!("创建历史存档副本失败：{e}"))?;
    if let Err(error) = copy_progress(root, &staging) {
        let _ = fs::remove_dir_all(&staging);
        return Err(error);
    }
    fs::rename(&staging, &destination).map_err(|e| format!("保存历史存档副本失败：{e}"))?;
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&ready)
        .and_then(|mut file| file.write_all(b"isolated-save-v1\n"))
        .map_err(|e| format!("标记历史存档副本失败：{e}"))?;
    Ok(destination)
}

fn copy_progress(source: &Path, destination: &Path) -> Result<(), String> {
    let store = piggy_core::save::SaveStore::new(source);
    if let Some(save) = store
        .read_native()
        .map_err(|error| format!("读取当前存档快照失败：{error}"))?
    {
        piggy_core::save::SaveStore::new(destination)
            .write_native(&save)
            .map_err(|error| format!("写入隔离历史存档失败：{error}"))?;
        return Ok(());
    }
    let legacy = source.join("state.json");
    match fs::read(&legacy) {
        Ok(bytes) if bytes.len() <= 20 * 1024 * 1024 => {
            fs::write(destination.join("state.json"), bytes)
                .map_err(|error| format!("复制旧版存档失败：{error}"))
        }
        Ok(_) => Err("旧版存档超过安全复制大小".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("读取旧版存档失败：{error}")),
    }
}

fn verified_archive(
    version_root: &Path,
    version: &str,
    artifact: &Artifact,
    cancel: &AtomicBool,
) -> Result<PathBuf, String> {
    let cache = version_root.join(artifact.name);
    if fs::symlink_metadata(&cache)
        .is_ok_and(|meta| meta.is_file() && !meta.file_type().is_symlink())
    {
        match verify_archive(&cache, artifact) {
            Ok(()) => return Ok(cache),
            Err(_) => fs::remove_file(&cache).map_err(|e| format!("移除无效历史缓存失败：{e}"))?,
        }
    }
    let url = format!("{GH_RELEASES}/v{version}/{}", artifact.name);
    check_cancelled(cancel)?;
    let agent = super::Sources::default().download_agent()?;
    let response = agent
        .get(&url)
        .call()
        .map_err(|e| format!("从 GitHub 下载历史版本失败：{e}"))?;
    if response
        .headers()
        .get("content-length")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok())
        .is_some_and(|length| length != artifact.size)
    {
        return Err("GitHub 返回的历史包大小与内置校验值不符".into());
    }
    let mut reader = response.into_body().into_reader();
    let mut temp = tempfile::Builder::new()
        .prefix("history-download-")
        .tempfile_in(version_root)
        .map_err(|e| format!("创建历史包缓存失败：{e}"))?;
    stream_verified(&mut reader, temp.as_file_mut(), artifact, cancel)?;
    check_cancelled(cancel)?;
    temp.as_file()
        .sync_all()
        .map_err(|e| format!("同步历史包失败：{e}"))?;
    temp.persist(&cache)
        .map_err(|e| format!("保存历史包缓存失败：{}", e.error))?;
    Ok(cache)
}

fn stream_verified(
    reader: &mut impl Read,
    writer: &mut impl Write,
    artifact: &Artifact,
    cancel: &AtomicBool,
) -> Result<(), String> {
    let mut hash = Sha256::new();
    let mut total = 0u64;
    let mut buffer = [0u8; 64 * 1024];
    loop {
        check_cancelled(cancel)?;
        let count = reader
            .read(&mut buffer)
            .map_err(|e| format!("读取历史包失败：{e}"))?;
        if count == 0 {
            break;
        }
        total = total.saturating_add(count as u64);
        if total > artifact.size {
            return Err("历史包超过内置大小上限".into());
        }
        hash.update(&buffer[..count]);
        writer
            .write_all(&buffer[..count])
            .map_err(|e| format!("写入历史包失败：{e}"))?;
    }
    if total != artifact.size {
        return Err(format!("历史包大小不符：{total}/{}", artifact.size));
    }
    let actual = format!("{:x}", hash.finalize());
    if actual != artifact.sha256 {
        return Err("历史包 SHA-256 校验失败".into());
    }
    Ok(())
}

fn verify_archive(path: &Path, artifact: &Artifact) -> Result<(), String> {
    let metadata = fs::symlink_metadata(path).map_err(|e| format!("读取历史包缓存失败：{e}"))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err("历史包缓存不是普通文件".into());
    }
    if metadata.len() != artifact.size {
        return Err("历史包缓存大小校验失败".into());
    }
    let mut file = File::open(path).map_err(|e| format!("打开历史包缓存失败：{e}"))?;
    let mut hash = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let count = file
            .read(&mut buffer)
            .map_err(|e| format!("校验历史包失败：{e}"))?;
        if count == 0 {
            break;
        }
        hash.update(&buffer[..count]);
    }
    if format!("{:x}", hash.finalize()) != artifact.sha256 {
        return Err("历史包缓存 SHA-256 校验失败".into());
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn unpack_verified(
    archive: &Path,
    artifact: &Artifact,
    destination: &Path,
) -> Result<PathBuf, String> {
    verify_archive(archive, artifact)?;
    let file = File::open(archive).map_err(|e| format!("打开历史包失败：{e}"))?;
    let decoder = flate2::read::GzDecoder::new(file);
    let mut tar = tar::Archive::new(decoder);
    let entries = tar
        .entries()
        .map_err(|e| format!("读取 Linux 历史包失败：{e}"))?;
    let mut unpacked = 0u64;
    for entry in entries {
        let mut entry = entry.map_err(|e| format!("读取 Linux 包条目失败：{e}"))?;
        let path = entry
            .path()
            .map_err(|e| format!("读取 Linux 包路径失败：{e}"))?
            .into_owned();
        validate_archive_path(&path)?;
        let components: Vec<_> = path.components().collect();
        if components.first().and_then(|c| c.as_os_str().to_str()) != Some("piggy-linux")
            && !components
                .first()
                .and_then(|c| c.as_os_str().to_str())
                .is_some_and(|s| s.starts_with("piggy-"))
        {
            return Err("Linux 包包含意外的顶层目录".into());
        }
        let suffix = components.iter().skip(1).collect::<PathBuf>();
        if suffix.as_os_str().is_empty() {
            continue;
        }
        let Some(first) = suffix
            .components()
            .next()
            .and_then(|c| c.as_os_str().to_str())
        else {
            continue;
        };
        if first == "docs" || first.starts_with("LICENSE") || first == "README.md" {
            continue;
        }
        let target = destination.join(&suffix);
        match entry.header().entry_type() {
            tar::EntryType::Directory => {
                fs::create_dir_all(&target).map_err(|e| format!("创建解包目录失败：{e}"))?;
            }
            kind if kind.is_file() => {
                unpacked = unpacked.saturating_add(entry.size());
                if unpacked > MAX_UNPACKED {
                    return Err("历史包解压体积超限".into());
                }
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent).map_err(|e| format!("创建解包目录失败：{e}"))?;
                }
                let mut output = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&target)
                    .map_err(|e| format!("创建解包文件失败：{e}"))?;
                std::io::copy(&mut entry, &mut output)
                    .map_err(|e| format!("解压 Linux 文件失败：{e}"))?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let mode = entry.header().mode().unwrap_or(0o644) & 0o755;
                    fs::set_permissions(&target, fs::Permissions::from_mode(mode))
                        .map_err(|e| format!("设置可执行权限失败：{e}"))?;
                }
            }
            _ => return Err("Linux 包含有不支持的链接或特殊文件".into()),
        }
    }
    let executable = destination.join("piggy");
    if !executable.is_file() {
        return Err("Linux 历史包缺少 piggy 可执行文件".into());
    }
    Ok(executable)
}

#[cfg(target_os = "windows")]
fn unpack_verified(
    archive: &Path,
    artifact: &Artifact,
    destination: &Path,
) -> Result<PathBuf, String> {
    verify_archive(archive, artifact)?;
    let file = File::open(archive).map_err(|e| format!("打开历史包失败：{e}"))?;
    let mut zip =
        zip::ZipArchive::new(file).map_err(|e| format!("读取 Windows 历史包失败：{e}"))?;
    let mut unpacked = 0u64;
    for index in 0..zip.len() {
        let mut entry = zip
            .by_index(index)
            .map_err(|e| format!("读取 Windows 包条目失败：{e}"))?;
        let Some(path) = entry.enclosed_name() else {
            return Err("Windows 包包含不安全路径".into());
        };
        validate_archive_path(&path)?;
        let components: Vec<_> = path.components().collect();
        if components
            .first()
            .and_then(|c| c.as_os_str().to_str())
            .is_none_or(|s| !s.starts_with("piggy-"))
        {
            return Err("Windows 包包含意外的顶层目录".into());
        }
        let suffix = components.iter().skip(1).collect::<PathBuf>();
        if suffix.as_os_str().is_empty() {
            continue;
        }
        let Some(first) = suffix
            .components()
            .next()
            .and_then(|c| c.as_os_str().to_str())
        else {
            continue;
        };
        if first == "docs" || first.starts_with("LICENSE") || first == "README.md" {
            continue;
        }
        let target = destination.join(&suffix);
        let mode = entry.unix_mode().unwrap_or(0);
        if (mode & 0o170000) == 0o120000 {
            return Err("Windows 包包含符号链接".into());
        }
        if entry.is_dir() {
            fs::create_dir_all(&target).map_err(|e| format!("创建解包目录失败：{e}"))?;
        } else {
            unpacked = unpacked.saturating_add(entry.size());
            if unpacked > MAX_UNPACKED {
                return Err("历史包解压体积超限".into());
            }
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("创建解包目录失败：{e}"))?;
            }
            let mut output = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&target)
                .map_err(|e| format!("创建解包文件失败：{e}"))?;
            std::io::copy(&mut entry, &mut output)
                .map_err(|e| format!("解压 Windows 文件失败：{e}"))?;
        }
    }
    let executable = destination.join("piggy.exe");
    if !executable.is_file() {
        return Err("Windows 历史包缺少 piggy.exe".into());
    }
    Ok(executable)
}

fn validate_archive_path(path: &Path) -> Result<(), String> {
    if path
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err("历史包包含不安全路径".into());
    }
    Ok(())
}

fn restrict_environment(command: &mut Command) {
    command.env_clear();
    #[cfg(target_os = "linux")]
    const ALLOWED: &[&str] = &[
        "HOME",
        "PATH",
        "LANG",
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "XAUTHORITY",
        "XDG_RUNTIME_DIR",
        "XDG_SESSION_TYPE",
        "DBUS_SESSION_BUS_ADDRESS",
        "PIGGY_BACKEND",
    ];
    #[cfg(target_os = "windows")]
    const ALLOWED: &[&str] = &[
        "PATH",
        "SystemRoot",
        "WINDIR",
        "USERPROFILE",
        "APPDATA",
        "LOCALAPPDATA",
        "TEMP",
        "TMP",
        "USERNAME",
        "USERDOMAIN",
        "HOMEDRIVE",
        "HOMEPATH",
    ];
    for key in ALLOWED {
        if let Some(value) = std::env::var_os(key) {
            command.env(key, value);
        }
    }
    #[cfg(target_os = "linux")]
    for (key, value) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("LC_") {
            command.env(key, value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_versions_are_exact_and_accept_optional_v_prefix() {
        assert!(supported("0.1.0"));
        assert!(supported("v0.1.0"));
        assert!(supported("0.1.2"));
        assert!(supported("v0.1.2"));
        assert!(!supported("0.1.1"));
        assert!(!supported("../0.1.2"));
        assert!(!supported(""));
    }

    #[test]
    fn cancelled_history_launch_does_not_prepare_or_spawn() {
        let dir = tempfile::tempdir().unwrap();
        let cancel = AtomicBool::new(true);
        assert_eq!(
            launch("0.1.0", dir.path(), &cancel).unwrap_err(),
            super::super::DOWNLOAD_CANCELLED
        );
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn bad_archive_hash_and_size_are_rejected() {
        let mut bytes = Vec::new();
        let artifact = Artifact {
            name: "test",
            size: 5,
            sha256: "0000000000000000000000000000000000000000000000000000000000000000",
        };
        assert!(
            stream_verified(
                &mut b"wrong".as_slice(),
                &mut bytes,
                &artifact,
                &AtomicBool::new(false)
            )
            .is_err()
        );
        let artifact = Artifact {
            name: "test",
            size: 4,
            sha256: "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824",
        };
        assert!(
            stream_verified(
                &mut b"wrong".as_slice(),
                &mut Vec::new(),
                &artifact,
                &AtomicBool::new(false)
            )
            .is_err()
        );
    }

    #[test]
    fn snapshot_excludes_updater_state_and_never_changes_source() {
        let source = tempfile::tempdir().unwrap();
        let target = tempfile::tempdir().unwrap();
        fs::write(source.path().join("state.json"), b"legacy").unwrap();
        fs::write(source.path().join("piggy.update.pub"), b"secret").unwrap();
        fs::create_dir(source.path().join("updates")).unwrap();
        fs::write(source.path().join("updates/current.json"), b"pointer").unwrap();
        copy_progress(source.path(), target.path()).unwrap();
        assert_eq!(
            fs::read(source.path().join("state.json")).unwrap(),
            b"legacy"
        );
        assert_eq!(
            fs::read(target.path().join("state.json")).unwrap(),
            b"legacy"
        );
        assert!(!target.path().join("piggy.update.pub").exists());
        assert!(!target.path().join("updates").exists());
    }

    #[cfg(target_os = "linux")]
    #[ignore = "uses the real v0.1.2 release archive as an offline integration fixture"]
    #[test]
    fn real_release_archive_verifies_and_extracts_without_execution() {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../output");
        let artifact = &RELEASES[1].linux;
        let archive = base.join("v0.1.2-release").join(artifact.name);
        verify_archive(&archive, artifact).unwrap();
        let destination = tempfile::tempdir().unwrap();
        let executable = unpack_verified(&archive, artifact, destination.path()).unwrap();
        assert!(executable.is_file());
        assert!(destination.path().join("libexec/piggy-scene").is_file());
        assert!(!destination.path().join("docs").exists());
    }
}
