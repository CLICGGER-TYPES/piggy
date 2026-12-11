//! Embedded pig poses shared by the desktop, portraits, wardrobe, and room roster.

pub(crate) fn bytes(key: &str) -> Option<&'static [u8]> {
    Some(match key {
        "default" => include_bytes!("../../assets/pigs/base/piglet/idle.png"),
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
        if let Some(path) = path.strip_prefix("silhouette/") {
            let Some(bytes) = self.load(path)? else {
                return Ok(None);
            };
            let mut art = image::load_from_memory(&bytes)?.into_rgba8();
            for pixel in art.pixels_mut() {
                pixel.0[..3].fill(0);
            }
            let mut png = std::io::Cursor::new(Vec::new());
            art.write_to(&mut png, image::ImageFormat::Png)?;
            return Ok(Some(std::borrow::Cow::Owned(png.into_inner())));
        }
        let data = if let Some(key) = path.strip_prefix("piggy-skin/") {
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

pub(crate) fn asset_bytes(key: &str) -> Option<&'static [u8]> {
    macro_rules! form {
        ($form:literal, $pose:expr) => {{
            match $pose {
                "idle" => Some(include_bytes!(concat!(
                    "../../assets/pigs/forms/pig-",
                    $form,
                    "/idle.png"
                )) as &[u8]),
                "eat" => Some(include_bytes!(concat!(
                    "../../assets/pigs/forms/pig-",
                    $form,
                    "/eat.png"
                )) as &[u8]),
                "bathe" => Some(include_bytes!(concat!(
                    "../../assets/pigs/forms/pig-",
                    $form,
                    "/bathe.png"
                )) as &[u8]),
                "play" => Some(include_bytes!(concat!(
                    "../../assets/pigs/forms/pig-",
                    $form,
                    "/play.png"
                )) as &[u8]),
                "pet" => Some(include_bytes!(concat!(
                    "../../assets/pigs/forms/pig-",
                    $form,
                    "/pet.png"
                )) as &[u8]),
                "sleep" => Some(include_bytes!(concat!(
                    "../../assets/pigs/forms/pig-",
                    $form,
                    "/sleep.png"
                )) as &[u8]),
                "work" => Some(include_bytes!(concat!(
                    "../../assets/pigs/forms/pig-",
                    $form,
                    "/work.png"
                )) as &[u8]),
                "study" => Some(include_bytes!(concat!(
                    "../../assets/pigs/forms/pig-",
                    $form,
                    "/study.png"
                )) as &[u8]),
                "trip" => Some(include_bytes!(concat!(
                    "../../assets/pigs/forms/pig-",
                    $form,
                    "/trip.png"
                )) as &[u8]),
                "relaxed" => Some(include_bytes!(concat!(
                    "../../assets/pigs/forms/pig-",
                    $form,
                    "/relaxed.png"
                )) as &[u8]),
                _ => None,
            }
        }};
    }
    if let Some((pack, pose)) = key.split_once('/') {
        match pack {
            "fat" => return form!("fat", pose),
            "round" => return form!("round", pose),
            "devil" if pose == "fly" => {
                return Some(include_bytes!("../../assets/pigs/forms/pig-devil/fly.png"));
            }
            "devil" => return form!("devil", pose),
            "king" => return form!("king", pose),
            _ => (),
        }
    }
    Some(match key {
        "piglet/idle" => include_bytes!("../../assets/pigs/base/piglet/idle.png"),
        "piglet/blink" => include_bytes!("../../assets/pigs/base/piglet/blink.png"),
        "piglet/eat" => include_bytes!("../../assets/pigs/base/piglet/eat.png"),
        "piglet/bathe" => include_bytes!("../../assets/pigs/base/piglet/bathe.png"),
        "piglet/play" => include_bytes!("../../assets/pigs/base/piglet/play.png"),
        "piglet/shy-pet" => include_bytes!("../../assets/pigs/base/piglet/shy-pet.png"),
        "piglet/sleep" => include_bytes!("../../assets/pigs/base/piglet/sleep.png"),
        "piglet/work" => include_bytes!("../../assets/pigs/base/piglet/work.png"),
        "soul" => include_bytes!("../../assets/pigs/scene/soul.png"),
        _ => return bytes(key).or_else(|| crate::dev::art_bytes(key)),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pose {
    Idle,
    Blink,
    Eat,
    Bathe,
    Play,
    Pet,
    Sleep,
    Work,
    Study,
    Trip,
    Fly,
}

impl Pose {
    pub(crate) const ALL: [Self; 11] = [
        Self::Idle,
        Self::Blink,
        Self::Eat,
        Self::Bathe,
        Self::Play,
        Self::Pet,
        Self::Sleep,
        Self::Work,
        Self::Study,
        Self::Trip,
        Self::Fly,
    ];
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
    let special = matches!(form, "round" | "fat" | "devil" | "king");
    let (pack, pose) = match (special, pose) {
        (true, Pose::Pet) => (form, "pet"),
        (false, Pose::Pet) => ("piglet", "shy-pet"),
        (true, Pose::Study) => (form, "study"),
        (true, Pose::Trip) => (form, "trip"),
        (false, Pose::Study | Pose::Trip) => ("piglet", "work"),
        (true, Pose::Fly) if form == "devil" => (form, "fly"),
        (true, Pose::Blink | Pose::Fly) => (form, "idle"),
        (special, pose) => (
            if special { form } else { "piglet" },
            match pose {
                Pose::Idle | Pose::Fly => "idle",
                Pose::Blink => "blink",
                Pose::Eat => "eat",
                Pose::Bathe => "bathe",
                Pose::Play => "play",
                Pose::Sleep => "sleep",
                Pose::Work => "work",
                Pose::Pet | Pose::Study | Pose::Trip => unreachable!(),
            },
        ),
    };
    format!("{pack}/{pose}")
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
        assert_eq!(pet_art("default", "devil", Pose::Fly), "devil/fly");
        assert_eq!(pet_art("default", "", Pose::Trip), "piglet/work");
        assert_eq!(pet_art("default", "", Pose::Pet), "piglet/shy-pet");
        assert_eq!(pet_art("mint", "king", Pose::Eat), "mint");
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
