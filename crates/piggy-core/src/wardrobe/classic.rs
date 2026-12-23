//! Stable legacy IDs survive even when an installation lacks the art files.
use super::WardrobeSlot::{self, Back, Base, Face, Head, Outfit};
use crate::{dex_catalog::SKINS, save::NativeSave};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn parts(key: &str) -> Option<&'static [(WardrobeSlot, &'static str)]> {
    Some(match key {
        "mint" => &[(Base, "mint")],
        "chef" => &[(Base, "peach"), (Outfit, "chef_coat"), (Head, "chef_hat")],
        "astronaut" => &[
            (Base, "peach"),
            (Outfit, "astronaut_suit"),
            (Head, "astronaut_helmet"),
        ],
        "detective" => &[
            (Base, "peach"),
            (Outfit, "detective_coat"),
            (Head, "detective_hat"),
        ],
        "angel" => &[(Back, "angel_wings"), (Base, "peach"), (Head, "angel_halo")],
        "pirate" => &[
            (Base, "peach"),
            (Outfit, "pirate_coat"),
            (Face, "pirate_eyepatch"),
            (Head, "pirate_bandana"),
        ],
        "wizard" => &[
            (Base, "peach"),
            (Outfit, "wizard_robe"),
            (Head, "wizard_hat"),
        ],
        _ => return None,
    })
}

pub fn classic_slots(key: &str) -> Option<BTreeMap<WardrobeSlot, String>> {
    Some(
        parts(key)?
            .iter()
            .map(|&(slot, id)| (slot, id.to_owned()))
            .collect(),
    )
}

/// Only exact matches may be represented by a legacy skin ID.
pub fn classic_key(slots: &BTreeMap<WardrobeSlot, String>) -> Option<&'static str> {
    SKINS.iter().find_map(|skin| {
        let required = parts(skin.key)?;
        (slots.len() == required.len()
            && required
                .iter()
                .all(|(slot, id)| slots.get(slot).map(String::as_str) == Some(*id)))
        .then_some(skin.key)
    })
}

/// Keep dex records (including career history) authoritative. Wearing legacy
/// art grants its parts, but wardrobe ownership alone never creates a career.
pub fn migrate_classic_wardrobe(save: &mut NativeSave) {
    let dex = &save.owner["dex"]["skins"];
    let Some(pig) = save.pig.as_object_mut() else {
        return;
    };
    let current = pig
        .get("skin")
        .or_else(|| pig.get("active_skin"))
        .and_then(Value::as_str);
    let selected = current.and_then(classic_slots);
    let owned = SKINS
        .iter()
        .filter(|skin| dex.get(skin.key).is_some() || current == Some(skin.key))
        .filter_map(|skin| parts(skin.key))
        .flatten()
        .map(|&(_, id)| id)
        .collect::<Vec<_>>();
    if owned.is_empty() {
        return;
    }

    // Patch only the affected JSON fields so future fields and player packs
    // survive an older client reading and writing a newer save.
    let wardrobe = pig.entry("wardrobe").or_insert_with(|| json!({}));
    if wardrobe.is_null() {
        *wardrobe = json!({});
    }
    let Some(wardrobe) = wardrobe.as_object_mut() else {
        return;
    };
    let Some(unlocked) = wardrobe
        .entry("unlocked_parts")
        .or_insert_with(|| json!([]))
        .as_array_mut()
    else {
        return;
    };
    for id in owned {
        if !unlocked.iter().any(|entry| entry == id) {
            unlocked.push(Value::from(id));
        }
    }
    if let Some(slots) = selected
        && wardrobe.get("active") != Some(&Value::Bool(true))
    {
        wardrobe.insert("equipped".into(), json!(slots));
        wardrobe.insert("active".into(), Value::Bool(true));
    }
}
