//! Bundled idle art for the thirteen skins that ship a real illustration.
//!
//! GPUI 0.2 can only draw an image from a filesystem path, so the PNG is
//! written once into the user cache directory and then loaded from there.
//! Skins without art return `None` and the caller keeps its emoji fallback.

use std::path::PathBuf;

fn bytes(key: &str) -> Option<&'static [u8]> {
    Some(match key {
        "default" => include_bytes!("../../assets/pigs/base/piglet.png"),
        "mint" => include_bytes!("../../assets/pigs/skins/skin-mint/idle.png"),
        "chef" => include_bytes!("../../assets/pigs/skins/career-chef/idle.png"),
        "astronaut" => include_bytes!("../../assets/pigs/skins/career-astronaut/idle.png"),
        "detective" => include_bytes!("../../assets/pigs/skins/skin-detective/idle.png"),
        "angel" => include_bytes!("../../assets/pigs/skins/skin-angel/idle.png"),
        "pirate" => include_bytes!("../../assets/pigs/skins/skin-pirate/idle.png"),
        "wizard" => include_bytes!("../../assets/pigs/skins/skin-wizard/idle.png"),
        "postman" => include_bytes!("../../assets/pigs/skins/skin-postman/idle.png"),
        "gardener" => include_bytes!("../../assets/pigs/skins/skin-gardener/idle.png"),
        "raincoat" => include_bytes!("../../assets/pigs/skins/skin-raincoat/idle.png"),
        "painter" => include_bytes!("../../assets/pigs/skins/skin-painter/idle.png"),
        "firefighter" => {
            include_bytes!("../../assets/pigs/skins/skin-firefighter/idle.png")
        }
        "musician" => include_bytes!("../../assets/pigs/skins/skin-musician/idle.png"),
        _ => return None,
    })
}

pub(crate) fn art_path(key: &str) -> Option<PathBuf> {
    let bytes = bytes(key)?;
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("piggy").join("skin-art");
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join(format!("{key}.png"));
    let stale = std::fs::metadata(&path)
        .map(|meta| meta.len() != bytes.len() as u64)
        .unwrap_or(true);
    if stale {
        std::fs::write(&path, bytes).ok()?;
    }
    Some(path)
}
