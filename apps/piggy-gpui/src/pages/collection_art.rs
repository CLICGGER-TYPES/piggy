//! Legacy art paths served by the panel asset source.

pub(super) fn badge_bytes(key: &str) -> Option<&'static [u8]> {
    macro_rules! files {
        ($($key:literal),* $(,)?) => {
            match key {
                $($key => Some(include_bytes!(concat!("../../assets/pigs/badges/badge-pig-", $key, ".png"))),)*
                _ => None,
            }
        };
    }
    files![
        "blindbox-first",
        "blindbox-six",
        "blindbox-ten",
        "clean-ten",
        "devil",
        "farm-fifteen",
        "farm-first",
        "farm-five",
        "farm-hundred",
        "farm-ten",
        "first-class",
        "first-fish",
        "first-job",
        "first-meal",
        "first-trip",
        "fish-five",
        "fish-hundred",
        "fish-twenty",
        "gacha-first",
        "gacha-gold",
        "gacha-machines",
        "grown-up",
        "jobs-hundred",
        "jobs-ten",
        "king",
        "mine-deep",
        "mine-first",
        "mine-fossils",
        "mine-twenty",
        "pet-hundred",
        "play-twenty",
        "souvenirs-ten",
        "souvenirs-three",
        "trips-ten",
    ]
}

pub(super) fn fish_bytes(key: &str) -> Option<&'static [u8]> {
    macro_rules! files {
        ($($key:literal),* $(,)?) => {
            match key {
                $($key => Some(include_bytes!(concat!("../../assets/fishing/fish/", $key, ".png"))),)*
                _ => None,
            }
        };
    }
    files![
        "fish_abyss",
        "fish_abyss_king",
        "fish_anchovy",
        "fish_arapaima",
        "fish_arowana",
        "fish_aurora",
        "fish_bighead_carp",
        "fish_bitterling",
        "fish_black_carp",
        "fish_black_current",
        "fish_blue_marlin",
        "fish_bream",
        "fish_carp",
        "fish_catfish",
        "fish_chinese_sucker",
        "fish_cod",
        "fish_conger",
        "fish_crab",
        "fish_crayfish",
        "fish_crescent",
        "fish_croaker",
        "fish_crucian",
        "fish_dark_reef",
        "fish_eel",
        "fish_firefly",
        "fish_flounder",
        "fish_galaxy",
        "fish_ghost",
        "fish_ghost_shark",
        "fish_golden_barbel",
        "fish_goldfish",
        "fish_grass_carp",
        "fish_grouper",
        "fish_herring",
        "fish_icefish",
        "fish_kaluga",
        "fish_koi",
        "fish_lake_bass",
        "fish_lake_moon",
        "fish_lake_shadow",
        "fish_lantern",
        "fish_lionfish",
        "fish_loach",
        "fish_longsnout_catfish",
        "fish_mackerel",
        "fish_mandarin",
        "fish_manta",
        "fish_moon",
        "fish_moon_arowana",
        "fish_moroko",
        "fish_mud_carp",
        "fish_mullet",
        "fish_night_butterfly",
        "fish_night_curl",
        "fish_night_sky",
        "fish_night_whale",
        "fish_nightmare",
        "fish_ocean_whale",
        "fish_ochetobius",
        "fish_octopus",
        "fish_opsariichthys",
        "fish_paddlefish",
        "fish_perch",
        "fish_phantom",
        "fish_pike",
        "fish_pomfret",
        "fish_puffer",
        "fish_ribbonfish",
        "fish_ricefield_eel",
        "fish_river_spirit",
        "fish_salmon",
        "fish_sardine",
        "fish_sea_bass",
        "fish_sea_crucian",
        "fish_seabream",
        "fish_sharpbelly",
        "fish_silver_carp",
        "fish_silver_crucian",
        "fish_silver_moon",
        "fish_sleepwalker",
        "fish_snakehead",
        "fish_star_ray",
        "fish_stardust",
        "fish_starfin",
        "fish_sturgeon",
        "fish_sunfish",
        "fish_swordfish",
        "fish_tench",
        "fish_tiger_shark",
        "fish_tilapia",
        "fish_topmouth_culter",
        "fish_trout",
        "fish_tuna",
        "fish_walking_catfish",
        "fish_whale_shark",
        "fish_white_stripe",
        "fish_wuchang_bream",
        "fish_yellow_catfish",
        "fish_yellowcheek",
        "fish_zander",
    ]
}

pub(super) fn fishing_scene_bytes(key: &str) -> Option<&'static [u8]> {
    Some(match key {
        "river" => include_bytes!("../../assets/fishing/scene-river-deck.png"),
        "lake" => include_bytes!("../../assets/fishing/scene-pond.png"),
        "sea" => include_bytes!("../../assets/fishing/scene-reef.png"),
        "night" => include_bytes!("../../assets/fishing/scene-night.png"),
        "deck-pig" => include_bytes!("../../assets/fishing/deck-pig.png"),
        "fight-tug" => include_bytes!("../../assets/fishing/fight-tug.png"),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use piggy_core::{achievements::ACHIEVEMENTS, dex_catalog::FISH};

    #[test]
    fn every_achievement_and_fish_has_legacy_art() {
        for achievement in ACHIEVEMENTS {
            assert!(
                badge_bytes(achievement.key).is_some(),
                "{}",
                achievement.key
            );
        }
        for fish in FISH.iter() {
            assert!(fish_bytes(fish.key).is_some(), "{}", fish.key);
        }
    }
}
