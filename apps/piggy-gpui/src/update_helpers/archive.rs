//! Safe extraction and installation for signed release archives.
use std::{
    fs, io,
    path::{Component, Path, PathBuf},
};

const REQUIRED: &[&str] = &[
    "piggy",
    "piggy-room",
    "libexec/piggy-scene",
    "README.md",
    "LICENSE",
    "LICENSE-ASSETS.md",
    "LICENSE-noto-emoji.txt",
    "LICENSE-NOTO-COLOR-EMOJI",
    "piggy.update.pub",
    "assets/pig.png",
    "assets/wardrobe/manifest.json",
    "assets/extensions/farm/bg-big-day-sunny.webp",
    "assets/extensions/farm/ui-big-toolbar.webp",
    "assets/extensions/farm/big-plot-dry.webp",
    "assets/extensions/mine/ui-main.webp",
    "assets/extensions/mine/tool-cart.webp",
    "libexec/assets/NotoSansSC-subset.ttf",
];
const ROOT_ITEMS: &[&str] = &[
    "piggy",
    "piggy.exe",
    "piggy-room",
    "piggy-room.exe",
    "libexec",
    "assets",
    "docs",
    "README.md",
    "LICENSE",
    "LICENSE-ASSETS.md",
    "LICENSE-noto-emoji.txt",
    "LICENSE-NOTO-COLOR-EMOJI",
    "piggy.update.pub",
];

fn safe_version(version: &str) -> Result<&str, String> {
    if !version.starts_with(|c: char| c.is_ascii_digit())
        || version.ends_with('.')
        || version.contains("..")
        || !version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b))
    {
        return Err("不安全的版本号".into());
    }
    Ok(version)
}
fn link_or_junction(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return true;
        }
    }
    meta.file_type().is_symlink()
}

fn reject_link_ancestors(path: &Path) -> Result<(), String> {
    let mut current = PathBuf::new();
    for component in path.components() {
        current.push(component.as_os_str());
        match fs::symlink_metadata(&current) {
            Ok(meta) if link_or_junction(&meta) => {
                return Err(format!(
                    "拒绝通过链接路径操作更新目录：{}",
                    current.display()
                ));
            }
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(())
}
fn reject_tree_links(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(path).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let ty = fs::symlink_metadata(entry.path()).map_err(|e| e.to_string())?;
        if link_or_junction(&ty) {
            return Err(format!("暂存目录包含链接：{}", entry.path().display()));
        }
        if ty.is_dir() {
            reject_tree_links(&entry.path())?;
        }
    }
    Ok(())
}

fn safe_relative(name: &str) -> Result<PathBuf, String> {
    if name.contains('\0')
        || name.contains('\\')
        || name.starts_with('/')
        || name.contains(':')
        || name.is_empty()
        || name.trim_end_matches('/').split('/').any(|part| {
            let stem = part.split('.').next().unwrap_or("").to_ascii_uppercase();
            part.is_empty()
                || part.ends_with(['.', ' '])
                || matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
                || (stem.len() == 4
                    && stem.as_bytes()[3].is_ascii_digit()
                    && (stem.starts_with("LPT") || stem.starts_with("COM")))
        })
    {
        return Err(format!("压缩包含不安全路径：{name}"));
    }
    let path = Path::new(name);
    if path
        .components()
        .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err(format!("压缩包含不安全路径：{name}"));
    }
    if path.components().any(|c| {
        c.as_os_str()
            .to_string_lossy()
            .eq_ignore_ascii_case("save-data")
    }) {
        return Err("更新包不能包含 save-data".into());
    }
    Ok(path.to_path_buf())
}

fn member_path(
    name: &str,
    version: &str,
    platform: &str,
    directory: bool,
) -> Result<PathBuf, String> {
    let path = safe_relative(name)?;
    let prefix = format!("piggy-{version}-{platform}-x86_64");
    let rest = path
        .strip_prefix(prefix)
        .map_err(|_| "压缩包根目录与发布版本或平台不符")?;
    if rest.as_os_str().is_empty() && directory {
        return Ok(PathBuf::new());
    }
    let first = rest.components().next().ok_or("压缩包根目录不是文件")?;
    if !ROOT_ITEMS.contains(&first.as_os_str().to_string_lossy().as_ref()) {
        return Err(format!("不受管理的更新文件：{name}"));
    }
    Ok(rest.to_owned())
}

fn write_member(root: &Path, path: &Path, dir: bool, reader: &mut impl io::Read) -> io::Result<()> {
    let dest = root.join(path);
    if dir {
        return fs::create_dir_all(dest);
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut out = fs::File::create_new(dest)?;
    io::copy(reader, &mut out)?;
    Ok(())
}

fn validate_tree(stage: &Path, windows: bool) -> Result<(), String> {
    for required in REQUIRED {
        let name = if windows
            && (*required == "piggy"
                || *required == "piggy-room"
                || *required == "libexec/piggy-scene")
        {
            format!("{required}.exe")
        } else {
            (*required).to_string()
        };
        if !stage.join(name).is_file() {
            return Err(format!("更新包缺少必需文件：{required}"));
        }
    }
    for dir in ["assets/extensions/farm", "assets/extensions/mine"] {
        if !stage.join(dir).is_dir() {
            return Err(format!("更新包缺少目录：{dir}"));
        }
    }
    Ok(())
}

/// Extract an archive whose signature, length, and digest were already verified.
pub(crate) fn stage_verified_archive(
    archive: &Path,
    install: &Path,
    version: &str,
) -> Result<PathBuf, String> {
    safe_version(version)?;
    let root = install.join(".piggy-update-staging").join(version);
    reject_link_ancestors(&root)?;
    if root.exists() {
        fs::remove_dir_all(&root).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    #[cfg(target_os = "windows")]
    let extracted = extract_zip(archive, &root, version);
    #[cfg(target_os = "linux")]
    let extracted = extract_tar(archive, &root, version);
    let result = extracted.and_then(|_| {
        validate_tree(&root, cfg!(windows))?;
        #[cfg(target_os = "linux")]
        for name in ["piggy", "piggy-room", "libexec/piggy-scene"] {
            use std::os::unix::fs::PermissionsExt;
            let path = root.join(name);
            let mut perms = fs::metadata(&path)
                .map_err(|e| e.to_string())?
                .permissions();
            perms.set_mode(0o755);
            fs::set_permissions(path, perms).map_err(|e| e.to_string())?;
        }
        Ok(())
    });
    if let Err(e) = result {
        let _ = fs::remove_dir_all(&root);
        return Err(e);
    }
    Ok(root)
}

#[cfg(any(target_os = "windows", test))]
fn extract_zip(archive: &Path, root: &Path, version: &str) -> Result<(), String> {
    let file = fs::File::open(archive).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let dir = entry.is_dir();
        if let Some(mode) = entry.unix_mode() {
            let kind = mode & 0o170000;
            if kind != 0 && kind != if dir { 0o040000 } else { 0o100000 } {
                return Err("拒绝压缩包链接或特殊文件".into());
            }
        }
        if entry.name_raw().contains(&0) {
            return Err("文件名含 NUL".into());
        }
        let name = member_path(
            &entry.name().map_err(|e| e.to_string())?,
            version,
            "windows",
            dir,
        )?;
        write_member(root, &name, dir, &mut entry).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn extract_tar(archive: &Path, root: &Path, version: &str) -> Result<(), String> {
    let file = fs::File::open(archive).map_err(|e| e.to_string())?;
    for entry in tar::Archive::new(flate2::read::GzDecoder::new(file))
        .entries()
        .map_err(|e| e.to_string())?
    {
        let mut entry = entry.map_err(|e| e.to_string())?;
        let ty = entry.header().entry_type();
        if !ty.is_file() && !ty.is_dir() {
            return Err("拒绝压缩包链接或特殊文件".into());
        }
        let raw = entry.path_bytes();
        let path = std::str::from_utf8(&raw).map_err(|_| "路径不是 UTF-8")?;
        let name = member_path(path, version, "linux", ty.is_dir())?;
        write_member(root, &name, ty.is_dir(), &mut entry).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Apply a staged release. The caller must stop this process' child services before invoking.
pub(crate) fn apply_staged(install: &Path, version: &str) -> Result<(), String> {
    safe_version(version)?;
    let staged = install.join(".piggy-update-staging").join(version);
    reject_link_ancestors(&staged)?;
    reject_tree_links(&staged)?;
    validate_tree(&staged, cfg!(windows))?;
    apply_tree(install, &staged, version)
}

mod apply;
use apply::apply_tree;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_hostile_paths_and_save_data_case_variants() {
        for name in [
            "../piggy",
            "/etc/passwd",
            "C:/evil",
            "a\\b",
            "save-data/a",
            "Save-Data/x",
            "SAVE-DATA/x",
            "a\0b",
        ] {
            assert!(safe_relative(name).is_err(), "accepted {name:?}");
        }
        assert!(safe_version("../1").is_err());
    }
    #[test]
    fn allows_only_release_roots_and_single_root_strip() {
        let check = |name, dir| member_path(name, "1.2", "linux", dir);
        assert_eq!(
            check("piggy-1.2-linux-x86_64/piggy", false).unwrap(),
            Path::new("piggy")
        );
        assert!(check("piggy-1.2-linux-x86_64/", true).is_ok());
        for name in [
            "piggy",
            "piggy-1.2-windows-x86_64/assets/x",
            "piggy-1.2-linux-x86_64/unknown",
            "piggy-1.2-linux-x86_64/assets/../x",
            "piggy-1.2-linux-x86_64/assets/C:/file",
        ] {
            assert!(check(name, false).is_err());
        }
        assert!(safe_version("..").is_err());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn successful_exchange_keeps_save_data_and_unmanaged_files() {
        use std::os::unix::fs::PermissionsExt;
        let temp = tempfile::tempdir().unwrap();
        let install = temp.path();
        fs::create_dir_all(install.join("save-data")).unwrap();
        fs::write(install.join("save-data/slot.json"), b"user save").unwrap();
        fs::write(install.join("unmanaged.txt"), b"keep").unwrap();
        let staged = install.join("stage");
        fs::create_dir_all(&staged).unwrap();
        let executable = staged.join("piggy");
        fs::write(&executable, b"#!/bin/sh\nexit 0\n").unwrap();
        fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
        apply_tree(install, &staged, "test").unwrap();
        assert_eq!(
            fs::read(install.join("save-data/slot.json")).unwrap(),
            b"user save"
        );
        assert_eq!(fs::read(install.join("unmanaged.txt")).unwrap(), b"keep");
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn tar_extractor_rejects_links_and_extracts_release_root() {
        use flate2::{Compression, write::GzEncoder};
        let temp = tempfile::tempdir().unwrap();
        let archive = temp.path().join("release.tar.gz");
        let encoder = GzEncoder::new(fs::File::create(&archive).unwrap(), Compression::default());
        let mut tar = tar::Builder::new(encoder);
        let mut header = tar::Header::new_gnu();
        header.set_size(4);
        header.set_mode(0o644);
        header.set_cksum();
        tar.append_data(&mut header, "piggy-1.2-linux-x86_64/piggy", &b"test"[..])
            .unwrap();
        let mut link = tar::Header::new_gnu();
        link.set_entry_type(tar::EntryType::Symlink);
        link.set_link_name("../../outside").unwrap();
        link.set_size(0);
        link.set_mode(0o777);
        link.set_cksum();
        tar.append_data(&mut link, "piggy-1.2-linux-x86_64/assets/link", io::empty())
            .unwrap();
        tar.into_inner().unwrap().finish().unwrap();
        let root = temp.path().join("stage");
        fs::create_dir_all(&root).unwrap();
        assert!(extract_tar(&archive, &root, "1.2").is_err());
        assert!(!temp.path().join("outside").exists());
        assert!(root.join("piggy").is_file());
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn portable_tar_root_permissions_and_full_exchange_preserve_saves() {
        use std::os::unix::fs::PermissionsExt;
        let temp = tempfile::tempdir().unwrap();
        let install = temp.path().join("install");
        let source = temp.path().join("release");
        for name in REQUIRED {
            let file = source.join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(
                file,
                if *name == "piggy" {
                    "#!/bin/sh\nexit 0\n"
                } else {
                    "new"
                },
            )
            .unwrap();
        }
        let archive = temp.path().join("package.tar.gz");
        let encoder = flate2::write::GzEncoder::new(
            fs::File::create(&archive).unwrap(),
            flate2::Compression::fast(),
        );
        let mut bundle = tar::Builder::new(encoder);
        bundle
            .append_dir_all("piggy-1.2.3-rc.1-linux-x86_64", &source)
            .unwrap();
        bundle.into_inner().unwrap().finish().unwrap();
        fs::create_dir_all(install.join("save-data")).unwrap();
        fs::create_dir_all(install.join("assets")).unwrap();
        fs::write(install.join("assets/obsolete"), "obsolete").unwrap();
        fs::write(install.join("piggy.install.ini"), "installed").unwrap();
        fs::write(install.join("piggy.save.json"), "user save").unwrap();
        fs::write(install.join("save-data/slot"), "mine").unwrap();
        fs::write(install.join("piggy"), "old").unwrap();
        let staged = stage_verified_archive(&archive, &install, "1.2.3-rc.1").unwrap();
        for name in ["piggy", "piggy-room", "libexec/piggy-scene"] {
            assert_eq!(
                fs::metadata(staged.join(name))
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o755
            );
        }
        apply_staged(&install, "1.2.3-rc.1").unwrap();
        assert_eq!(fs::read(install.join("save-data/slot")).unwrap(), b"mine");
        assert_eq!(
            fs::read(install.join("libexec/piggy-scene")).unwrap(),
            b"new"
        );
        assert!(!install.join("assets/obsolete").exists());
        for file in [
            "assets/wardrobe/manifest.json",
            "assets/extensions/farm/bg-big-day-sunny.webp",
            "piggy-room",
            "piggy.update.pub",
        ] {
            assert_eq!(fs::read(install.join(file)).unwrap(), b"new");
        }
        assert_eq!(
            fs::read(install.join("piggy.install.ini")).unwrap(),
            b"installed"
        );
        assert_eq!(
            fs::read(install.join("piggy.save.json")).unwrap(),
            b"user save"
        );
        assert!(!staged.exists());
    }

    #[test]
    fn zip_extracts_all_required_windows_payload_files() {
        use std::io::Write;
        let tmp = tempfile::tempdir().unwrap();
        let archive = tmp.path().join("release.zip");
        let mut zip = zip::ZipWriter::new(fs::File::create(&archive).unwrap());
        for file in REQUIRED {
            let suffix = if matches!(*file, "piggy" | "piggy-room" | "libexec/piggy-scene") {
                ".exe"
            } else {
                ""
            };
            zip.start_file(
                format!("piggy-1.2.3-windows-x86_64/{file}{suffix}"),
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
            zip.write_all(b"new").unwrap();
        }
        zip.finish().unwrap();
        let root = tmp.path().join("stage");
        extract_zip(&archive, &root, "1.2.3").unwrap();
        validate_tree(&root, true).unwrap();
    }

    #[test]
    fn zip_extractor_rejects_traversal_and_extracts_release_root() {
        let temp = tempfile::tempdir().unwrap();
        let archive = temp.path().join("release.zip");
        let file = fs::File::create(&archive).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        zip.start_file(
            "piggy-1.2-windows-x86_64/piggy.exe",
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
        use std::io::Write;
        zip.write_all(b"test").unwrap();
        zip.start_file("../outside", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"bad").unwrap();
        zip.finish().unwrap();
        let root = temp.path().join("stage");
        fs::create_dir_all(&root).unwrap();
        assert!(extract_zip(&archive, &root, "1.2").is_err());
        assert!(!temp.path().join("outside").exists());
    }
}
