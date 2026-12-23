//! Shared wardrobe data and compatibility helpers.
use serde::{Deserialize, Serialize};
mod classic;
mod import;
mod shop;
pub use classic::{classic_key, classic_slots, migrate_classic_wardrobe};
pub use import::{MAX_WARDROBE_ZIP_BYTES, import_wardrobe_zip};
pub use shop::{WardrobeBlindBoxResult, WardrobeBundleOffer, WardrobePurchase, WardrobeShopError};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fs,
    io::Cursor,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum WardrobeSlot {
    Back,
    Base,
    Outfit,
    Face,
    Head,
    Prop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WardrobeRarity {
    Common,
    Rare,
    Epic,
    Limited,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WardrobeSource {
    Free,
    Shop,
    BlindBox,
    Career,
    Extension,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WardrobePartMeta {
    pub id: String,
    pub slot: WardrobeSlot,
    pub label: String,
    pub theme: String,
    pub rarity: WardrobeRarity,
    pub source: WardrobeSource,
    pub price: u32,
    pub asset: String,
    pub blink_asset: Option<String>,
}
impl Default for WardrobePartMeta {
    fn default() -> Self {
        Self {
            id: String::new(),
            slot: WardrobeSlot::Base,
            label: String::new(),
            theme: String::new(),
            rarity: WardrobeRarity::Common,
            source: WardrobeSource::Free,
            price: 0,
            asset: String::new(),
            blink_asset: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct WardrobePreset {
    pub id: String,
    pub label: String,
    pub theme: String,
    pub description: String,
    pub slots: BTreeMap<WardrobeSlot, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SavedWardrobeOutfit {
    pub id: String,
    pub label: String,
    pub slots: BTreeMap<WardrobeSlot, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WardrobeState {
    pub active: bool,
    pub equipped: BTreeMap<WardrobeSlot, String>,
    pub unlocked_parts: BTreeSet<String>,
    pub saved_outfits: Vec<SavedWardrobeOutfit>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub purchase_history: Vec<WardrobePurchase>,
    #[serde(default)]
    pub blindbox_draws: u32,
    #[serde(default)]
    pub ownership_migrated: bool,
}
impl Default for WardrobeState {
    fn default() -> Self {
        Self {
            active: false,
            equipped: BTreeMap::from([(WardrobeSlot::Base, "peach".into())]),
            unlocked_parts: BTreeSet::from(["peach".into()]),
            saved_outfits: Vec::new(),
            purchase_history: Vec::new(),
            blindbox_draws: 0,
            ownership_migrated: true,
        }
    }
}
impl WardrobeState {
    pub fn normalize(&mut self) {
        self.equipped
            .entry(WardrobeSlot::Base)
            .or_insert_with(|| "peach".into());
        if self.unlocked_parts.is_empty() {
            self.unlocked_parts.insert("peach".into());
        }
        if !self.ownership_migrated {
            self.unlocked_parts.extend(self.equipped.values().cloned());
            self.ownership_migrated = true;
        }
    }
    pub fn unlock_part(&mut self, part: &WardrobePartMeta) -> bool {
        self.unlocked_parts.insert(part.id.clone())
    }
    pub fn unlock_parts<'a>(
        &mut self,
        parts: impl IntoIterator<Item = &'a WardrobePartMeta>,
    ) -> usize {
        parts
            .into_iter()
            .filter(|part| self.unlock_part(part))
            .count()
    }
    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct WardrobeManifest {
    pub version: u32,
    pub canvas: [u32; 2],
    pub parts: Vec<WardrobePartMeta>,
    pub presets: Vec<WardrobePreset>,
}

#[derive(Debug, Clone, Default)]
pub struct WardrobeCatalog {
    pub parts: BTreeMap<String, WardrobePartMeta>,
    pub presets: Vec<WardrobePreset>,
    pub pack_names: Vec<String>,
    asset_roots: BTreeMap<String, PathBuf>,
}
impl WardrobeCatalog {
    /// Check entitlement separately from composition, which also draws shop previews.
    pub fn can_wear(&self, state: &WardrobeState) -> bool {
        state.equipped.contains_key(&WardrobeSlot::Base)
            && state.equipped.iter().all(|(slot, id)| {
                self.parts.get(id).is_some_and(|part| {
                    part.slot == *slot
                        && (part.source == WardrobeSource::Free
                            || state.unlocked_parts.contains(id))
                })
            })
    }

    pub fn unlock_free_parts(&self, state: &mut WardrobeState) {
        state.normalize();
        for part in self
            .parts
            .values()
            .filter(|p| p.source == WardrobeSource::Free)
        {
            state.unlocked_parts.insert(part.id.clone());
        }
    }
}

pub fn resolve_wardrobe_dir() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("PIGGY_WARDROBE_DIR")
        .map(PathBuf::from)
        .filter(|p| p.join("manifest.json").is_file())
    {
        return Some(path);
    }
    let exe = std::env::current_exe().unwrap_or_default();
    let mut candidates = Vec::new();
    for ancestor in exe.ancestors().skip(1).take(5) {
        candidates.push(ancestor.join("assets/wardrobe"));
        candidates.push(ancestor.join("libexec/wardrobe"));
    }
    if let Ok(cwd) = std::env::current_dir() {
        for ancestor in cwd.ancestors().take(6) {
            candidates.push(ancestor.join("assets/wardrobe"));
        }
    }
    candidates
        .into_iter()
        .find(|p| p.join("manifest.json").is_file())
}

pub fn load_official_wardrobe_catalog() -> WardrobeCatalog {
    let mut catalog = WardrobeCatalog::default();
    if let Some(root) = resolve_wardrobe_dir() {
        load_manifest_dir(&root, &mut catalog, true);
    }
    catalog
}

pub fn load_wardrobe_catalog(save_root: &Path) -> WardrobeCatalog {
    let mut catalog = load_official_wardrobe_catalog();
    let packs = save_root.join("wardrobe-packs");
    if let Ok(entries) = fs::read_dir(packs) {
        let mut dirs = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect::<Vec<_>>();
        dirs.sort();
        for dir in dirs {
            let before = (catalog.parts.len(), catalog.presets.len());
            load_manifest_dir(&dir, &mut catalog, false);
            if catalog.parts.len() > before.0 || catalog.presets.len() > before.1 {
                catalog.pack_names.push(
                    dir.file_name()
                        .and_then(|x| x.to_str())
                        .unwrap_or_default()
                        .to_owned(),
                );
            }
        }
    }
    catalog
}
fn load_manifest_dir(dir: &Path, catalog: &mut WardrobeCatalog, allow_override: bool) {
    let Some(path) = safe_asset_path(dir, "manifest.json") else {
        return;
    };
    let Ok(meta) = fs::metadata(&path) else {
        return;
    };
    if !meta.is_file() || meta.len() > 1_048_576 {
        return;
    }
    let Ok(bytes) = fs::read(&path) else {
        return;
    };
    let Ok(manifest) = serde_json::from_slice::<WardrobeManifest>(&bytes) else {
        return;
    };
    if manifest.version != 1 || manifest.canvas != [256, 256] {
        return;
    }
    for part in manifest.parts {
        if part.id.is_empty()
            || part.id.len() > 96
            || (!allow_override && catalog.parts.contains_key(&part.id))
            || part.label.len() > 128
            || part.theme.len() > 96
            || part.asset.len() > 512
            || part.blink_asset.as_ref().is_some_and(|p| p.len() > 512)
            || !safe_relative(&part.asset)
            || part
                .blink_asset
                .as_deref()
                .is_some_and(|p| !safe_relative(p))
        {
            continue;
        }
        catalog
            .asset_roots
            .insert(part.id.clone(), dir.to_path_buf());
        catalog.parts.insert(part.id.clone(), part);
    }
    for preset in manifest.presets {
        let valid = !preset.id.is_empty()
            && preset.id.len() <= 96
            && preset.label.len() <= 128
            && preset.theme.len() <= 96
            && preset.slots.contains_key(&WardrobeSlot::Base)
            && preset
                .slots
                .iter()
                .all(|(slot, id)| catalog.parts.get(id).is_some_and(|part| part.slot == *slot));
        if valid && !catalog.presets.iter().any(|entry| entry.id == preset.id) {
            catalog.presets.push(preset);
        }
    }
}
fn safe_asset_path(root: &Path, relative: &str) -> Option<PathBuf> {
    if !safe_relative(relative) {
        return None;
    }
    let canonical_root = root.canonicalize().ok()?;
    let path = root.join(relative).canonicalize().ok()?;
    path.starts_with(canonical_root).then_some(path)
}
fn safe_relative(s: &str) -> bool {
    let p = Path::new(s);
    !s.is_empty()
        && !p.is_absolute()
        && p.components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct CacheKey(Vec<(WardrobeSlot, String)>, bool);
struct ComposerCache {
    entries: VecDeque<(CacheKey, Arc<[u8]>)>,
    capacity: usize,
}
pub struct WardrobeComposer {
    cache: Mutex<ComposerCache>,
}
impl WardrobeComposer {
    pub fn new(capacity: usize) -> Self {
        Self {
            cache: Mutex::new(ComposerCache {
                entries: VecDeque::new(),
                capacity: capacity.max(1),
            }),
        }
    }
    pub fn compose(
        &self,
        catalog: &WardrobeCatalog,
        slots: &BTreeMap<WardrobeSlot, String>,
        blink: bool,
    ) -> Option<Arc<[u8]>> {
        let key = CacheKey(
            slots.iter().map(|(s, id)| (*s, id.clone())).collect(),
            blink,
        );
        if let Ok(mut cache) = self.cache.lock()
            && let Some(i) = cache.entries.iter().position(|(k, _)| k == &key)
        {
            let item = cache.entries.remove(i)?;
            let bytes = item.1.clone();
            cache.entries.push_front(item);
            return Some(bytes);
        }
        let mut canvas = vec![0u8; 256 * 256 * 4];
        let order = [
            WardrobeSlot::Back,
            WardrobeSlot::Base,
            WardrobeSlot::Outfit,
            WardrobeSlot::Face,
            WardrobeSlot::Head,
            WardrobeSlot::Prop,
        ];
        let base_id = slots.get(&WardrobeSlot::Base)?;
        let base_meta = catalog.parts.get(base_id)?;
        if base_meta.slot != WardrobeSlot::Base {
            return None;
        }
        for slot in order {
            let Some(id) = slots.get(&slot) else {
                continue;
            };
            let meta = catalog.parts.get(id)?;
            if meta.slot != slot {
                return None;
            }
            let root = catalog.asset_roots.get(id)?;
            let asset = if blink && slot == WardrobeSlot::Base {
                meta.blink_asset.as_deref().unwrap_or(&meta.asset)
            } else {
                &meta.asset
            };
            let path = safe_asset_path(root, asset)?;
            let metadata = path.metadata().ok()?;
            if !metadata.is_file() || metadata.len() > 2_097_152 {
                return None;
            }
            let bytes = fs::read(path).ok()?;
            if bytes.len() > 2_097_152 {
                return None;
            }
            let layer = decode_rgba(&bytes)?;
            alpha_over(&mut canvas, &layer);
        }
        let mut output = Vec::new();
        {
            let mut encoder = png::Encoder::new(Cursor::new(&mut output), 256, 256);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().ok()?;
            writer.write_image_data(&canvas).ok()?;
        }
        let output: Arc<[u8]> = output.into();
        if let Ok(mut cache) = self.cache.lock()
            && cache.capacity > 0
        {
            cache.entries.push_front((key, output.clone()));
            while cache.entries.len() > cache.capacity {
                cache.entries.pop_back();
            }
        }
        Some(output)
    }
}
fn decode_rgba(bytes: &[u8]) -> Option<Vec<u8>> {
    let decoder = png::Decoder::new(Cursor::new(bytes));
    let mut reader = decoder.read_info().ok()?;
    let header = reader.info();
    if header.width != 256 || header.height != 256 || header.bit_depth != png::BitDepth::Eight {
        return None;
    }
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    if info.width != 256 || info.height != 256 || info.bit_depth != png::BitDepth::Eight {
        return None;
    }
    let src = &buf[..info.buffer_size()];
    let mut out = vec![0; 256 * 256 * 4];
    match info.color_type {
        png::ColorType::Rgba => out.copy_from_slice(src),
        png::ColorType::Rgb => {
            for (s, d) in src.chunks_exact(3).zip(out.chunks_exact_mut(4)) {
                d[..3].copy_from_slice(s);
                d[3] = 255;
            }
        }
        png::ColorType::Grayscale => {
            for (s, d) in src.iter().zip(out.chunks_exact_mut(4)) {
                d[..3].fill(*s);
                d[3] = 255;
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for (s, d) in src.chunks_exact(2).zip(out.chunks_exact_mut(4)) {
                d[..3].fill(s[0]);
                d[3] = s[1];
            }
        }
        png::ColorType::Indexed => return None,
    }
    Some(out)
}
fn alpha_over(dst: &mut [u8], src: &[u8]) {
    for (d, s) in dst.chunks_exact_mut(4).zip(src.chunks_exact(4)) {
        if s[3] == 0 {
            continue;
        }
        if s[3] == 255 || d[3] == 0 {
            d.copy_from_slice(s);
            continue;
        }
        let sa = s[3] as u32;
        let da = d[3] as u32;
        let out_a = sa * 255 + da * (255 - sa);
        for i in 0..3 {
            let premul = s[i] as u32 * sa * 255 + d[i] as u32 * da * (255 - sa);
            d[i] = ((premul + out_a / 2) / out_a) as u8;
        }
        d[3] = ((out_a + 127) / 255) as u8;
    }
}

#[cfg(test)]
mod tests;
