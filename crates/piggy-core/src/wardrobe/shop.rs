use super::{WardrobeCatalog, WardrobeRarity, WardrobeSource, WardrobeState};
use serde::{Deserialize, Serialize};
use thiserror::Error;

const WARDROBE_BUNDLES: &[(&str, &str, &[&str])] = &[
    (
        "postman_work",
        "邮差职场礼盒",
        &["postman_cap", "postman_bag", "film_cam", "monocle"],
    ),
    (
        "sunny_garden",
        "田园暖阳礼盒",
        &[
            "straw_hat",
            "gardener_apron",
            "butter",
            "rainbow_cape",
            "palette",
        ],
    ),
    (
        "millennium_dream",
        "千禧梦核礼盒",
        &["lavender", "dream_halo", "dream_checker", "cat_ears"],
    ),
    (
        "starry_magic",
        "星空魔法礼盒",
        &["starry", "star_cloak", "bow"],
    ),
    (
        "retro_academy",
        "复古学院礼盒",
        &[
            "sailor_collar",
            "round_glasses",
            "film_cam",
            "stripe_sweater",
        ],
    ),
    (
        "oriental_gathering",
        "国风雅集礼盒",
        &["hanfu_shawl", "strawberry", "bow", "trumpet"],
    ),
    (
        "fireworks_parade",
        "消防巡游礼盒",
        &["fire_helmet", "trumpet", "polka_cape", "frog_hood"],
    ),
    (
        "cozy_winter",
        "温柔冬日礼盒",
        &["tabby", "cow", "beanie", "star_bandaid", "cat_ears"],
    ),
    (
        "detective_clues",
        "午后探案礼盒",
        &["detective_hat", "detective_coat", "cocoa", "calico"],
    ),
    (
        "pirate_treasure",
        "海盗寻宝礼盒",
        &[
            "pirate_bandana",
            "pirate_coat",
            "pirate_eyepatch",
            "tangerine",
            "lemon",
        ],
    ),
    (
        "wizard_moon",
        "月夜巫术礼盒",
        &["wizard_hat", "wizard_robe", "taro", "charcoal"],
    ),
    (
        "golden_halo",
        "云端光环礼盒",
        &["angel_halo", "sky", "matcha"],
    ),
];

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WardrobeShopError {
    #[error("未找到服饰")]
    UnknownPart,
    #[error("该服饰不可购买")]
    NotForSale,
    #[error("已经拥有该服饰")]
    AlreadyOwned,
    #[error("金币不足")]
    InsufficientCoins,
    #[error("未找到礼盒")]
    UnknownBundle,
    #[error("礼盒已集齐")]
    BundleComplete,
    #[error("抽卡数量只支持 1 或 5")]
    InvalidDrawCount,
    #[error("盲盒票仅能购买盲盒限定服饰")]
    EmptyBlindBox,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WardrobePurchase {
    pub part_ids: Vec<String>,
    pub cost: i64,
    pub remaining_coins: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WardrobeBundleOffer {
    pub id: String,
    pub label: String,
    pub part_ids: Vec<String>,
    pub full_price: i64,
    pub price: i64,
    pub owned_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WardrobeBlindBoxResult {
    pub part_id: String,
    pub is_new: bool,
    pub refund_coins: i64,
    pub rarity: WardrobeRarity,
}

impl WardrobeCatalog {
    pub fn buy_wardrobe_part(
        &self,
        state: &mut WardrobeState,
        coins: &mut i64,
        part_id: &str,
    ) -> Result<WardrobePurchase, WardrobeShopError> {
        let part = self
            .parts
            .get(part_id)
            .ok_or(WardrobeShopError::UnknownPart)?;
        if part.source != WardrobeSource::Shop {
            return Err(WardrobeShopError::NotForSale);
        }
        if state.unlocked_parts.contains(part_id) {
            return Err(WardrobeShopError::AlreadyOwned);
        }
        let cost = i64::from(part.price);
        ensure_funds(*coins, cost)?;
        *coins -= cost;
        state.unlocked_parts.insert(part_id.to_owned());
        let receipt = WardrobePurchase {
            part_ids: vec![part_id.to_owned()],
            cost,
            remaining_coins: *coins,
        };
        state.purchase_history.push(receipt.clone());
        Ok(receipt)
    }

    pub fn wardrobe_bundles(&self, state: &WardrobeState) -> Vec<WardrobeBundleOffer> {
        WARDROBE_BUNDLES
            .iter()
            .filter_map(|(key, label, part_ids)| {
                let parts = part_ids
                    .iter()
                    .filter_map(|id| self.parts.get(*id))
                    .filter(|part| part.source == WardrobeSource::Shop)
                    .collect::<Vec<_>>();
                if parts.len() < 2 {
                    return None;
                }
                let full = parts.iter().map(|p| i64::from(p.price)).sum::<i64>();
                let owned = parts
                    .iter()
                    .filter(|p| state.unlocked_parts.contains(&p.id))
                    .count();
                let remaining = parts
                    .iter()
                    .filter(|p| !state.unlocked_parts.contains(&p.id))
                    .collect::<Vec<_>>();
                let full_remaining = remaining.iter().map(|p| i64::from(p.price)).sum::<i64>();
                Some(WardrobeBundleOffer {
                    id: format!("bundle:{key}"),
                    label: (*label).to_owned(),
                    part_ids: parts.iter().map(|p| p.id.clone()).collect(),
                    full_price: full,
                    price: if remaining.is_empty() {
                        0
                    } else {
                        (full_remaining * 8 / 10).max(1)
                    },
                    owned_count: owned,
                })
            })
            .collect()
    }

    pub fn buy_wardrobe_bundle(
        &self,
        state: &mut WardrobeState,
        coins: &mut i64,
        bundle_id: &str,
    ) -> Result<WardrobePurchase, WardrobeShopError> {
        let offer = self
            .wardrobe_bundles(state)
            .into_iter()
            .find(|b| b.id == bundle_id)
            .ok_or(WardrobeShopError::UnknownBundle)?;
        let parts = offer
            .part_ids
            .iter()
            .filter(|id| !state.unlocked_parts.contains(*id))
            .collect::<Vec<_>>();
        if parts.is_empty() {
            return Err(WardrobeShopError::BundleComplete);
        }
        let cost = (parts
            .iter()
            .filter_map(|id| self.parts.get(*id))
            .map(|p| i64::from(p.price))
            .sum::<i64>()
            * 8
            / 10)
            .max(1);
        ensure_funds(*coins, cost)?;
        *coins -= cost;
        for id in &parts {
            state.unlocked_parts.insert((*id).clone());
        }
        let receipt = WardrobePurchase {
            part_ids: parts.into_iter().cloned().collect(),
            cost,
            remaining_coins: *coins,
        };
        state.purchase_history.push(receipt.clone());
        Ok(receipt)
    }

    pub fn draw_wardrobe_blindbox<F>(
        &self,
        state: &mut WardrobeState,
        coins: &mut i64,
        count: u8,
        mut sample: F,
    ) -> Result<Vec<WardrobeBlindBoxResult>, WardrobeShopError>
    where
        F: FnMut(u64) -> u64,
    {
        if count != 1 && count != 5 {
            return Err(WardrobeShopError::InvalidDrawCount);
        }
        let pool = self
            .parts
            .values()
            .filter(|p| matches!(p.source, WardrobeSource::Shop | WardrobeSource::BlindBox))
            .collect::<Vec<_>>();
        if pool.is_empty() {
            return Err(WardrobeShopError::EmptyBlindBox);
        }
        let cost = if count == 1 { 120 } else { 540 };
        ensure_funds(*coins, cost)?;
        let mut next_state = state.clone();
        let mut results = Vec::with_capacity(count as usize);
        let mut balance = *coins - cost;
        for _ in 0..count {
            next_state.blindbox_draws = next_state.blindbox_draws.saturating_add(1);
            let unowned = pool
                .iter()
                .copied()
                .filter(|p| !next_state.unlocked_parts.contains(&p.id))
                .collect::<Vec<_>>();
            let pity = next_state.blindbox_draws.is_multiple_of(5) && !unowned.is_empty();
            let choices = if pity { unowned } else { pool.clone() };
            let available = [
                WardrobeRarity::Common,
                WardrobeRarity::Rare,
                WardrobeRarity::Epic,
                WardrobeRarity::Limited,
            ]
            .into_iter()
            .filter(|rarity| choices.iter().any(|p| p.rarity == *rarity))
            .collect::<Vec<_>>();
            let total = available
                .iter()
                .map(|rarity| rarity_weight(*rarity))
                .sum::<u64>();
            let roll = sample(total) % total;
            let selected_rarity = weighted_rarity(&available, roll);
            let same_rarity = choices
                .iter()
                .copied()
                .filter(|p| p.rarity == selected_rarity)
                .collect::<Vec<_>>();
            let selected =
                same_rarity[(sample(same_rarity.len() as u64) as usize) % same_rarity.len()];
            let is_new = next_state.unlocked_parts.insert(selected.id.clone());
            let refund = if is_new {
                0
            } else {
                duplicate_refund(selected.rarity)
            };
            balance = balance.saturating_add(refund);
            results.push(WardrobeBlindBoxResult {
                part_id: selected.id.clone(),
                is_new,
                refund_coins: refund,
                rarity: selected.rarity,
            });
        }
        *state = next_state;
        *coins = balance;
        Ok(results)
    }
}

fn ensure_funds(balance: i64, cost: i64) -> Result<(), WardrobeShopError> {
    if balance < cost {
        Err(WardrobeShopError::InsufficientCoins)
    } else {
        Ok(())
    }
}
fn rarity_weight(rarity: WardrobeRarity) -> u64 {
    match rarity {
        WardrobeRarity::Common => 69,
        WardrobeRarity::Rare => 24,
        WardrobeRarity::Epic => 6,
        WardrobeRarity::Limited => 1,
    }
}
fn duplicate_refund(rarity: WardrobeRarity) -> i64 {
    match rarity {
        WardrobeRarity::Common => 40,
        WardrobeRarity::Rare => 70,
        WardrobeRarity::Epic => 120,
        WardrobeRarity::Limited => 180,
    }
}
fn weighted_rarity(rarities: &[WardrobeRarity], roll: u64) -> WardrobeRarity {
    let mut point = roll;
    for rarity in rarities {
        let weight = rarity_weight(*rarity);
        if point < weight {
            return *rarity;
        }
        point -= weight;
    }
    rarities[0]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wardrobe::{WardrobeManifest, WardrobePartMeta, WardrobeSlot};

    fn part(
        id: &str,
        source: WardrobeSource,
        rarity: WardrobeRarity,
        price: u32,
    ) -> WardrobePartMeta {
        WardrobePartMeta {
            id: id.into(),
            slot: WardrobeSlot::Head,
            label: id.into(),
            theme: "日常".into(),
            rarity,
            source,
            price,
            asset: String::new(),
            blink_asset: None,
        }
    }
    fn catalog() -> WardrobeCatalog {
        let mut c = WardrobeCatalog::default();
        for p in [
            part("cap", WardrobeSource::Shop, WardrobeRarity::Common, 65),
            part("hat", WardrobeSource::Shop, WardrobeRarity::Rare, 160),
            part("halo", WardrobeSource::BlindBox, WardrobeRarity::Epic, 0),
        ] {
            c.parts.insert(p.id.clone(), p);
        }
        c
    }

    fn official_catalog() -> WardrobeCatalog {
        let manifest: WardrobeManifest = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/wardrobe/manifest.json"
        )))
        .unwrap();
        WardrobeCatalog {
            parts: manifest
                .parts
                .into_iter()
                .map(|part| (part.id.clone(), part))
                .collect(),
            presets: manifest.presets,
            ..WardrobeCatalog::default()
        }
    }

    #[test]
    fn purchase_is_atomic_and_uses_manifest_price() {
        let c = catalog();
        let mut s = WardrobeState::default();
        let mut coins = 64;
        assert_eq!(
            c.buy_wardrobe_part(&mut s, &mut coins, "cap"),
            Err(WardrobeShopError::InsufficientCoins)
        );
        assert_eq!(coins, 64);
        assert!(!s.unlocked_parts.contains("cap"));
        assert!(s.purchase_history.is_empty());
        coins = 65;
        let r = c.buy_wardrobe_part(&mut s, &mut coins, "cap").unwrap();
        assert_eq!(r.cost, 65);
        assert_eq!(coins, 0);
        assert!(s.unlocked_parts.contains("cap"));
        assert_eq!(s.purchase_history.as_slice(), std::slice::from_ref(&r));
        assert_eq!(
            c.buy_wardrobe_part(&mut s, &mut coins, "cap"),
            Err(WardrobeShopError::AlreadyOwned)
        );
        assert_eq!(s.purchase_history, [r]);
    }

    #[test]
    fn bundle_discount_tracks_only_unowned_shop_parts() {
        let mut c = WardrobeCatalog::default();
        for p in [
            part(
                "postman_cap",
                WardrobeSource::Shop,
                WardrobeRarity::Common,
                65,
            ),
            part(
                "postman_bag",
                WardrobeSource::Shop,
                WardrobeRarity::Rare,
                160,
            ),
            part("film_cam", WardrobeSource::Shop, WardrobeRarity::Common, 65),
        ] {
            c.parts.insert(p.id.clone(), p);
        }
        let mut s = WardrobeState::default();
        let offer = c.wardrobe_bundles(&s).into_iter().next().unwrap();
        assert_eq!(offer.price, 232); // floor((65 + 160 + 65) * 0.8)
        s.unlocked_parts.insert("postman_cap".into());
        let offer = c.wardrobe_bundles(&s).into_iter().next().unwrap();
        assert_eq!(offer.price, 180);
        assert_eq!(offer.owned_count, 1);
        let mut coins = 179;
        assert_eq!(
            c.buy_wardrobe_bundle(&mut s, &mut coins, &offer.id),
            Err(WardrobeShopError::InsufficientCoins)
        );
        assert_eq!(coins, 179);
        assert!(s.purchase_history.is_empty());
        coins = 180;
        let receipt = c
            .buy_wardrobe_bundle(&mut s, &mut coins, &offer.id)
            .unwrap();
        assert_eq!(coins, 0);
        assert!(s.unlocked_parts.contains("postman_bag"));
        assert!(s.unlocked_parts.contains("film_cam"));
        assert_eq!(s.purchase_history, [receipt]);
    }

    #[test]
    fn pity_and_duplicate_refund_are_structured() {
        let c = catalog();
        let mut s = WardrobeState::default();
        let mut coins = 120;
        s.blindbox_draws = 4;
        let result = c
            .draw_wardrobe_blindbox(&mut s, &mut coins, 1, |_| 0)
            .unwrap();
        assert_eq!(result[0].part_id, "cap");
        assert!(result[0].is_new);
        assert_eq!(s.blindbox_draws, 5);
        coins = 120;
        let result = c
            .draw_wardrobe_blindbox(&mut s, &mut coins, 1, |_| 0)
            .unwrap();
        assert!(!result[0].is_new);
        assert_eq!(result[0].refund_coins, 40);
        assert_eq!(coins, 40);
    }

    #[test]
    fn invalid_draw_and_old_state_defaults() {
        let c = catalog();
        let mut s = WardrobeState::default();
        assert!(s.ownership_migrated);
        let mut coins = 500;
        assert_eq!(
            c.draw_wardrobe_blindbox(&mut s, &mut coins, 2, |_| 0),
            Err(WardrobeShopError::InvalidDrawCount)
        );
        assert_eq!(coins, 500);
        assert_eq!(s.blindbox_draws, 0);
        let old: WardrobeState = serde_json::from_str(r#"{"equipped":{"Head":"cap"}}"#).unwrap();
        assert_eq!(old.blindbox_draws, 0);
        assert!(old.purchase_history.is_empty());
        assert!(!old.ownership_migrated);
        assert!(
            serde_json::to_value(WardrobeState::default())
                .unwrap()
                .get("purchase_history")
                .is_none()
        );
        let mut old = old;
        old.normalize();
        assert!(old.unlocked_parts.contains("cap"));
        assert!(old.ownership_migrated);
        let _: WardrobeManifest = serde_json::from_str("{}").unwrap();
    }

    #[test]
    fn purchase_receipt_round_trips_with_wardrobe_save_state() {
        let c = catalog();
        let mut state = WardrobeState::default();
        let mut coins = 65;
        c.buy_wardrobe_part(&mut state, &mut coins, "cap").unwrap();
        let encoded = serde_json::to_vec(&state).unwrap();
        let decoded: WardrobeState = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(decoded.purchase_history, state.purchase_history);
        assert_eq!(decoded.purchase_history[0].part_ids, ["cap"]);
        assert_eq!(decoded.purchase_history[0].cost, 65);
        assert_eq!(decoded.purchase_history[0].remaining_coins, 0);
    }

    #[test]
    fn five_draw_discount_and_duplicate_refunds_cover_each_rarity() {
        let c = catalog();
        let mut s = WardrobeState::default();
        let mut coins = 539;
        assert_eq!(
            c.draw_wardrobe_blindbox(&mut s, &mut coins, 5, |_| 0),
            Err(WardrobeShopError::InsufficientCoins)
        );
        assert_eq!(coins, 539);
        coins = 540;
        let draws = c
            .draw_wardrobe_blindbox(&mut s, &mut coins, 5, |_| 0)
            .unwrap();
        assert_eq!(draws.len(), 5);
        assert_eq!(s.blindbox_draws, 5);
        assert!(coins < 540);

        for (rarity, expected) in [
            (WardrobeRarity::Common, 40),
            (WardrobeRarity::Rare, 70),
            (WardrobeRarity::Epic, 120),
            (WardrobeRarity::Limited, 180),
        ] {
            let p = part("duplicate", WardrobeSource::BlindBox, rarity, 0);
            let mut c = WardrobeCatalog::default();
            c.parts.insert(p.id.clone(), p);
            let mut s = WardrobeState::default();
            s.unlocked_parts.insert("duplicate".into());
            let mut coins = 120;
            let result = c
                .draw_wardrobe_blindbox(&mut s, &mut coins, 1, |_| 0)
                .unwrap();
            assert_eq!(result[0].refund_coins, expected);
            assert_eq!(coins, expected);
        }
    }

    #[test]
    fn official_curated_bundles_cross_slots_exclude_limited_and_price_remaining_items() {
        let catalog = official_catalog();
        let state = WardrobeState::default();
        let offers = catalog.wardrobe_bundles(&state);
        assert_eq!(offers.len(), 12);
        assert_eq!(
            offers
                .iter()
                .map(|offer| offer.label.as_str())
                .collect::<Vec<_>>(),
            [
                "邮差职场礼盒",
                "田园暖阳礼盒",
                "千禧梦核礼盒",
                "星空魔法礼盒",
                "复古学院礼盒",
                "国风雅集礼盒",
                "消防巡游礼盒",
                "温柔冬日礼盒",
                "午后探案礼盒",
                "海盗寻宝礼盒",
                "月夜巫术礼盒",
                "云端光环礼盒",
            ]
        );
        let covered = offers
            .iter()
            .flat_map(|offer| offer.part_ids.iter().cloned())
            .collect::<std::collections::BTreeSet<_>>();
        let shop_parts = catalog
            .parts
            .values()
            .filter(|part| part.source == WardrobeSource::Shop)
            .map(|part| part.id.clone())
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(covered, shop_parts, "curated bundles cover every shop part");
        for offer in &offers {
            assert!(offer.part_ids.len() >= 3);
            let slots = offer
                .part_ids
                .iter()
                .map(|id| catalog.parts[id].slot)
                .collect::<std::collections::BTreeSet<_>>();
            assert!(slots.len() >= 2, "{} must combine slots", offer.label);
            assert!(offer.part_ids.iter().all(|id| {
                catalog
                    .parts
                    .get(id)
                    .is_some_and(|part| part.source == WardrobeSource::Shop)
            }));
            assert_eq!(offer.price, offer.full_price * 8 / 10);
        }

        let postman = offers
            .iter()
            .find(|offer| offer.id == "bundle:postman_work")
            .unwrap();
        assert!(postman.part_ids.contains(&"postman_cap".to_owned()));
        assert!(postman.part_ids.contains(&"postman_bag".to_owned()));
        assert!(postman.part_ids.contains(&"film_cam".to_owned()));

        let offer = offers
            .iter()
            .find(|offer| offer.part_ids.len() >= 2)
            .unwrap();
        let already_owned = offer.part_ids[0].clone();
        let remaining_sum = offer.part_ids[1..]
            .iter()
            .map(|id| i64::from(catalog.parts[id].price))
            .sum::<i64>();
        let dynamic_price = (remaining_sum * 8 / 10).max(1);
        let mut state = state;
        state.unlocked_parts.insert(already_owned.clone());
        let dynamic_offer = catalog
            .wardrobe_bundles(&state)
            .into_iter()
            .find(|candidate| candidate.id == offer.id)
            .unwrap();
        assert_eq!(dynamic_offer.owned_count, 1);
        assert_eq!(dynamic_offer.price, dynamic_price);
        let mut coins = dynamic_price;
        let purchase = catalog
            .buy_wardrobe_bundle(&mut state, &mut coins, &offer.id)
            .unwrap();
        assert_eq!(coins, 0);
        assert_eq!(purchase.part_ids.len(), offer.part_ids.len() - 1);
        assert!(
            offer
                .part_ids
                .iter()
                .all(|id| state.unlocked_parts.contains(id))
        );
        assert_eq!(
            catalog.buy_wardrobe_bundle(&mut state, &mut coins, &offer.id),
            Err(WardrobeShopError::BundleComplete)
        );
    }

    #[test]
    fn official_free_starter_preset_is_wearable() {
        let catalog = official_catalog();
        let preset = catalog
            .presets
            .iter()
            .find(|preset| {
                !preset.slots.is_empty()
                    && preset.slots.values().all(|id| {
                        catalog
                            .parts
                            .get(id)
                            .is_some_and(|part| part.source == WardrobeSource::Free)
                    })
            })
            .expect("official manifest has an all-free starter preset");
        let mut state = WardrobeState::default();
        catalog.unlock_free_parts(&mut state);
        state.equipped = preset.slots.clone();
        state.set_active(true);
        assert!(catalog.can_wear(&state), "{} should be wearable", preset.id);
    }

    #[test]
    fn official_blindbox_uses_exact_rarity_weight_boundaries() {
        let catalog = official_catalog();
        for (roll, expected) in [
            (0, WardrobeRarity::Common),
            (68, WardrobeRarity::Common),
            (69, WardrobeRarity::Rare),
            (92, WardrobeRarity::Rare),
            (93, WardrobeRarity::Epic),
            (98, WardrobeRarity::Epic),
            (99, WardrobeRarity::Limited),
        ] {
            let mut state = WardrobeState::default();
            let mut coins = 120;
            let mut samples = [roll, 0].into_iter();
            let results = catalog
                .draw_wardrobe_blindbox(&mut state, &mut coins, 1, |_| samples.next().unwrap())
                .unwrap();
            assert_eq!(results[0].rarity, expected, "weight roll {roll}");
        }
    }

    #[test]
    fn every_official_blindbox_limited_part_is_reachable() {
        let catalog = official_catalog();
        let limited = catalog
            .parts
            .values()
            .filter(|part| part.source == WardrobeSource::BlindBox)
            .map(|part| part.id.clone())
            .collect::<Vec<_>>();
        assert_eq!(limited.len(), 5);
        for (index, expected_id) in limited.iter().enumerate() {
            let mut state = WardrobeState::default();
            let mut coins = 120;
            let mut samples = [99, index as u64].into_iter();
            let result = catalog
                .draw_wardrobe_blindbox(&mut state, &mut coins, 1, |_| samples.next().unwrap())
                .unwrap();
            assert_eq!(result[0].rarity, WardrobeRarity::Limited);
            assert_eq!(&result[0].part_id, expected_id);
            assert!(result[0].is_new);
        }
    }
}
