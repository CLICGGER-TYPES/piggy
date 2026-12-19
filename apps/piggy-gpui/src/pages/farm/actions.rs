use super::*;

#[derive(Clone, Copy)]
pub(super) enum Smart {
    Harvest,
    Care,
    Clear,
    Plant,
    Shop,
}
impl Smart {
    pub(super) fn next(f: &Farm, now: i64, seed: usize) -> Self {
        let views = (0..f.unlocked)
            .filter_map(|i| f.view(i, now))
            .collect::<Vec<_>>();
        if views.iter().any(|v| v.ripe) {
            Self::Harvest
        } else if views.iter().any(|v| !v.pests.is_empty()) {
            Self::Care
        } else if views.iter().any(|v| v.withered) {
            Self::Clear
        } else if f.seeds[seed] > 0 && views.len() < f.unlocked {
            Self::Plant
        } else {
            Self::Shop
        }
    }
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Harvest => "一键收获",
            Self::Care => "一键照料",
            Self::Plant => "播种",
            Self::Shop => "去买种子",
            Self::Clear => "清理枯株",
        }
    }
}
impl PiggyPanel {
    pub(super) fn show_store(&mut self, tab: Tab, big: bool, cx: &mut Context<Self>) {
        self.farm_ui.drawer_big = big;
        self.farm_ui.tab = tab;
        self.farm_ui.drawer_page = 0;
        self.farm_ui.confirm = None;
        self.notice = None;
        cx.notify()
    }
    pub(super) fn smart(&mut self, action: Smart, big: bool, cx: &mut Context<Self>) {
        if matches!(action, Smart::Shop) {
            self.show_store(Tab::Seeds, big, cx);
            return;
        }
        let key = CROPS[self.farm_ui.seed].key;
        self.play_farm_action(cx, |save, now| {
            let f = &mut save.farm;
            let mut count = 0;
            for i in 0..f.unlocked {
                let done = match action {
                    Smart::Harvest => f.harvest_plot(i, now).is_ok(),
                    Smart::Care => f.care_plot(i, now, None).is_ok(),
                    Smart::Clear => f.clear_plot(i, false).is_ok(),
                    Smart::Plant => f.plots[i].is_none() && f.plant(i, key, now).is_ok(),
                    Smart::Shop => false,
                };
                count += usize::from(done);
            }
            Ok(format!("{} · {count} 块地", action.label()))
        })
    }
    pub(super) fn use_plot(&mut self, i: usize, big: bool, cx: &mut Context<Self>) {
        let Some(f) = self.save.as_ref().map(|s| &s.farm) else {
            return;
        };
        let hand = if big { self.farm_ui.hand } else { Hand::Auto };
        let seed = if let Hand::Seed(s) = hand {
            s
        } else {
            self.farm_ui.seed
        };
        let confirm = self.farm_ui.confirm.take() == Some(i);
        if i >= f.unlocked && (!confirm || i != f.unlocked) {
            self.notice = Some(if i == f.unlocked {
                self.farm_ui.confirm = Some(i);
                format!("再点一次，花 {PLOT_PRICE} 金币开垦")
            } else {
                format!("请先开垦第 {} 块地", f.unlocked + 1)
            });
            cx.notify();
            return;
        }
        if i < f.unlocked {
            if f.plots[i].is_none()
                && matches!(hand, Hand::Auto | Hand::Seed(_))
                && f.seeds[seed] == 0
            {
                self.show_store(Tab::Seeds, big, cx);
                return;
            }
            if hand == Hand::Shovel && f.plots[i].is_some() && !confirm {
                self.farm_ui.confirm = Some(i);
                self.notice = Some("再点一次确认铲除作物".into());
                cx.notify();
                return;
            }
        }
        self.play_farm_with_wallet(cx, |save, now, coins| {
            let f = &mut save.farm;
            if i == f.unlocked {
                f.unlock_plot(coins)?;
                return Ok(format!("已开垦第 {} 块地", i + 1));
            }
            if i > f.unlocked {
                return Err("请按顺序开垦".into());
            }
            match hand {
                Hand::Shovel => {
                    f.clear_plot(i, true)?;
                    Ok("已清理地块".into())
                }
                Hand::Fert(grade) => f.fertilize(i, grade, now, coins),
                Hand::Care => Ok(format!(
                    "已处理 {} 项虫草或缺水",
                    f.care_plot(i, now, None)?
                )),
                Hand::Seed(_) | Hand::Auto if f.plots[i].is_none() => {
                    f.plant(i, CROPS[seed].key, now)?;
                    Ok(format!("已播种{}", CROPS[seed].label))
                }
                Hand::Seed(_) => Err("请在空地上播种".into()),
                Hand::Auto => {
                    let v = f.view(i, now).ok_or("地块为空")?;
                    if v.withered {
                        f.clear_plot(i, false)?;
                        Ok("已清理枯株".into())
                    } else if v.ripe {
                        let (_, n) = f.harvest_plot(i, now)?;
                        Ok(format!("收获 {n} 份作物"))
                    } else if !v.pests.is_empty() {
                        f.care_plot(i, now, None)?;
                        Ok("已照料作物".into())
                    } else {
                        Ok(format!("距成熟 {}", countdown(v.remaining_ms)))
                    }
                }
            }
        })
    }
}
