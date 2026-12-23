use super::*;
#[test]
fn floors_are_deterministic_and_bounded() {
    let a = Mine::default();
    let b = Mine::default();
    assert_eq!(a.cells, b.cells);
    assert_eq!(a.cells.len(), GRID_CELLS);
    assert!(a.cells[0].revealed);
}
#[test]
fn stamina_regenerates_offline_and_caps() {
    let mut m = Mine {
        stamina: 90,
        stamina_at_ms: 1_000,
        ..Mine::default()
    };
    assert_eq!(m.stamina_at(601_000), 100);
    m.settle_stamina(601_000);
    assert_eq!(m.stamina, 100);
    assert_eq!(m.stamina_at_ms, 0);
}
#[test]
fn ore_sales_support_single_and_all() {
    let mut m = Mine {
        ores: vec![
            OreStack {
                key: "coal".into(),
                amount: 2,
                price: 8,
            },
            OreStack {
                key: "iron".into(),
                amount: 1,
                price: 20,
            },
        ],
        ..Mine::default()
    };
    assert_eq!(m.sell(Some("coal")), 16);
    assert_eq!(m.bag_value(), 20);
    assert_eq!(m.sell(None), 20);
    assert_eq!(m.ores.len(), 0);
}
#[test]
fn fossil_sale_uses_nearest_unlocked_ore_price_and_keeps_catalog_copy() {
    let mut mine = Mine {
        fossils: vec![
            FossilStack {
                key: "bone".into(),
                amount: 3,
            },
            FossilStack {
                key: "amber".into(),
                amount: 2,
            },
        ],
        ..Mine::default()
    };
    assert_eq!(fossil_unit_price("bone"), 8);
    assert_eq!(fossil_unit_price("amber"), 200);
    assert_eq!(mine.sell_excess_fossils(), 216);
    assert_eq!(
        mine.fossils.iter().map(|f| f.amount).collect::<Vec<_>>(),
        [1, 1]
    );
    assert_eq!(mine.sell_excess_fossils(), 0);
}

#[test]
fn legacy_serialized_mines_default_stand_to_entrance() {
    let value = serde_json::json!({"depth": 1, "cells": []});
    let mine: Mine = serde_json::from_value(value).unwrap();
    assert_eq!(mine.stand, 2);
}
#[test]
fn mining_updates_stand_to_the_last_selected_cell() {
    let mut mine = Mine::default();
    mine.dig(6, 1, &mut 0).unwrap();
    assert_eq!(mine.stand, 6);
}
#[test]
fn upgrades_charge_wallet_and_cap() {
    let mut m = Mine::default();
    let mut wallet = 1500;
    assert!(m.upgrade("pickaxe", &mut wallet).is_ok());
    assert_eq!(m.pickaxe, 2);
    assert_eq!(wallet, 0);
}
#[test]
fn revealed_cells_cannot_be_mined_for_repeat_rewards() {
    let mut m = Mine::default();
    m.cells[1] = MineCell {
        kind: CellKind::Ore,
        key: "coal".into(),
        hp: 1,
        revealed: false,
    };
    let before = m.ores.clone();
    assert!(m.dig(1, 1, &mut 0).is_ok());
    let after = m.ores.clone();
    assert_eq!(after[0].amount, 1);
    assert!(m.dig(1, 2, &mut 0).is_err());
    assert_eq!(m.ores, after);
    assert_ne!(before, after);
}
#[test]
fn right_edge_neighbor_check_never_underflows() {
    let mut m = Mine::default();
    m.cells[7].revealed = true;
    assert!(m.can_dig(6));
    assert!(m.dig(6, 1, &mut 0).is_ok());
}
#[test]
fn depth_gates_and_checkpoint_starts_are_enforced() {
    let mut m = Mine {
        depth: 5,
        ..Mine::default()
    };
    m.cells
        .iter_mut()
        .find(|cell| cell.kind == CellKind::Ladder)
        .unwrap()
        .revealed = true;
    assert!(m.descend().is_err());
    m.pickaxe = 2;
    m.deepest = 6;
    assert!(m.new_run(6).is_ok());
    assert_eq!(m.depth, 6);
    assert!(m.new_run(11).is_err());
}
#[test]
fn ore_distribution_varies_per_cell_and_respects_unlocks() {
    let seen: std::collections::HashSet<_> = (0..100)
        .map(|i| generation::helper_ore(1, 1, i).0)
        .collect();
    assert!(seen.len() > 1);
    assert!(seen.iter().all(|key| matches!(*key, "coal" | "copper")));
    assert_eq!(ore_by_key("star"), Some(("star", 1200)));
}
#[test]
fn helper_offline_production_is_capped_and_collectible() {
    let mut m = Mine::default();
    m.helper.hired = true;
    m.helper.last_at_ms = 1;
    m.settle_helper(7 * 60 * 60 * 1000);
    let stored: u32 = m.helper.stock.iter().map(|o| o.amount).sum();
    assert!(stored > 0);
    assert_eq!(m.helper.used_ms, 21_600_000);
    let collected = m.collect_helper();
    assert_eq!(stored, collected);
    assert_eq!(m.helper.stock.len(), 0);
    assert_eq!(m.ores.iter().map(|o| o.amount).sum::<u32>(), stored);
}
#[test]
fn pickaxe_thresholds_and_exact_progression_costs_match() {
    let mut m = Mine::default();
    m.cells[1] = MineCell {
        kind: CellKind::Hard,
        key: String::new(),
        hp: 4,
        revealed: false,
    };
    assert_eq!(m.hits_needed(1), 4);
    m.pickaxe = 3;
    assert_eq!(m.hits_needed(1), 3);
    m.pickaxe = 4;
    assert_eq!(m.hits_needed(1), 2);
    m.pickaxe = 5;
    assert_eq!(m.hits_needed(1), 1);
    m.pickaxe = 1;
    assert_eq!(m.upgrade_cost("pickaxe"), Some(1500));
    let mut wallet = 1500;
    assert!(m.upgrade("pickaxe", &mut wallet).is_ok());
    assert_eq!(wallet, 0);
    assert_eq!(m.upgrade_cost("pickaxe"), Some(4000));
    assert_eq!(m.upgrade_cost("helper-hire"), Some(3000));
}
#[test]
fn helper_upgrades_change_rate_and_lamp_access() {
    let mut m = Mine {
        helper: MineHelper {
            hired: true,
            last_at_ms: 1,
            ..MineHelper::default()
        },
        deepest: 6,
        pickaxe: 2,
        ..Mine::default()
    };
    assert_eq!(m.helper_stops(), vec![1]);
    let mut coins = 1000;
    assert!(m.upgrade("helper-cart", &mut coins).is_ok());
    assert_eq!(coins, 0);
    let mut coins = 1500;
    assert!(m.upgrade("helper-lamp", &mut coins).is_ok());
    assert_eq!(m.helper_stops(), vec![1, 6]);
    assert!(m.set_helper_floor(6).is_ok());
    assert!(m.set_helper_floor(11).is_err());
}
#[test]
fn malformed_worker_state_is_bounded() {
    let mut m = Mine::default();
    m.helper.used_ms = i64::MAX;
    m.helper.remainder_ms = i64::MAX;
    m.helper.last_at_ms = i64::MIN;
    m.helper.sequence = u64::MAX;
    m.normalize();
    assert_eq!(m.helper.used_ms, 21_600_000);
    assert_eq!(m.helper.remainder_ms, 3_600_000);
    assert_eq!(m.helper.last_at_ms, 0);
    assert_eq!(m.helper.sequence, 1_000_000_000);
}

#[test]
fn every_floor_has_a_reachable_ladder_and_progress_survives_tool_changes() {
    let mut mine = Mine::default();
    let mut coins = 50_000;
    for _ in 1..5 {
        mine.upgrade("pickaxe", &mut coins).unwrap();
    }
    for depth in 1..=MAX_DEPTH {
        assert_eq!(mine.depth, depth);
        assert!(mine.cells[..6].iter().all(|cell| cell.revealed));
        let ladder = mine
            .cells
            .iter()
            .position(|cell| cell.kind == CellKind::Ladder)
            .unwrap();
        assert!((36..48).contains(&ladder));
        let mut budget = 0;
        mine.stamina = MAX_STAMINA;
        for index in (6 + ladder % 6..=ladder).step_by(6) {
            mine.dig(index, 10_000, &mut budget).unwrap();
        }
        if depth < MAX_DEPTH {
            mine.descend().unwrap();
        } else {
            assert!(mine.descend().is_err());
        }
    }
    assert_eq!(mine.checkpoints(), CHECKPOINTS);
}

#[test]
fn consecutive_ores_only_credit_combo_in_six_second_window() {
    let mut mine = Mine::default();
    let mut coins = 0;
    for (i, time) in [(6, 1_000), (7, 7_000), (8, 13_001)] {
        mine.cells[i] = MineCell {
            kind: CellKind::Ore,
            key: "gold".into(),
            hp: 1,
            revealed: false,
        };
        mine.dig(i, time, &mut coins).unwrap();
    }
    assert_eq!(coins, 8);
    assert_eq!(mine.sell(Some("gold")), 240);
    assert_eq!(mine.sell(None), 0);
}

#[test]
fn blast_near_left_edge_never_wraps_or_spends_twice() {
    let mut mine = Mine {
        bombs: 1,
        ..Default::default()
    };
    let mut coins = 0;
    mine.blast(6, 1000, &mut coins).unwrap();
    for i in [6, 7, 12, 13] {
        assert!(mine.cells[i].revealed);
    }
    assert!(!mine.cells[11].revealed);
    assert!(!mine.cells[17].revealed);
    assert!(mine.blast(6, 1000, &mut coins).is_err());
    assert_eq!(mine.stamina, MAX_STAMINA - 1);
}

#[test]
fn buying_bombs_respects_price_capacity_and_legacy_surplus() {
    let mut mine = Mine::default();
    let mut coins = 299;
    assert!(mine.buy_bomb(&mut coins).is_err());
    assert_eq!((mine.bombs, coins), (0, 299));
    coins = 1800;
    for count in 1..=5 {
        mine.buy_bomb(&mut coins).unwrap();
        assert_eq!((mine.bombs, coins), (count, 1800 - i64::from(count) * 300));
    }
    assert!(mine.buy_bomb(&mut coins).is_err());
    assert_eq!((mine.bombs, coins), (5, 300));

    // Older saves had no limit on bombs from chests.
    mine.bombs = 7;
    mine.normalize();
    assert!(mine.buy_bomb(&mut coins).is_err());
    assert_eq!((mine.bombs, coins), (7, 300));
}

#[test]
fn breaking_a_chest_awards_its_announced_contents_once() {
    for bomb in [true, false] {
        let mut mine = Mine {
            run: (1..1000)
                .find(|run| (generation::Stream::new(run, 107).roll() < 0.3) == bomb)
                .unwrap(),
            ..Mine::default()
        };
        let mut coins = 0;
        mine.cells[6] = MineCell {
            kind: CellKind::Chest,
            hp: 2,
            ..Default::default()
        };
        mine.dig(6, 1000, &mut coins).unwrap();
        assert_eq!((mine.stand, coins, mine.bombs), (6, 0, 0));
        assert!(!mine.cells[6].revealed);
        assert!(mine.cells[6].key.is_empty());
        let message = mine.dig(6, 2000, &mut coins).unwrap();
        assert_eq!(mine.last_event, message);
        assert!(mine.cells[6].revealed);
        assert_eq!(mine.last_bonus, coins);
        if bomb {
            assert_eq!((mine.bombs, coins), (1, 0));
            assert_eq!(mine.cells[6].key, "bomb");
            assert!(message.contains("炸弹 +1"));
        } else {
            assert!(coins > 0);
            assert_eq!(mine.cells[6].key, "coin");
            assert!(message.contains(&format!("金币 +{coins}")));
        }
        let earned = (mine.bombs, coins);
        assert!(mine.dig(6, 3000, &mut coins).is_err());
        assert_eq!((mine.bombs, coins), earned);
    }
}

#[test]
fn blast_credits_all_announced_rewards_and_keeps_selected_position() {
    let mut mine = Mine {
        bombs: 1,
        ..Default::default()
    };
    for (i, kind, key) in [
        (6, CellKind::Ore, "ruby"),
        (7, CellKind::Chest, ""),
        (12, CellKind::Fossil, "trex"),
        (13, CellKind::Ore, "gold"),
    ] {
        mine.cells[i].kind = kind;
        mine.cells[i].key = key.into();
    }
    let mut coins = 0;
    let message = mine.blast(6, 1000, &mut coins).unwrap();
    assert_eq!(mine.last_event, message);
    assert_eq!(mine.stand, 6);
    assert_eq!(mine.last_bonus, coins);
    assert!(coins >= 8);
    assert_eq!(mine.ore_count, 2);
    assert_eq!(mine.bag_value(), 440);
    assert_eq!(mine.fossils[0].key, "trex");
    assert_eq!(mine.fossils[0].amount, 1);
    for label in ["开启宝箱", "红宝石 +1", "霸王龙牙 +1", "金 +1"] {
        assert!(message.contains(label));
    }
}

#[test]
fn bomb_chest_rewards_coins_instead_at_capacity() {
    let mut mine = Mine {
        bombs: BOMB_CAP,
        ..Mine::default()
    };
    let mut coins = 0;
    mine.run = (1..1000)
        .find(|run| generation::Stream::new(run, 107).roll() < 0.3)
        .unwrap();
    mine.cells[6] = MineCell {
        kind: CellKind::Chest,
        hp: 1,
        ..MineCell::default()
    };
    mine.dig(6, 1000, &mut coins).unwrap();
    assert_eq!(mine.bombs, BOMB_CAP);
    assert!(coins > 0);
}

#[test]
fn direct_cart_sale_is_idempotent_and_separate_from_the_bag() {
    let mut mine = Mine::default();
    mine.add_ore("gold", 80);
    mine.add_helper_ore("gold", 80);
    mine.add_helper_ore("gold", 80);
    mine.add_helper_ore("coal", 8);
    mine.helper.used_ms = 21_600_000;
    mine.helper.remainder_ms = 75;
    assert_eq!(mine.helper_value(), 168);
    assert_eq!(mine.collect_and_sell_helper(), 168);
    assert!(mine.helper.stock.is_empty());
    assert_eq!(mine.helper.used_ms, 0);
    assert_eq!(mine.helper.remainder_ms, 75);
    assert_eq!(mine.collect_and_sell_helper(), 0);
    assert_eq!(mine.collect_helper(), 0);
    assert_eq!(mine.sell(None), 80);
}
