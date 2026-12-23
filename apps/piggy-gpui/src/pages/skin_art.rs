//! Embedded pig poses shared by the desktop, portraits, wardrobe, and room roster.

pub(crate) fn bytes(key: &str) -> Option<&'static [u8]> {
    if key == "default" {
        return Some(include_bytes!("../../assets/pigs/base/piglet/idle.png"));
    }
    // AssetSource and desktop textures borrow encoded frames. Keep only the
    // finite set of official outfits here, independent of extension packs.
    use std::{
        collections::BTreeMap,
        sync::{Arc, OnceLock},
    };
    static LOOKS: OnceLock<BTreeMap<&str, Arc<[u8]>>> = OnceLock::new();
    LOOKS
        .get_or_init(|| {
            let catalog = piggy_core::wardrobe::load_official_wardrobe_catalog();
            crate::SKINS
                .iter()
                .filter_map(|skin| {
                    let slots = piggy_core::wardrobe::classic_slots(skin.key)?;
                    let png = super::skins::composer().compose(&catalog, &slots, false)?;
                    Some((skin.key, png))
                })
                .collect()
        })
        .get(key)
        .map(AsRef::as_ref)
}

pub(crate) struct SkinAssets;

impl gpui::AssetSource for SkinAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        let data = if path == "piggy-room/lobby" {
            Some(include_bytes!("../../assets/room-lobby.png").as_slice())
        } else if let Some(key) = path.strip_prefix("piggy-skin/") {
            asset_bytes(key)
        } else if let Some(key) = path.strip_prefix("piggy-badge/") {
            super::collection_art::badge_bytes(key)
        } else if let Some(key) = path.strip_prefix("piggy-fish/") {
            super::collection_art::fish_bytes(key)
        } else if let Some(key) = path.strip_prefix("piggy-fishing/") {
            super::collection_art::fishing_scene_bytes(key)
        } else {
            None
        };
        Ok(data.map(std::borrow::Cow::Borrowed))
    }

    fn list(&self, _: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        Ok(Vec::new())
    }
}

pub(crate) fn embedded_path(key: &str) -> Option<String> {
    bytes(key).map(|_| format!("piggy-skin/{key}"))
}

pub(crate) const GRAVE_PREVIEW: &str = "feedback/ghost-grave";

pub(crate) fn asset_bytes(key: &str) -> Option<&'static [u8]> {
    Some(match key {
        "piglet/idle" => bytes("default")?,
        "piglet/blink" => include_bytes!("../../assets/pigs/base/piglet/blink.png"),
        "round/idle" => include_bytes!("../../assets/pigs/forms/pig-round/idle.png"),
        "fat/idle" => include_bytes!("../../assets/pigs/forms/pig-fat/idle.png"),
        "king/idle" => include_bytes!("../../assets/pigs/forms/pig-king/idle.png"),
        "devil/idle" => include_bytes!("../../assets/pigs/forms/pig-devil/idle.png"),
        "grave" => include_bytes!("../../assets/pigs/scene/grave.png"),
        "soul" => include_bytes!("../../assets/pigs/scene/soul.png"),
        _ => return bytes(key).or_else(|| crate::dev::art_bytes(key)),
    })
}

/// Tasks and interactions affect motion and props only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pose {
    Idle,
    Blink,
}

impl Pose {
    pub(crate) const ALL: [Self; 2] = [Self::Idle, Self::Blink];
}

pub(crate) fn look(view: &crate::PanelView) -> (&str, &str) {
    let promotion = view.form.strip_prefix("pig-").unwrap_or(&view.form);
    if matches!(promotion, "king" | "devil") {
        return ("default", promotion);
    }
    if view.current_skin == "default" && matches!(view.body_class.as_str(), "round" | "fat") {
        return ("default", &view.body_class);
    }
    (&view.current_skin, &view.form)
}

pub(crate) fn pet_art(skin: &str, form: &str, pose: Pose) -> String {
    if skin != "default" && bytes(skin).is_some() {
        return skin.to_owned();
    }
    let form = form.strip_prefix("pig-").unwrap_or(form);
    match form {
        "round" | "fat" | "king" | "devil" => format!("{form}/idle"),
        _ if pose == Pose::Blink => "piglet/blink".into(),
        _ => "piglet/idle".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poses_use_form_art_and_gracefully_fall_back() {
        for (pack, prefix) in [
            ("", "piglet/"),
            ("round", "round/"),
            ("fat", "fat/"),
            ("devil", "devil/"),
            ("king", "king/"),
        ] {
            for pose in Pose::ALL {
                let key = pet_art("default", pack, pose);
                assert!(key.starts_with(prefix), "{key}");
                let bytes = asset_bytes(&key).unwrap_or_else(|| panic!("missing {key}"));
                assert!(image::load_from_memory(bytes).is_ok(), "{key}");
            }
        }
        assert_eq!(pet_art("default", "pig-king", Pose::Idle), "king/idle");
        assert_eq!(pet_art("default", "devil", Pose::Blink), "devil/idle");
        assert_eq!(pet_art("mint", "round", Pose::Idle), "mint");
    }

    #[test]
    fn every_builtin_skin_loads_real_rgba_art() {
        for key in std::iter::once("default").chain(crate::SKINS.iter().map(|skin| skin.key)) {
            let image = image::load_from_memory(bytes(key).expect(key))
                .expect(key)
                .to_rgba8();
            assert!(image.pixels().any(|pixel| pixel[3] == 0), "{key}");
            assert!(image.pixels().any(|pixel| pixel[3] == 255), "{key}");
        }
    }
}
