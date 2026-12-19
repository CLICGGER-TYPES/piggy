use super::{Crop, Farm, Pest, PestKind, Plot};

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;
pub const FERTILIZERS: [(&str, i64, i64); 3] = [
    ("普通肥料", 500, 2 * HOUR),
    ("快速肥料", 800, 7 * HOUR / 2),
    ("急速肥料", 1000, 5 * HOUR),
];

// Keep weather and pest schedules stable across offline catch-up and
// repeated previews. A day is keyed in UTC, independent of the host OS.
fn mix(mut n: u64) -> u64 {
    n = (n ^ (n >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94d049bb133111eb);
    n ^ (n >> 31)
}

pub fn raining(now: i64) -> bool {
    mix(now.div_euclid(DAY) as u64) & 1 != 0
}

pub(super) fn next_pest(now: i64, index: usize, kind: PestKind) -> i64 {
    let bits = mix(now as u64 ^ ((index as u64 + 1) << 32) ^ (kind as u64 + 1));
    let uniform = ((bits >> 32) as f64 + 1.) / (u32::MAX as f64 + 2.);
    let wait = (-uniform.ln() * 4. * HOUR as f64).round() as i64;
    let mut at = now.saturating_add(wait.max(1));
    if kind == PestKind::Dry {
        for _ in 0..30 {
            if !raining(at) {
                break;
            }
            at = at.saturating_add(DAY - at.rem_euclid(DAY));
        }
    }
    at
}

impl Plot {
    pub(super) fn sow(crop: &Crop, index: usize, now: i64, season: u8) -> Self {
        let offset = if season > 1 { crop.hours * HOUR / 2 } else { 0 };
        Self {
            crop: crop.key.to_owned(),
            season,
            planted_at: now.saturating_sub(offset),
            yield_roll: (mix((now as u64).wrapping_add(index as u64)) % 6) as i8 - 3,
            pests: [PestKind::Weed, PestKind::Bug, PestKind::Dry]
                .into_iter()
                .map(|kind| Pest {
                    kind,
                    at_ms: next_pest(now, index, kind),
                })
                .collect(),
            ..Self::default()
        }
    }
}

impl Farm {
    pub fn fertilize(
        &mut self,
        index: usize,
        grade: usize,
        now: i64,
        coins: &mut i64,
    ) -> Result<String, String> {
        let &(label, cost, boost) = FERTILIZERS.get(grade).ok_or("没有这种肥料")?;
        let view = self.view(index, now).ok_or("这块地没有作物")?;
        if view.ripe || view.withered {
            return Err("请选择正在生长的作物".into());
        }
        if *coins < cost {
            return Err(format!("需要 {cost} 金币"));
        }
        *coins -= cost;
        let plot = self.plots[index].as_mut().unwrap();
        plot.boost_ms += boost.min(view.remaining_ms);
        Ok(format!("第 {} 块地已施用{label}", index + 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fertilizer_cannot_charge_for_a_finished_plant() {
        let mut farm = Farm::default();
        let mut coins = 1500;
        farm.plant(0, "radish", 0).unwrap();
        farm.fertilize(0, 1, 11 * HOUR, &mut coins).unwrap();
        assert!(farm.view(0, 11 * HOUR).unwrap().ripe);
        assert!(farm.fertilize(0, 0, 11 * HOUR, &mut coins).is_err());
        assert_eq!(coins, 700);
    }

    #[test]
    fn rain_prevents_drought_and_care_cannot_repeat() {
        let mut farm = Farm::default();
        let rain = (1..32).map(|day| day * DAY).find(|&t| raining(t)).unwrap();
        farm.plant(0, "radish", rain).unwrap();
        farm.plots[0].as_mut().unwrap().pests = vec![
            Pest {
                kind: PestKind::Dry,
                at_ms: rain,
            },
            Pest {
                kind: PestKind::Bug,
                at_ms: rain,
            },
        ];
        assert_eq!(farm.care_plot(0, rain, None), Ok(1));
        assert!(farm.care_plot(0, rain, None).is_err());
        assert_eq!(farm.exp, 2);
    }
}
