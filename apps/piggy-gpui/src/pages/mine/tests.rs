use super::chrome::{Descent, combo, descent};
use super::drawers::{duplicates, selected, silhouette};
use super::*;
use mine::{FOSSILS, FossilStack, OreStack};

fn ore(key: &str, amount: u32, price: i64) -> OreStack {
    OreStack {
        key: key.into(),
        amount,
        price,
    }
}

#[test]
fn a_loaded_cart_never_replaces_descent_or_the_pickaxe_gate() {
    let mut mine = Mine::default();
    mine.helper.hired = true;
    mine.helper.stock.push(ore("gold", 6, 80));
    assert_eq!(descent(&mine), Descent::Search);
    let ladder = mine
        .cells
        .iter_mut()
        .find(|cell| cell.kind == CellKind::Ladder)
        .unwrap();
    ladder.revealed = true;
    assert_eq!(descent(&mine), Descent::Go(2));
    mine.depth = 5;
    assert_eq!(descent(&mine), Descent::Upgrade(2));
    mine.pickaxe = 2;
    assert_eq!(descent(&mine), Descent::Go(6));
    mine.descend().unwrap();
    assert_eq!(mine.depth, 6);
    assert_eq!(mine.helper_value(), 480);
    mine.depth = MAX_DEPTH;
    assert_eq!(descent(&mine), Descent::Bottom);
}

#[test]
fn all_48_tiles_render_without_leaking_hidden_loot() {
    let mut mine = Mine::default();
    assert_eq!((COLUMNS, ROWS), (6, 8));
    assert_eq!(mine.cells.len(), COLUMNS * ROWS);
    assert_eq!(tile_key(&mine, 2).as_deref(), Some("tile-entrance.webp"));
    for index in COLUMNS..mine.cells.len() {
        let cell = &mine.cells[index];
        if matches!(
            cell.kind,
            CellKind::Ladder | CellKind::Fossil | CellKind::Ore | CellKind::Chest
        ) {
            assert_eq!(tile_key(&mine, index).as_deref(), Some("tile-rock.webp"));
        }
        if let Some(key) = tile_key(&mine, index) {
            assert!(crate::pages::ext_art::load(&format!("mine/{key}")).is_some());
        }
    }
    let ladder = mine
        .cells
        .iter()
        .position(|cell| cell.kind == CellKind::Ladder)
        .unwrap();
    mine.cells[ladder].revealed = true;
    assert_eq!(tile_key(&mine, ladder).as_deref(), Some("tile-ladder.webp"));
}

#[test]
fn miner_tracks_hits_without_leaking_chest_or_covering_its_reward() {
    let mut mine = Mine::default();
    let mut coins = 0;
    mine.cells[8] = mine::MineCell {
        kind: CellKind::Chest,
        hp: 3,
        ..Default::default()
    };
    assert_eq!(miner_tile(&mine), 2);
    for key in [
        "tile-rock.webp",
        "tile-rock-crack1.webp",
        "tile-rock-crack2.webp",
    ] {
        assert_eq!(tile_key(&mine, 8).as_deref(), Some(key));
        assert_eq!(reward_icon(&mine, 8), None);
        mine.dig(8, 1000, &mut coins).unwrap();
        assert_eq!(mine.stand, 8);
        if !mine.cells[8].revealed {
            assert_eq!(miner_tile(&mine), 8);
        }
    }
    assert_eq!(miner_tile(&mine), 2);
    assert_eq!(tile_key(&mine, 8).as_deref(), Some("tile-chest-open.webp"));
    let key = if coins > 0 {
        "coin.webp"
    } else {
        "tool-bomb.webp"
    };
    assert_eq!(reward_icon(&mine, 8).as_deref(), Some(key));
}

#[test]
fn blasting_moves_the_miner_and_exposes_treasure_art() {
    let mut mine = Mine {
        bombs: 1,
        ..Default::default()
    };
    for (i, kind, key) in [
        (6, CellKind::Soil, ""),
        (7, CellKind::Ore, "ruby"),
        (12, CellKind::Fossil, "trex"),
    ] {
        mine.cells[i].kind = kind;
        mine.cells[i].key = key.into();
    }
    mine.blast(6, 1000, &mut 0).unwrap();
    assert_eq!(miner_tile(&mine), 6);
    assert_eq!(reward_icon(&mine, 7).as_deref(), Some("ore-ruby.webp"));
    assert_eq!(reward_icon(&mine, 12).as_deref(), Some("fossil-trex.webp"));
}

#[test]
fn blast_preview_stops_at_edges_and_drawers_disarm_it() {
    let mut ui = MineUi::default();
    ui.toggle_bomb(0);
    assert_eq!(ui.drawer, MineDrawer::Gear);
    for drawer in MineDrawer::DOCK {
        ui.open(MineDrawer::None);
        ui.toggle_bomb(1);
        ui.target = Some(6);
        assert_eq!(
            (0..mine::GRID_CELLS)
                .filter(|&i| ui.in_blast(i))
                .collect::<Vec<_>>(),
            [6, 7, 12, 13]
        );
        ui.restart = Some(6);
        ui.open(drawer);
        assert_eq!(ui.drawer, drawer);
        assert!(!ui.bombing && ui.target.is_none() && ui.restart.is_none());
    }
}

#[test]
fn bag_focus_survives_sale_and_quotes_exclude_the_catalog_copy() {
    let mut mine = Mine {
        ores: vec![ore("gold", 8, 80), ore("iron", 14, 20)],
        fossils: vec![FossilStack {
            key: "amber".into(),
            amount: 3,
        }],
        ..Mine::default()
    };
    let key = Some("iron");
    assert_eq!(selected(&mine, key).unwrap().amount, 14);
    assert_eq!(mine.sell(key), 280);
    assert_eq!(selected(&mine, key).unwrap().key, "gold");
    mine.sell(None);
    assert!(selected(&mine, key).is_none());
    let quote = duplicates(&mine);
    assert_eq!(quote, mine.sell_excess_fossils());
    assert_eq!(duplicates(&mine), 0);
}

#[test]
fn catalog_has_twelve_distinct_brown_outlines_with_original_alpha() {
    assert_eq!(FOSSILS.len(), 12);
    for (i, (key, _)) in FOSSILS.iter().enumerate() {
        let original = crate::pages::ext_art::load(&format!("mine/fossil-{key}.webp")).unwrap();
        let icon = silhouette(i).unwrap();
        assert_eq!(original.size(0), icon.size(0));
        let pixels = icon.as_bytes(0).unwrap();
        assert!(pixels.chunks_exact(4).any(|p| p[3] > 0));
        for (a, b) in original
            .as_bytes(0)
            .unwrap()
            .chunks_exact(4)
            .zip(pixels.chunks_exact(4))
        {
            assert_eq!(b, &[0x2b, 0x3b, 0x4e, a[3]]);
        }
    }
}

#[test]
fn combo_badge_obeys_the_same_window_as_mining() {
    let mine = Mine {
        combo_at_ms: 100,
        combo_count: 4,
        ..Mine::default()
    };
    assert_eq!(combo(&mine, 100 + COMBO_MS), 4);
    assert_eq!(combo(&mine, 101 + COMBO_MS), 0);
}

#[test]
fn square_board_and_controls_fit_the_shared_window() {
    use crate::pages::game_ui::{MINE_HEIGHT, MINE_WIDTH};

    let cell_edge = |n: usize| {
        let inner = board_span(n) - 2. * (BOARD_PAD + 2.);
        (inner - (n - 1) as f32 * TILE_GAP) / n as f32
    };
    assert_eq!((COLUMNS, ROWS), (6, 8));
    assert_eq!((cell_edge(COLUMNS), cell_edge(ROWS)), (40., 40.));
    let frame = 2. * (FRAME_PAD + 2.);
    let header = TITLE_HEIGHT + HEADER_GAP + STATUS_HEIGHT;
    let controls = header + MESSAGE_HEIGHT + ACTION_HEIGHT + CART_HEIGHT + DOCK_HEIGHT;
    assert!(frame + board_span(COLUMNS) <= MINE_WIDTH);
    assert_eq!(
        frame + controls + board_span(ROWS) + 5. * SECTION_GAP,
        MINE_HEIGHT
    );
}
