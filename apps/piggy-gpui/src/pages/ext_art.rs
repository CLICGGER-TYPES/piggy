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
    roots
}

fn asset_path(key: &str) -> Option<PathBuf> {
    let relative = Path::new(key);
    if relative.is_absolute()
        || relative
            .components()
            .any(|part| matches!(part, std::path::Component::ParentDir))
    {
        return None;
    }
    roots()
        .into_iter()
        .map(|root| root.join(relative))
        .find(|path| path.is_file())
}

/// Load a bundled or installed extension WebP by relative path, such as `farm/bg.webp`.
pub(crate) fn load(key: &str) -> Option<Arc<RenderImage>> {
    if let Some(image) = CACHE
        .get_or_init(Default::default)
        .read()
        .ok()?
        .get(key)
        .cloned()
    {
        return Some(image);
    }
    let bytes = std::fs::read(asset_path(key)?).ok()?;
    let decoded = image::load_from_memory(&bytes).ok()?.into_rgba8();
    let mut rgba = decoded;
    for pixel in rgba.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    let image = Arc::new(RenderImage::new(vec![image::Frame::new(rgba)]));
    CACHE
        .get()?
        .write()
        .ok()?
        .insert(key.to_owned(), image.clone());
    Some(image)
}
