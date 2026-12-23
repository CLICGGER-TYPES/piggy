use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("读取 {} 失败：{error}", path.display()))
}

fn collect_rs(dir: &Path, out: &mut String) {
    for entry in fs::read_dir(dir).expect("read_dir") {
        let entry = entry.expect("dir entry");
        let path = entry.path();
        if path.is_dir() {
            collect_rs(&path, out);
        } else if path.extension().and_then(|value| value.to_str()) == Some("rs") {
            out.push_str(&read(&path));
            out.push('\n');
        }
    }
}

fn section_version(text: &str, section: &str) -> Option<String> {
    let header = format!("[{section}]");
    let mut in_section = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_section = line == header;
            continue;
        }
        if in_section && let Some(value) = line.strip_prefix("version = ") {
            return Some(value.trim().trim_matches('"').to_string());
        }
    }
    None
}

#[test]
fn version_is_single_source_across_package_display_logs_and_update_check() {
    let root = repo_root();
    let file_version = read(&root.join("VERSION")).trim().to_string();
    assert_eq!(file_version, env!("CARGO_PKG_VERSION"));
    assert_eq!(file_version, piggy_core::VERSION);

    let cargo = read(&root.join("Cargo.toml"));
    assert_eq!(
        section_version(&cargo, "workspace.package").as_deref(),
        Some(file_version.as_str())
    );
    for manifest in ["apps/piggy-gpui/Cargo.toml", "crates/piggy-core/Cargo.toml"] {
        assert!(
            read(&root.join(manifest)).contains("version.workspace = true"),
            "{manifest} 应继承 workspace 版本"
        );
    }
    let scene = read(&root.join("apps/piggy-scene/Cargo.toml"));
    assert_eq!(
        section_version(&scene, "package").as_deref(),
        Some(file_version.as_str()),
        "piggy-scene 版本必须与 VERSION 一致"
    );

    let version_script = read(&root.join("scripts/version.sh"));
    assert!(version_script.contains("VERSION_FILE"));
    for script in ["scripts/package-linux.sh", "scripts/release-stable.sh"] {
        assert!(
            read(&root.join(script)).contains("scripts/version.sh"),
            "{script} 必须读取 scripts/version.sh"
        );
    }

    let mut app_source = String::new();
    collect_rs(&root.join("apps/piggy-gpui/src"), &mut app_source);
    assert!(
        app_source.contains("format!(\"v{}\", piggy_core::VERSION)"),
        "Home 版本显示必须用 VERSION"
    );
    assert!(
        app_source.contains("\"version\": piggy_core::VERSION"),
        "诊断日志必须写 VERSION"
    );
    assert!(
        app_source.contains("check_manifest(&bytes, piggy_core::VERSION)"),
        "更新检查必须用 VERSION"
    );
    let save = read(&root.join("crates/piggy-core/src/save/mod.rs"));
    assert!(save.contains("app_version: crate::VERSION.to_string()"));

    let manifest = |v: &str| {
        serde_json::json!({
        "version": v,"url":"piggy.zip","kind":"archive","size":1,"sha256":"a".repeat(64),"signature":"a".repeat(128),
        "channel": if v.contains('-') {"prerelease"} else {"stable"}, "tag":format!("v{v}")
    }).to_string()
    };
    let same = manifest(&file_version);
    assert!(
        piggy_core::update::check_manifest(same.as_bytes(), piggy_core::VERSION)
            .unwrap()
            .is_none()
    );
    let newer = manifest("99.0.0");
    assert_eq!(
        piggy_core::update::check_manifest(newer.as_bytes(), piggy_core::VERSION)
            .unwrap()
            .unwrap()
            .version,
        "99.0.0"
    );
}
