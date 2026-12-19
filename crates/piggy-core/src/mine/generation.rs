//! Stable run/floor maps, with the reference game's 32-bit random stream.
use super::{CellKind, FOSSILS, GRID_CELLS, MAX_DEPTH, Mine, MineCell, ORES};

pub(super) const WIDTH: usize = 6;

pub(super) fn fossil_price(key: &str) -> i64 {
    let Some((_, fossil_floor)) = FOSSILS.iter().find(|(fossil, _)| *fossil == key) else {
        return 8;
    };
    ORES.iter()
        .filter(|(_, ore_floor, _)| ore_floor <= fossil_floor)
        .min_by_key(|(_, ore_floor, price)| (fossil_floor - ore_floor, *price))
        .map_or(8, |(_, _, price)| *price)
}

pub(super) struct Stream(u32);

impl Stream {
    pub(super) fn new(run: impl std::fmt::Display, floor: impl std::fmt::Display) -> Self {
        Self(
            format!("{run}:{floor}")
                .bytes()
                .fold(2166136261, |s, b| (s ^ u32::from(b)).wrapping_mul(16777619)),
        )
    }

    pub(super) fn roll(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let mut n = (self.0 ^ (self.0 >> 15)).wrapping_mul(self.0 | 1);
        n ^= n.wrapping_add((n ^ (n >> 7)).wrapping_mul(n | 61));
        f64::from(n ^ (n >> 14)) / 4294967296.
    }

    fn index(&mut self, size: usize) -> usize {
        (self.roll() * size as f64) as usize
    }

    fn ore(&mut self, floor: u8, pickaxe: u8, power: f64, rare: bool) -> (&'static str, i64) {
        let mut total = 0.;
        let weights = ORES.map(|(_, depth, price)| {
            if depth > floor || (rare && price < 200) {
                return 0.;
            }
            let boost = if !rare && pickaxe >= 4 && floor >= 11 && price >= 200 {
                1.6
            } else {
                1.
            };
            let weight = boost / (price as f64).powf(power);
            total += weight;
            weight
        });
        let mut choice = self.roll() * total;
        for ((key, _, price), weight) in ORES.into_iter().zip(weights) {
            choice -= weight;
            if choice < 0. {
                return (key, price);
            }
        }
        ("coal", 8)
    }
}

pub(super) fn helper_ore(depth: u8, pickaxe: u8, sequence: u64) -> (&'static str, i64) {
    Stream::new(format_args!("helper:{sequence}"), depth).ore(depth, pickaxe, 2., false)
}

impl Mine {
    pub(super) fn generate_floor(&mut self) {
        use CellKind::*;
        let mut rng = Stream::new(self.run, self.depth);
        let ratio = f64::from(self.depth - 1) / f64::from(MAX_DEPTH - 1);
        let (soil, rock, hard) = (60. - 40. * ratio, 25. + 5. * ratio, 6. + 18. * ratio);
        let mut map = vec![(Soil, ""); GRID_CELLS];
        for i in WIDTH..GRID_CELLS {
            let adjacent = [i - 1, i - WIDTH]
                .into_iter()
                .find(|&j| (j != i - 1 || !i.is_multiple_of(WIDTH)) && map[j].0 == Ore);
            let weight = (3.4 - 0.9 * ratio) * if adjacent.is_some() { 3. } else { 1. };
            let roll = rng.roll() * (weight + soil + rock + hard);
            map[i] = if roll < weight {
                let key = adjacent.filter(|_| rng.roll() < 0.6).map_or_else(
                    || rng.ore(self.depth, self.pickaxe, 1.35, false).0,
                    |j| map[j].1,
                );
                (Ore, key)
            } else if roll < weight + soil {
                (Soil, "")
            } else if roll < weight + soil + rock {
                (Rock, "")
            } else {
                (Hard, "")
            };
        }
        map[36 + rng.index(12)] = (Ladder, "");
        let mut place = |rng: &mut Stream, kind, key| {
            let start = rng.index(GRID_CELLS - WIDTH);
            for offset in 0..GRID_CELLS - WIDTH {
                let i = WIDTH + (start + offset) % (GRID_CELLS - WIDTH);
                if !matches!(map[i].0, Ladder | Chest | Fossil) && !(kind == Ore && map[i].0 == Ore)
                {
                    map[i] = (kind, key);
                    break;
                }
            }
        };
        if rng.roll() < 0.3 {
            let count = FOSSILS.partition_point(|(_, floor)| *floor <= self.depth);
            let key = FOSSILS[rng.index(count)].0;
            place(&mut rng, Fossil, key);
        }
        if rng.roll() < 0.25 {
            place(&mut rng, Chest, "");
        }
        if self.depth >= 9 && rng.roll() < 0.03 {
            let key = rng.ore(self.depth, self.pickaxe, 1., true).0;
            place(&mut rng, Ore, key);
        }
        if self.depth >= 19 && rng.roll() < 0.02 {
            place(&mut rng, Ore, "star");
        }
        self.cells = map
            .into_iter()
            .enumerate()
            .map(|(index, (kind, key))| MineCell {
                kind,
                key: key.into(),
                revealed: index < WIDTH,
                hp: 0,
            })
            .collect();
        self.stand = super::default_stand();
        self.last_bonus = 0;
        self.last_action_at_ms = 0;
        for index in WIDTH..GRID_CELLS {
            self.cells[index].hp = self.hits_needed(index);
        }
    }
}
