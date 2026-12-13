use super::*;

#[test]
fn spots_and_rods_match_the_old_tables() {
    assert_eq!(SPOTS.len(), 4);
    assert_eq!(RODS.len(), 4);
    assert_eq!(SPOTS[0].key, "river");
    assert_eq!(SPOTS[0].price, 0);
    assert_eq!(RODS[0].level, 1);
    assert_eq!(RODS.last().unwrap().price, 7000);
}
#[test]
fn picks_fish_from_the_requested_spot() {
    for spot in ["river", "lake", "sea", "night"] {
        let fish = pick_fish(spot, 7).unwrap();
        let source = match spot {
            "lake" => "湖泊",
            "sea" => "海边",
            "night" => "夜钓",
            _ => "河流",
        };
        assert_eq!(fish.source, source);
    }
}

#[test]
fn sell_and_feed_one_fish_use_the_same_bag() {
    let mut save = NativeSave::empty();
    save.pig = json!({
        "satiety": 20,
        "happiness": 50,
        "fishing": {"bag": [
            {"key": "fish_crucian", "label": "鲫鱼", "rarity": "common", "sizeCm": 12, "price": 20},
            {"key": "fish_sturgeon", "label": "鲟鱼", "rarity": "legend", "sizeCm": 80, "price": 400}
        ]}
    });
    save.owner =
        json!({"coins": 100, "stats": {}, "dex": {"fish": {"fish_crucian": {"count": 3}}}});

    let sale = sell_fish(&mut save, 0, 1_000).unwrap();
    assert_eq!(sale.price, 20);
    assert_eq!(save.owner["coins"], 120);
    assert_eq!(save.owner["stats"]["sales"], 1);
    assert_eq!(save.owner["stats"]["coinsEarned"], 20);
    assert_eq!(save.pig["fishing"]["bag"].as_array().unwrap().len(), 1);
    assert_eq!(save.owner["dex"]["fish"]["fish_crucian"]["count"], 3);

    let feed = feed_fish(&mut save, 0, 1_000).unwrap();
    assert_eq!(feed.satiety, 60);
    assert_eq!(feed.happiness, 30);
    assert_eq!(save.pig["satiety"], 80);
    assert_eq!(save.pig["happiness"], 80);
    assert_eq!(save.pig["fishing"]["bag"].as_array().unwrap().len(), 0);
    assert_eq!(save.owner["stats"]["fishFed"], 1);
    assert!(sell_fish(&mut save, 0, 1_000).is_err());
}

#[test]
fn buys_bait_in_bulk() {
    let mut save = NativeSave::empty();
    save.owner = json!({"coins": 100, "inventory": {"bait_worm": 1}});
    let (label, total) = buy_bait(&mut save, "bait_worm", 5, 1_000).unwrap();
    assert_eq!(label, "蚯蚓鱼饵");
    assert_eq!(total, 25);
    assert_eq!(save.owner["coins"], 75);
    assert_eq!(save.owner["inventory"]["bait_worm"], 6);
    assert!(buy_bait(&mut save, "bait_worm", 100, 1_000).is_err());
    assert!(buy_bait(&mut save, "apple", 1, 1_000).is_err());
}

#[test]
fn buys_switches_spots() {
    let mut save = NativeSave::empty();
    save.pig = json!({"fishing": {"spot": "river", "spots": ["river"]}});
    save.owner = json!({"coins": 2_000});
    let spot = buy_spot(&mut save, "lake", 1_000).unwrap();
    assert_eq!(spot.key, "lake");
    assert_eq!(save.owner["coins"], 500);
    assert_eq!(owned_spots(&save), vec!["lake", "river"]);
    assert_eq!(save.pig["fishing"]["spot"], "lake");
    switch_spot(&mut save, "river").unwrap();
    assert_eq!(save.pig["fishing"]["spot"], "river");
    assert!(buy_spot(&mut save, "lake", 1_000).is_err());
    assert!(switch_spot(&mut save, "sea").is_err());
}

#[test]
fn buys_switches_rods_and_selects_bait() {
    let mut save = NativeSave::empty();
    save.pig = json!({"fishing": {"rod": 1, "rods": [1], "bag": []}});
    save.owner = json!({"coins": 1000});
    let rod = buy_rod(&mut save, 2, 1_000).unwrap();
    assert_eq!(rod.level, 2);
    assert_eq!(save.owner["coins"], 200);
    assert_eq!(owned_rods(&save), vec![1, 2]);
    assert_eq!(save.pig["fishing"]["rod"], 2);
    switch_rod(&mut save, 1).unwrap();
    assert_eq!(save.pig["fishing"]["rod"], 1);
    select_bait(&mut save, "bait_glow").unwrap();
    assert_eq!(save.pig["fishing"]["bait"], "bait_glow");
    assert!(buy_rod(&mut save, 2, 1_000).is_err());
    assert!(switch_rod(&mut save, 4).is_err());
    assert!(select_bait(&mut save, "nope").is_err());
}

#[test]
fn escape_chance_covers_all_fish_and_inputs() {
    let bamboo = &RODS[0];
    let legend = &RODS[3];
    for fish in FISH.iter() {
        let chance = fish_escape_chance(fish.key, bamboo, "bait_worm", 0);
        assert!((0.02..=0.9).contains(&chance));
    }
    let easy = fish_escape_chance("fish_crucian", bamboo, "bait_worm", 0);
    let hard = fish_escape_chance("fish_abyss_king", bamboo, "bait_worm", 0);
    assert!(hard > easy);
    assert!(fish_escape_chance("fish_crucian", legend, "bait_worm", 0) <= easy);
    assert!(fish_escape_chance("fish_crucian", bamboo, "bait_glow", 0) < easy);
    assert!(fish_escape_chance("fish_crucian", bamboo, "bait_worm", 3) > easy);
    let (seed, roll) = fishing_roll(7);
    assert_ne!(seed, 0);
    assert!((0.0..1.0).contains(&roll));
    assert_eq!(fishing_roll(7), (seed, roll));
}

#[test]
fn rod_and_bait_change_fight_and_rarity_weights() {
    let bamboo = &RODS[0];
    let legend = &RODS[3];
    let (gain, decay, seconds) = fish_fight_params("fish_crucian", "common", bamboo);
    assert_eq!(gain, 37);
    assert_eq!(decay, 6);
    assert_eq!(seconds, 8);
    let (legend_gain, legend_decay, legend_seconds) =
        fish_fight_params("fish_abyss_king", "legend", legend);
    assert!(legend_gain >= 25);
    assert!(legend_decay <= 8);
    assert!(legend_seconds > seconds);
    assert!(bait_boost("bait_glow") > bait_boost("bait_shrimp"));
    assert!(pick_fish_with_boost("river", 9, 1.5).is_some());
}

#[test]
fn fish_measure_is_deterministic_and_rarity_scaled() {
    let (small, cheap) = fish_measure("fish_crucian", "common", 7);
    let (large, expensive) = fish_measure("fish_abyss_king", "legend", 7);
    assert!((12..=32).contains(&small));
    assert!((200..=600).contains(&large));
    assert!(cheap >= 5);
    assert!(expensive > cheap);
    assert_eq!(
        fish_measure("fish_sturgeon", "rare", 99),
        fish_measure("fish_sturgeon", "rare", 99)
    );
}

#[test]
fn manual_fish_records_the_same_bag_and_dex_fields() {
    let mut save = NativeSave::empty();
    save.pig = json!({"fishing": {"spot": "river", "seq": 0, "bag": []}});
    save.owner = json!({"dex": {}, "stats": {}});
    let catch = award_manual_fish(&mut save, "fish_crucian", 1_000).unwrap();
    assert_eq!(catch.label, "鲫鱼");
    assert_eq!(save.pig["fishing"]["bag"].as_array().unwrap().len(), 1);
    assert_eq!(save.pig["fishing"]["seq"], 1);
    assert_eq!(save.owner["dex"]["fish"]["fish_crucian"]["count"], 1);
    assert_eq!(save.owner["stats"]["fishCaught"], 1);
    assert!(save.pig.get("autoFishAt").is_none());
    assert!(award_manual_fish(&mut save, "missing", 1_000).is_none());
}

#[test]
fn auto_fish_settles_due_cycles_and_records_dex() {
    let mut save = NativeSave::empty();
    save.pig = json!({
        "autoFish": true,
        "autoFishAt": 1_000,
        "autoFishEvery": 6_000,
        "fishing": {"spot": "river", "seq": 0, "bag": []}
    });
    save.owner = json!({"dex": {}, "stats": {}});
    let catch = catch_auto_fish(&mut save, 13_500, 8).unwrap();
    assert_eq!(catch.count, 3);
    assert_eq!(save.pig["autoFishAt"], 19_500);
    assert_eq!(crate::fishing::automation::stock(&save).len(), 3);
    assert_eq!(save.owner["stats"]["fishCaught"], 3);
    crate::fishing::automation::collect(&mut save);
    assert_eq!(save.pig["fishing"]["bag"].as_array().unwrap().len(), 3);
    let key = save.pig["fishing"]["bag"][0]["key"].as_str().unwrap();
    assert!(save.owner["dex"]["fish"][key]["count"].as_i64().unwrap() >= 1);
}

#[test]
fn auto_fish_does_nothing_when_off_or_not_due() {
    let mut save = NativeSave::empty();
    save.pig = json!({
        "autoFish": false,
        "autoFishAt": 1_000,
        "autoFishEvery": 6_000
    });
    assert!(catch_auto_fish(&mut save, 20_000, 1).is_none());
    save.pig["autoFish"] = json!(true);
    assert!(catch_auto_fish(&mut save, 500, 1).is_none());
}

#[test]
fn sell_all_fish_clears_bag_and_credits_once() {
    let mut save = NativeSave::empty();
    save.owner = json!({"coins": 100, "stats": {"sales": 1, "coinsEarned": 50}});
    save.pig = json!({"fishing": {"bag": [
        {"key": "fish_crucian", "rarity": "common", "sizeCm": 20, "price": 20},
        {"key": "fish_carp", "rarity": "common", "sizeCm": 28, "price": 9}
    ]}});
    let sale = sell_all_fish(&mut save, 1_000).unwrap();
    assert_eq!(sale.count, 2);
    assert_eq!(sale.coins, 29);
    assert_eq!(save.owner["coins"], 129);
    assert_eq!(save.owner["stats"]["sales"], 3);
    assert_eq!(save.owner["stats"]["coinsEarned"], 79);
    assert!(save.pig["fishing"]["bag"].as_array().unwrap().is_empty());
    assert!(sell_all_fish(&mut save, 1_000).is_err());
}

#[test]
fn sell_selected_fish_keeps_unselected_entries() {
    let mut save = NativeSave::empty();
    save.owner = json!({"coins": 100, "stats": {}});
    save.pig = json!({"fishing": {"bag": [
        {"key": "a", "rarity": "common", "sizeCm": 10, "price": 5},
        {"key": "b", "rarity": "rare", "sizeCm": 20, "price": 7},
        {"key": "c", "rarity": "legend", "sizeCm": 30, "price": 9}
    ]}});
    let sale = sell_fish_selected(&mut save, &[0, 2, 2], 1_000).unwrap();
    assert_eq!(sale.count, 2);
    assert_eq!(sale.coins, 14);
    assert_eq!(save.owner["coins"], 114);
    assert_eq!(save.owner["stats"]["sales"], 2);
    assert_eq!(save.pig["fishing"]["bag"].as_array().unwrap().len(), 1);
    assert_eq!(save.pig["fishing"]["bag"][0]["key"], "b");
    assert!(sell_fish_selected(&mut save, &[9], 1_000).is_err());
}

#[test]
fn fish_bag_cap_blocks_new_catches() {
    let bag: Vec<Value> = (0..FISH_BAG_CAP)
        .map(|_| json!({"key": "fish_crucian", "rarity": "common", "sizeCm": 10, "price": 1}))
        .collect();
    let mut save = NativeSave::empty();
    save.owner = json!({"coins": 0, "stats": {}});
    save.pig = json!({"fishing": {"bag": bag}});
    assert!(award_manual_fish(&mut save, "fish_crucian", 1_000).is_none());
    save.pig["fishBagCap"] = json!(20);
    save.pig["fishing"]["bag"] = Value::Array(
        (0..20)
            .map(|_| json!({"key": "fish_crucian", "rarity": "common", "sizeCm": 10, "price": 1}))
            .collect(),
    );
    assert!(award_manual_fish(&mut save, "fish_crucian", 1_000).is_none());
    assert_eq!(fish_bag_cap(&save), 20);
}

#[test]
fn sell_all_fish_handles_a_full_bag() {
    let mut save = NativeSave::empty();
    save.owner = json!({"coins": 0, "stats": {}});
    let bag: Vec<Value> = (0..100)
        .map(|index| {
            json!({
                "key": "fish_crucian",
                "rarity": "common",
                "sizeCm": 10 + index % 20,
                "price": 1
            })
        })
        .collect();
    save.pig = json!({"fishing": {"bag": bag}});
    let sale = sell_all_fish(&mut save, 1_000).unwrap();
    assert_eq!(sale.count, 100);
    assert_eq!(sale.coins, 100);
    assert_eq!(save.owner["coins"], 100);
    assert_eq!(save.owner["stats"]["sales"], 100);
    assert!(save.pig["fishing"]["bag"].as_array().unwrap().is_empty());
}

#[test]
fn feeding_uses_the_catch_price_displayed_in_the_basket() {
    let mut save = NativeSave::empty();
    save.pig = json!({"satiety":10, "happiness":30, "fishing":{"bag":[
        {"key":"fish_crucian","rarity":"common","price":42}
    ]}});
    let preview = fish_feed_gain(42);
    let feed = feed_fish(&mut save, 0, 150).unwrap();
    assert_eq!(feed.satiety, 21);
    assert_eq!((feed.satiety, feed.happiness), preview);
    assert_eq!(save.pig["satiety"], 31);
    assert_eq!(fish_feed_gain(500).0, 60);
}
