use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, RwLock};

use gpui::RenderImage;

static CACHE: OnceLock<RwLock<HashMap<String, Arc<RenderImage>>>> = OnceLock::new();

fn roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(path) = std::env::var_os("PIGGY_EXTENSIONS_DIR") {
        roots.push(PathBuf::from(path));
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        roots.push(parent.join("assets/extensions"));
        roots.push(parent.join("libexec/extensions"));
    }
    if let Ok(cwd) = std::env::current_dir() {
        roots.push(cwd.join("assets/extensions"));
    }
    // Keep development builds independent from the caller's working directory.
    // Release packages resolve through the executable roots above, while a
    // `cargo run`/`cargo test` binary can still use the checked-in assets.
    roots.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/extensions"));
    roots
}

fn asset_path(key: &str) -> Option<PathBuf> {
    let relative = Path::new(key);
    if relative.is_absolute()
        || relative
            .components()
            .any(|part| matches!(part, std::path::Component::ParentDir))
    {
        eprintln!("[ext-art] rejected unsafe asset key: {key}");
        return None;
    }
    let candidates: Vec<PathBuf> = roots()
        .into_iter()
        .map(|root| root.join(relative))
        .collect();
    if let Some(path) = candidates.iter().find(|path| path.is_file()) {
        return Some(path.clone());
    }
    eprintln!(
        "[ext-art] asset not found: {key}; searched {}",
        candidates
            .iter()
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );
    None
}

fn decode(bytes: &[u8], key: &str) -> Option<image::RgbaImage> {
    let decoded = match image::load_from_memory(bytes) {
        Ok(image) => image.into_rgba8(),
        Err(error) => {
            eprintln!("[ext-art] failed to decode {key}: {error}");
            return None;
        }
    };
    let mut rgba = decoded;
    for pixel in rgba.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    Some(rgba)
}

/// Load a bundled or installed extension WebP by relative path, such as `farm/bg.webp`.
pub(crate) fn load(key: &str) -> Option<Arc<RenderImage>> {
    match CACHE.get_or_init(Default::default).read() {
        Ok(cache) => {
            if let Some(image) = cache.get(key).cloned() {
                return Some(image);
            }
        }
        Err(error) => {
            eprintln!("[ext-art] image cache is poisoned for {key}: {error}");
            return None;
        }
    }
    let path = asset_path(key)?;
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!("[ext-art] failed to read {}: {error}", path.display());
            return None;
        }
    };
    let rgba = decode(&bytes, key)?;
    let image = Arc::new(RenderImage::new(vec![image::Frame::new(rgba)]));
    match CACHE.get_or_init(Default::default).write() {
        Ok(mut cache) => {
            cache.insert(key.to_owned(), image.clone());
        }
        Err(error) => {
            eprintln!("[ext-art] image cache is poisoned for {key}: {error}");
            return None;
        }
    }
    Some(image)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_extension_asset_decodes_to_rgba() {
        let path = asset_path("mine/bg.webp").expect("bundled mine background");
        let bytes = std::fs::read(path).expect("read bundled mine background");
        let image = decode(&bytes, "mine/bg.webp").expect("decode bundled mine background");
        assert!(!image.is_empty());
        assert!(image.width() > 0);
        assert!(image.height() > 0);
        assert_eq!(image.len() % 4, 0);
    }

    #[test]
    fn bundled_extension_asset_loads_into_render_image() {
        assert!(load("farm/bg-big-day-sunny.webp").is_some());
    }

    #[test]
    fn asset_keys_cannot_escape_extension_roots() {
        assert!(asset_path("../farm/bg.webp").is_none());
        assert!(asset_path("/farm/bg.webp").is_none());
    }
}
