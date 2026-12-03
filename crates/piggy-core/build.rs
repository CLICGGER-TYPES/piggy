use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let version_path = manifest_dir.join("../../VERSION");
    let version = fs::read_to_string(&version_path)
        .unwrap_or_else(|error| panic!("读取 {} 失败：{error}", version_path.display()))
        .trim()
        .to_string();
    assert!(!version.is_empty(), "VERSION 不能为空");
    println!("cargo:rustc-env=PIGGY_VERSION={version}");
    println!("cargo:rerun-if-changed={}", version_path.display());
}
