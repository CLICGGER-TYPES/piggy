//! Embedded idle art shared by the desktop, wardrobe, and room roster.

pub(crate) fn bytes(key: &str) -> Option<&'static [u8]> {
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

pub(crate) struct SkinAssets;

impl gpui::AssetSource for SkinAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        Ok(path
            .strip_prefix("piggy-skin/")
            .and_then(bytes)
            .map(std::borrow::Cow::Borrowed))
    }

    fn list(&self, _: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        Ok(Vec::new())
    }
}

pub(crate) fn embedded_path(key: &str) -> Option<String> {
    bytes(key).map(|_| format!("piggy-skin/{key}"))
}

#[cfg(test)]
mod tests {
    use super::*;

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
