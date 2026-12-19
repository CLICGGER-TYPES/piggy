//! A helper works one batch at a time, cycling through designated plots.
//! A partial batch survives collection and restarts, but not a changed plant.
use super::{CROPS, Crop, Farm};
use serde::{Deserialize, Serialize};

const WINDOW: i64 = 6 * 3_600_000;
use super::HELPER_TIERS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Batch {
    index: usize,
    crop: String,
    planted_at: i64,
    remaining_ms: i64,
    amount: u32,
}

// Match the original economy: aim for 90% of manual earnings, capped
// at 400 coins per hour. Round to whole items and batches, accounting
// for one seed per batch. Prefer fewer batches at the same return.
fn recipe(crop: &Crop, level: usize) -> (i64, u32) {
    let manual = HELPER_TIERS[level].1 as f64
        * (i64::from(crop.yield_n) * crop.sell - crop.seed) as f64
        / crop.hours as f64;
    let cap = (manual * 0.92).min(400.);
    let target = (manual * 0.9).min(400.);
    let mut best = (WINDOW, 1);
    let mut distance = f64::INFINITY;
    for batches in 1..=60 {
        let amount =
            ((target * 6. / batches as f64 + crop.seed as f64) / crop.sell as f64).round() as u32;
        if !(1..=crop.yield_n).contains(&amount) {
            continue;
        }
        let net = ((i64::from(amount) * crop.sell - crop.seed) * batches) as f64 / 6.;
        if net <= 0. || net > cap {
            continue;
        }
        let candidate = ((WINDOW + batches - 1) / batches, amount);
        if net >= manual * 0.85 {
            return candidate;
        }
        let gap = (net - target).abs();
        if gap < distance {
            distance = gap;
            best = candidate;
        }
    }
    best
}

impl Farm {
    pub fn managed_plots(&self) -> usize {
        if !self.helper.hired {
            return 0;
        }
        self.unlocked
            .min(HELPER_TIERS[usize::from(self.helper.level.min(2))].1)
    }

    fn prepare_batch(&mut self, at: i64) -> Option<Batch> {
        let managed = self.managed_plots();
        for offset in 0..managed {
            let index = (self.helper.cursor % managed + offset) % managed;
            if self.plots[index].as_ref().is_some_and(|p| p.withered) {
                self.plots[index] = None;
            }
            let target = self.plots[index]
                .as_ref()
                .map(|plot| &plot.crop)
                .or(self.helper.targets[index].as_ref());
            let Some(crop) = CROPS
                .iter()
                .find(|c| target.is_some_and(|key| key == c.key))
            else {
                continue;
            };
            self.helper.targets[index] = Some(crop.key.to_owned());
            if self.plots[index].is_none() && self.plant(index, crop.key, at).is_err() {
                continue;
            }
            let (remaining_ms, amount) = recipe(crop, usize::from(self.helper.level.min(2)));
            return Some(Batch {
                index,
                crop: crop.key.to_owned(),
                planted_at: self.plots[index].as_ref()?.planted_at,
                remaining_ms,
                amount,
            });
        }
        None
    }

    /// Use on a preview for display and on the save candidate before actions.
    /// Time spent without seeds or with a full store never accrues as credit.
    pub fn settle_helper(&mut self, now: i64) {
        let managed = self.managed_plots();
        if managed == 0 || now < self.helper.last_at_ms {
            return;
        }
        let mut at = self.helper.last_at_ms;
        let mut remaining = now.saturating_sub(at).min(WINDOW - self.helper.used_ms);
        self.helper.last_at_ms = now;
        self.helper.pending = self.helper.pending.take().filter(|b| {
            b.index < managed
                && (1..=WINDOW).contains(&b.remaining_ms)
                && self.plots[b.index].as_ref().is_some_and(|p| {
                    !p.withered && p.crop == b.crop && p.planted_at == b.planted_at
                })
        });
        while self.helper.used_ms < WINDOW {
            let Some(mut job) = self
                .helper
                .pending
                .take()
                .or_else(|| self.prepare_batch(at))
            else {
                break;
            };
            let elapsed = remaining.min(job.remaining_ms);
            at = at.saturating_add(elapsed);
            remaining -= elapsed;
            job.remaining_ms -= elapsed;
            self.helper.used_ms += elapsed;
            if job.remaining_ms > 0 {
                self.helper.pending = Some(job);
                break;
            }
            let Some(slot) = CROPS.iter().position(|c| c.key == job.crop) else {
                break;
            };
            self.harvests = self.harvests.saturating_add(1);
            self.helper.stock[slot] =
                self.helper.stock[slot].saturating_add(job.amount.min(CROPS[slot].yield_n));
            self.plots[job.index] = None;
            self.helper.cursor = (job.index + 1) % managed;
            if self.helper.used_ms < WINDOW {
                let _ = self.plant(job.index, &job.crop, at);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn staffed() -> Farm {
        let mut farm = Farm::default();
        let mut wallet = 10000;
        farm.buy_seed("radish", 40, &mut wallet).unwrap();
        farm.plant(0, "radish", 1000).unwrap();
        farm.hire_helper(&mut wallet, 1000).unwrap();
        farm
    }

    #[test]
    fn offline_and_polled_work_match_and_use_seeds() {
        let mut offline = staffed();
        let start = offline.seeds.clone();
        let mut polled = offline.clone();
        offline.settle_helper(1000 + WINDOW);
        for i in 1..=360 {
            polled.settle_helper(1000 + i * 60_000);
        }
        assert_eq!(offline, polled);
        assert_ne!(offline.seeds, start);
        let stock = offline.helper.stock.clone();
        offline.settle_helper(1000 + 3 * WINDOW);
        assert_eq!(offline.helper.stock, stock);
    }

    #[test]
    fn no_credit_for_time_without_seeds_or_while_clock_runs_backwards() {
        let mut farm = staffed();
        farm.seeds.fill(0);
        farm.settle_helper(1000 + WINDOW);
        let stock = farm.helper.stock.clone();
        assert!(stock.iter().any(|n| *n > 0));
        farm.settle_helper(1000);
        farm.settle_helper(1000 + WINDOW * 3);
        assert_eq!(farm.helper.stock, stock);
    }
}
