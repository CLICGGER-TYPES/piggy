//! Native farm state and actions.
use serde::{Deserialize, Serialize};
mod automation;
mod seasons;
pub use seasons::{FERTILIZERS, raining};
pub const TOOLS: [(&str, &str, &str, i64); 4] = [
    ("planter", "播种器", "一键补种", 1800),
    ("sprayer", "喷雾桶", "一键浇水", 600),
    ("sickle", "收割镰", "一键收获", 1000),
    ("rake", "平地耙", "清理枯株", 800),
];

pub const HELPER_TIERS: [(i64, usize); 3] = [(2500, 4), (3500, 8), (6000, 16)];
const PLOT_PRICES: [i64; 12] = [
    1500, 2500, 4000, 5500, 7000, 8500, 10_000, 10_000, 10_000, 10_000, 10_000, 10_000,
];

pub mod catalog;
pub use catalog::{CROPS, Crop};
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plot {
    pub crop: String,
    pub planted_at: i64,
    pub season: u8,
    pub boost_ms: i64,
    pub yield_roll: i8,
    pub pests: Vec<Pest>,
    pub withered: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PestKind {
    Weed,
    Bug,
    Dry,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pest {
    pub kind: PestKind,
    pub at_ms: i64,
}
impl Default for Plot {
    fn default() -> Self {
        Self {
            crop: String::new(),
            planted_at: 0,
            season: 1,
            boost_ms: 0,
            yield_roll: 0,
            pests: Vec::new(),
            withered: false,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Farm {
    pub level: u8,
    pub exp: u64,
    pub plots: Vec<Option<Plot>>,
    pub seeds: Vec<u32>,
    pub harvest: Vec<u32>,
    pub harvests: u64,
    pub unlocked: usize,
    pub tools: Vec<String>,
    pub helper: Helper,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Helper {
    pub hired: bool,
    pub level: u8,
    pub used_ms: i64,
    pub last_at_ms: i64,
    pub stock: Vec<u32>,
    pub targets: Vec<Option<String>>,
    pub cursor: usize,
    pub pending: Option<automation::Batch>,
}
impl Default for Helper {
    fn default() -> Self {
        Self {
            hired: false,
            level: 0,
            used_ms: 0,
            last_at_ms: 0,
            stock: vec![0; CROPS.len()],
            targets: vec![None; 18],
            cursor: 0,
            pending: None,
        }
    }
}
impl Default for Farm {
    fn default() -> Self {
        let mut seeds = vec![0; CROPS.len()];
        seeds[0] = 3;
        Self {
            level: 1,
            exp: 0,
            plots: vec![None; 18],
            seeds,
            harvest: vec![0; CROPS.len()],
            harvests: 0,
            unlocked: 6,
            tools: Vec::new(),
            helper: Helper::default(),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlotView {
    pub stage: u8,
    pub ripe: bool,
    pub remaining_ms: i64,
    pub yield_n: u32,
    pub season: u8,
    pub seasons: u8,
    pub pests: Vec<PestKind>,
    pub withered: bool,
}
impl Farm {
    pub fn stats(&self, now_ms: i64) -> FarmStats {
        FarmStats {
            level: self.level,
            exp: self.exp,
            harvested: self.harvest.iter().map(|n| u64::from(*n)).sum(),
            ripe: (0..self.unlocked)
                .filter(|i| self.view(*i, now_ms).is_some_and(|v| v.ripe))
                .count(),
            growing: (0..self.unlocked)
                .filter(|i| {
                    self.view(*i, now_ms)
                        .is_some_and(|v| !v.ripe && !v.withered)
                })
                .count(),
            seeds: self.seeds.iter().map(|n| u64::from(*n)).sum(),
        }
    }
    pub fn buy_tool(&mut self, key: &str, coins: &mut i64) -> Result<(), String> {
        let (_, _, _, price) = TOOLS
            .into_iter()
            .find(|(k, _, _, _)| *k == key)
            .ok_or("没有这种农具")?;
        if self.tools.iter().any(|t| t == key) {
            return Err("已经拥有".into());
        }
        if *coins < price {
            return Err("金币不足".into());
        }
        *coins -= price;
        self.tools.push(key.into());
        Ok(())
    }
    pub fn water_plot(&mut self, index: usize, now: i64) -> Result<(), String> {
        self.care_plot(index, now, Some(PestKind::Dry)).map(|_| ())
    }

    pub fn care_plot(
        &mut self,
        index: usize,
        now: i64,
        kind: Option<PestKind>,
    ) -> Result<usize, String> {
        let view = self.view(index, now).ok_or("这块地没有作物")?;
        if view.ripe || view.withered {
            return Err("作物已停止生长".into());
        }
        let plot = self.plots[index].as_mut().unwrap();
        let mut n = 0;
        for pest in &mut plot.pests {
            if kind.is_none_or(|k| k == pest.kind)
                && view.pests.contains(&pest.kind)
                && pest.at_ms <= now
            {
                pest.at_ms = seasons::next_pest(now, index, pest.kind);
                n += 1;
            }
        }
        if n == 0 {
            return Err("没有需要照料的问题".into());
        }
        self.gain_exp((n * 2) as u64);
        Ok(n)
    }
    pub fn clear_plot(&mut self, index: usize, force: bool) -> Result<(), String> {
        let p = self
            .plots
            .get(index)
            .and_then(Option::as_ref)
            .ok_or("这块地已经空了")?;
        if !p.withered && !force {
            return Err("作物还在生长".into());
        }
        self.plots[index] = None;
        Ok(())
    }
    pub fn batch_plant(&mut self, key: &str, now: i64) -> Result<usize, String> {
        self.require_tool("planter")?;
        let mut n = 0;
        for i in 0..self.unlocked {
            if self.plant(i, key, now).is_ok() {
                n += 1
            }
        }
        if n == 0 {
            Err("没有可播种地块或种子".into())
        } else {
            Ok(n)
        }
    }
    pub fn batch_harvest(&mut self, now: i64) -> Result<usize, String> {
        self.require_tool("sickle")?;
        let mut n = 0;
        for i in 0..self.unlocked {
            if self.harvest_plot(i, now).is_ok() {
                n += 1
            }
        }
        if n == 0 {
            Err("没有成熟作物".into())
        } else {
            Ok(n)
        }
    }
    pub fn batch_water(&mut self, now: i64) -> Result<usize, String> {
        self.require_tool("sprayer")?;
        let mut n = 0;
        for i in 0..self.unlocked {
            if self.care_plot(i, now, None).is_ok() {
                n += 1
            }
        }
        if n == 0 {
            Err("没有需要浇水的地块".into())
        } else {
            Ok(n)
        }
    }
    pub fn batch_clear(&mut self, force: bool) -> Result<usize, String> {
        self.require_tool("rake")?;
        let mut n = 0;
        for i in 0..self.unlocked {
            if self.clear_plot(i, force).is_ok() {
                n += 1
            }
        }
        if n == 0 {
            Err("没有可清理地块".into())
        } else {
            Ok(n)
        }
    }
    pub fn hire_helper(&mut self, coins: &mut i64, now: i64) -> Result<(), String> {
        let tier = if self.helper.hired {
            usize::from(self.helper.level) + 1
        } else {
            0
        };
        let &(price, _) = HELPER_TIERS.get(tier).ok_or("帮工已满级")?;
        if *coins < price {
            return Err("金币不足".into());
        }
        *coins -= price;
        if self.helper.hired {
            self.helper.level += 1
        } else {
            self.helper.hired = true;
            self.helper.last_at_ms = now;
        }
        Ok(())
    }
    pub fn collect_helper(&mut self, now: i64) -> Result<u64, String> {
        self.settle_helper(now);
        let n = self.helper.stock.iter().map(|n| u64::from(*n)).sum();
        if n == 0 {
            return Err("帮工仓库是空的".into());
        }
        for (i, count) in self.helper.stock.iter_mut().enumerate() {
            self.harvest[i] = self.harvest[i].saturating_add(*count);
            *count = 0;
        }
        self.helper.used_ms = 0;
        self.helper.last_at_ms = now;
        Ok(n)
    }
    fn require_tool(&self, key: &str) -> Result<(), String> {
        if self.tools.iter().any(|t| t == key) {
            Ok(())
        } else {
            Err("请先购买对应农具".into())
        }
    }

    pub fn normalize(&mut self) {
        self.plots.resize(18, None);
        self.unlocked = self.unlocked.clamp(6, 18);
        for slot in &mut self.plots {
            let Some(plot) = slot else {
                continue;
            };
            let Some(crop) = CROPS.iter().find(|c| c.key == plot.crop) else {
                *slot = None;
                continue;
            };
            plot.season = plot.season.clamp(1, crop.seasons);
            plot.yield_roll = plot.yield_roll.clamp(-3, 2);
            plot.boost_ms = plot.boost_ms.clamp(0, crop.hours * 3_600_000);
            plot.pests.truncate(3);
        }
        self.seeds.resize(CROPS.len(), 0);

        self.seeds.iter_mut().for_each(|n| *n = (*n).min(999_999));
        self.harvest.resize(CROPS.len(), 0);

        self.harvest
            .iter_mut()
            .for_each(|n| *n = (*n).min(1_000_000_000));
        self.level = self.level.clamp(1, 100);
        self.update_level();
        self.helper.stock.resize(CROPS.len(), 0);

        self.helper.targets.resize(18, None);
        self.helper.level = self.helper.level.min(2);
        self.helper.last_at_ms = self.helper.last_at_ms.max(0);
        self.helper.used_ms = self.helper.used_ms.clamp(0, 21_600_000);
        self.tools
            .retain(|t| TOOLS.iter().any(|(key, _, _, _)| *key == t));
        self.tools.sort();
        self.tools.dedup();
    }
    pub fn view(&self, index: usize, now_ms: i64) -> Option<PlotView> {
        let p = self.plots.get(index)?.as_ref()?;
        let c = CROPS.iter().find(|c| c.key == p.crop)?;
        let dur = c.hours * 3_600_000;
        if p.withered {
            return Some(PlotView {
                stage: 6,
                ripe: false,
                remaining_ms: 0,
                yield_n: 0,
                season: p.season,
                seasons: c.seasons,
                pests: Vec::new(),
                withered: true,
            });
        }
        let elapsed = now_ms
            .saturating_sub(p.planted_at)
            .saturating_add(p.boost_ms)
            .max(0);
        let ripe = elapsed >= dur;
        let pests = p
            .pests
            .iter()
            .filter(|pest| {
                pest.at_ms
                    <= now_ms.min(p.planted_at.saturating_add(dur.saturating_sub(p.boost_ms)))
                    && (pest.kind != PestKind::Dry || !raining(now_ms))
            })
            .map(|p| p.kind)
            .collect::<Vec<_>>();
        Some(PlotView {
            // Both flowering stages use the same artwork. Keep the stage IDs
            // stable while aligning the visual changes with the growth meter.
            stage: match elapsed.saturating_mul(100) / dur {
                0..15 => 0,
                15..40 => 1,
                40..70 => 2,
                70..85 => 3,
                85..100 => 4,
                _ => 5,
            },
            ripe,
            remaining_ms: dur.saturating_sub(elapsed).max(0),
            yield_n: if ripe {
                (i64::from(c.yield_n) + i64::from(p.yield_roll) - i64::from(pests.len() as u8) * 2)
                    .max(1) as u32
            } else {
                0
            },
            season: p.season,
            seasons: c.seasons,
            pests,
            withered: false,
        })
    }
    pub fn summary(&self, now_ms: i64) -> String {
        let ripe = (0..self.unlocked)
            .filter(|&i| self.view(i, now_ms).is_some_and(|v| v.ripe))
            .count();
        format!("{ripe} 块可收获")
    }
    pub fn plant(&mut self, index: usize, crop_key: &str, now_ms: i64) -> Result<(), String> {
        let c = CROPS
            .iter()
            .find(|c| c.key == crop_key)
            .ok_or("没有这种作物")?;
        if index >= self.unlocked {
            return Err("这块地还未开垦".into());
        }
        if self.level < c.level {
            return Err(format!("需要农场等级 {}", c.level));
        }
        if self
            .seeds
            .get(CROPS.iter().position(|x| x.key == crop_key).unwrap())
            .copied()
            .unwrap_or(0)
            == 0
        {
            return Err("种子不足".into());
        }
        if self.plots[index].is_some() {
            return Err("先收获或清理这块地".into());
        }
        self.seeds[CROPS.iter().position(|x| x.key == crop_key).unwrap()] -= 1;
        self.plots[index] = Some(Plot::sow(c, index, now_ms, 1));
        Ok(())
    }
    pub fn harvest_plot(&mut self, index: usize, now_ms: i64) -> Result<(String, u32), String> {
        let v = self.view(index, now_ms).ok_or("这块地没有作物")?;
        if !v.ripe {
            return Err("作物还没成熟".into());
        }
        let key = self.plots[index].as_ref().unwrap().crop.clone();
        let c = *CROPS.iter().find(|c| c.key == key).unwrap();
        let n = v.yield_n;
        let harvest_slot = CROPS.iter().position(|x| x.key == key).unwrap();
        self.harvest[harvest_slot] = self.harvest[harvest_slot]
            .saturating_add(n)
            .min(1_000_000_000);
        self.harvests = self.harvests.saturating_add(1);
        self.gain_exp(c.exp);
        let p = self.plots[index].as_mut().unwrap();
        if p.season < c.seasons {
            *p = Plot::sow(&c, index, now_ms, p.season + 1);
        } else {
            p.withered = true;
            p.pests.clear();
        }
        Ok((key, n))
    }
    pub fn sell_one(&mut self, index: usize, coins: &mut i64) -> Result<i64, String> {
        let price = CROPS.get(index).ok_or("没有这种作物")?.sell;
        let stock = self.harvest.get_mut(index).ok_or("库存不足")?;
        *stock = stock.checked_sub(1).ok_or("库存不足")?;
        *coins = coins.saturating_add(price);
        Ok(price)
    }

    pub fn sell_stack(&mut self, index: usize, coins: &mut i64) -> Result<i64, String> {
        let price = CROPS.get(index).ok_or("没有这种作物")?.sell;
        let stock = self
            .harvest
            .get_mut(index)
            .filter(|n| **n > 0)
            .ok_or("库存不足")?;
        let gain = i64::from(std::mem::take(stock)) * price;
        *coins = coins.saturating_add(gain);
        Ok(gain)
    }

    pub fn sell_all(&mut self, coins: &mut i64) -> i64 {
        let gain = self.barn_value();
        self.harvest.fill(0);
        *coins = coins.saturating_add(gain);
        gain
    }
    pub fn barn_value(&self) -> i64 {
        CROPS
            .iter()
            .zip(self.harvest.iter())
            .map(|(c, n)| i64::from(*n).saturating_mul(c.sell))
            .fold(0_i64, i64::saturating_add)
    }
    pub fn buy_seed(&mut self, key: &str, quantity: u32, coins: &mut i64) -> Result<(), String> {
        let (i, c) = CROPS
            .iter()
            .enumerate()
            .find(|(_, c)| c.key == key)
            .ok_or("没有这种种子")?;
        if self.level < c.level {
            return Err(format!("需要农场等级 {}", c.level));
        }
        if quantity > 999 {
            return Err("单次最多购买 999 粒".into());
        }
        let cost = c.seed.saturating_mul(quantity as i64);
        if quantity == 0 || *coins < cost {
            return Err("金币不足".into());
        }
        if self.seeds[i] > 999_999 - quantity {
            return Err("种子仓库已满".into());
        }
        *coins -= cost;
        self.seeds[i] += quantity;
        Ok(())
    }
    pub fn plot_price(&self) -> Option<i64> {
        PLOT_PRICES.get(self.unlocked.checked_sub(6)?).copied()
    }
    pub fn unlock_plot(&mut self, coins: &mut i64) -> Result<(), String> {
        let price = self.plot_price().ok_or("土地已全部开垦")?;
        if *coins < price {
            return Err("金币不足".into());
        }
        *coins -= price;
        self.plots[self.unlocked] = None;
        self.unlocked += 1;
        Ok(())
    }
    fn update_level(&mut self) {
        while self.level < 100 && self.exp >= u64::from(self.level) * 100 {
            self.exp -= u64::from(self.level) * 100;
            self.level += 1
        }
    }
    fn gain_exp(&mut self, amount: u64) {
        const CAP: u64 = 9_007_199_254_740_991;
        self.exp = self.exp.saturating_add(amount).min(CAP);
        self.update_level();
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FarmStats {
    pub level: u8,
    pub exp: u64,
    pub harvested: u64,
    pub ripe: usize,
    pub growing: usize,
    pub seeds: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sell_selected_stack_only_once_at_catalog_price() {
        let index = CROPS.iter().position(|c| c.key == "strawberry").unwrap();
        assert_eq!(CROPS[index].level, 6);
        let mut farm = Farm::default();
        farm.harvest[0] = 5;
        farm.harvest[index] = 3;
        let mut coins = 10;
        assert_eq!(farm.sell_stack(index, &mut coins), Ok(84));
        assert!(farm.sell_stack(index, &mut coins).is_err());
        assert!(farm.sell_stack(CROPS.len(), &mut coins).is_err());
        assert_eq!(coins, 94);
        assert_eq!(farm.barn_value(), 5 * CROPS[0].sell);
    }

    #[test]
    fn growth_stage_follows_elapsed_percentage_for_every_crop() {
        let mut farm = Farm {
            level: 100,
            ..Farm::default()
        };
        for (slot, crop) in CROPS.iter().enumerate() {
            farm.seeds[slot] = 1;
            farm.plant(0, crop.key, 0).unwrap();
            for (percent, stage) in [
                (0, 0),
                (14, 0),
                (15, 1),
                (39, 1),
                (40, 2),
                (69, 2),
                (70, 3),
                (85, 4),
                (99, 4),
                (100, 5),
            ] {
                let view = farm.view(0, crop.hours * 36_000 * percent).unwrap();
                assert_eq!(view.stage, stage, "{} at {}%", crop.key, percent);
            }
            farm.plots[0] = None;
        }
    }

    #[test]
    fn expansion_charges_only_the_displayed_price_for_next_plot() {
        let mut farm = Farm::default();
        for price in [
            1500, 2500, 4000, 5500, 7000, 8500, 10000, 10000, 10000, 10000, 10000, 10000,
        ] {
            assert_eq!(farm.plot_price(), Some(price));
            let unlocked = farm.unlocked;
            let mut coins = price - 1;
            assert!(farm.unlock_plot(&mut coins).is_err());
            assert_eq!((farm.unlocked, coins), (unlocked, price - 1));
            coins += 1;
            farm.unlock_plot(&mut coins).unwrap();
            assert_eq!((farm.unlocked, coins), (unlocked + 1, 0));
        }
        assert_eq!(farm.plot_price(), None);
        let mut coins = 10000;
        assert!(farm.unlock_plot(&mut coins).is_err());
        assert_eq!((farm.unlocked, coins), (18, 10000));
    }

    #[test]
    fn helper_upgrades_cost_more_than_previous_tier() {
        let mut farm = Farm::default();
        let mut coins = 20_000;
        let mut previous = 0;
        for (price, _) in HELPER_TIERS {
            let before = coins;
            farm.hire_helper(&mut coins, 1).unwrap();
            assert_eq!(before - coins, price);
            assert!(price > previous);
            previous = price;
        }
        assert!(farm.hire_helper(&mut coins, 1).is_err());
    }
    #[test]
    fn single_sale_preserves_other_crops_and_rejects_stale_clicks() {
        let mut farm = Farm::default();
        farm.harvest[0] = 1;
        farm.harvest[1] = 3;
        let mut coins = 7;
        assert_eq!(farm.sell_one(0, &mut coins), Ok(CROPS[0].sell));
        assert!(farm.sell_one(0, &mut coins).is_err());
        assert!(farm.sell_one(CROPS.len(), &mut coins).is_err());
        assert_eq!(coins, 7 + CROPS[0].sell);
        assert_eq!(farm.barn_value(), 3 * CROPS[1].sell);
        assert_eq!(farm.sell_all(&mut coins), 3 * CROPS[1].sell);
    }

    #[test]
    fn crop_growth_catches_up_offline_and_harvests() {
        let mut farm = Farm::default();
        farm.seeds[21] = 1;
        farm.plant(0, "sprout", 1_000).unwrap();
        assert!(!farm.view(0, 1_000 + 14 * 3_600_000).unwrap().ripe);
        assert!(farm.view(0, 1_000 + 15 * 3_600_000).unwrap().ripe);
        let (key, n) = farm.harvest_plot(0, 1_000 + 15 * 3_600_000).unwrap();
        assert_eq!(key, "sprout");
        assert!(n >= 1);
        assert!(farm.plots[0].as_ref().unwrap().withered);
    }
    #[test]
    fn multiseason_crop_regrows_from_halfway() {
        let mut farm = Farm {
            level: 5,
            ..Default::default()
        };
        farm.seeds[14] = 1;
        farm.plant(0, "pomelo", 0).unwrap();
        let (key, _) = farm.harvest_plot(0, 22 * 3_600_000).unwrap();
        assert_eq!(key, "pomelo");
        assert!(!farm.view(0, 22 * 3_600_000).unwrap().ripe);
        assert!(farm.view(0, 33 * 3_600_000).unwrap().ripe);
        assert_eq!(farm.plots[0].as_ref().unwrap().season, 2);
    }
    #[test]
    fn safe_bounds_and_inventory_sales() {
        let mut farm = Farm {
            unlocked: usize::MAX,
            plots: vec![None; 100],
            ..Default::default()
        };
        farm.seeds.clear();
        farm.harvest = vec![1];
        farm.normalize();
        assert_eq!(farm.plots.len(), 18);
        assert_eq!(farm.unlocked, 18);
        let mut coins = 0;
        farm.sell_all(&mut coins);
        assert!(coins > 0);
        assert!(farm.harvest.iter().all(|n| *n == 0));
    }
    #[test]
    fn purchases_level_curve_and_wallet_are_atomic() {
        let mut f = Farm::default();
        let mut wallet = 10_000;
        assert!(f.buy_seed("coconut", 1, &mut wallet).is_err());
        assert_eq!(wallet, 10_000);
        f.level = 9;
        f.buy_seed("coconut", 2, &mut wallet).unwrap();
        assert_eq!(wallet, 9_620);
        f.level = 1;
        f.exp = 99;
        f.gain_exp(1);
        assert_eq!(f.level, 2);
        assert_eq!(f.exp, 0);
    }
    #[test]
    fn tools_gate_batches_and_care_grants_exp() {
        let mut f = Farm::default();
        let mut wallet = 5_000;
        f.buy_tool("planter", &mut wallet).unwrap();
        assert_eq!(f.batch_plant("radish", 0).unwrap(), 3);
        f.plots[0].as_mut().unwrap().pests.push(Pest {
            kind: PestKind::Dry,
            at_ms: 1,
        });
        f.buy_tool("sprayer", &mut wallet).unwrap();
        assert_eq!(f.batch_water(2).unwrap(), 1);
        assert_eq!(f.exp, 2);
        assert!(f.batch_harvest(20 * 60 * 60 * 1000).is_err());
        f.buy_tool("sickle", &mut wallet).unwrap();
        assert_eq!(f.batch_harvest(20 * 60 * 60 * 1000).unwrap(), 3);
    }
    #[test]
    fn helper_catches_up_and_collects_once() {
        let mut f = Farm::default();
        let mut wallet = 3_000;
        f.plant(0, "radish", 0).unwrap();
        f.hire_helper(&mut wallet, 0).unwrap();
        f.helper.targets[0] = Some("radish".into());
        let got = f.collect_helper(6 * 60 * 60 * 1000).unwrap();
        assert!(got > 0);
        assert!(f.collect_helper(6 * 60 * 60 * 1000).is_err());
    }
    #[test]
    fn serde_and_normalize_keep_unlocked_plots() {
        let mut f = Farm {
            unlocked: 8,
            ..Default::default()
        };
        f.plots.resize(18, None);
        f.plots[7] = Some(Plot {
            crop: "apple".into(),
            planted_at: 5,
            season: 1,
            boost_ms: 0,
            yield_roll: 0,
            pests: vec![],
            withered: false,
        });
        let data = serde_json::to_vec(&f).unwrap();
        let mut loaded: Farm = serde_json::from_slice(&data).unwrap();
        loaded.normalize();
        assert_eq!(loaded.unlocked, 8);
        assert_eq!(loaded.plots.len(), 18);
        assert!(loaded.plots[7].is_some());
    }
}
