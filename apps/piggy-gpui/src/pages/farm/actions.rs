use super::drawer::Category;
use super::*;
use piggy_core::farm::TOOLS;

impl FarmUi {
    pub(crate) fn return_to_garden(&mut self) {
        if self.selected >= 6 {
            self.selected = 0;
        }
        self.open(Tab::Plots, false);
    }

    fn open(&mut self, tab: Tab, big: bool) {
        self.drawer_big = big;
        self.tab = tab;
        self.confirm = None;
        self.hand = Hand::Auto;
    }

    pub(super) fn choose_seed(&mut self, index: usize) {
        self.seed = index;
        self.focus = index;
        self.category = Category::for_crop(index);
    }

    fn arm_shovel(&mut self, i: usize) {
        self.hand = Hand::Shovel;
        self.confirm = Some(i);
    }

    fn take_shovel(&mut self, i: usize) -> bool {
        let armed = self.hand == Hand::Shovel && self.confirm == Some(i);
        self.hand = Hand::Auto;
        self.confirm = None;
        armed
    }
}

impl PiggyPanel {
    pub(super) fn show_store(&mut self, tab: Tab, big: bool, cx: &mut Context<Self>) {
        self.farm_ui.open(tab, big);
        self.notice = None;
        cx.notify()
    }

    pub(super) fn run_tool(&mut self, idx: usize, big: bool, cx: &mut Context<Self>) {
        let Some(farm) = self.save.as_ref().map(|s| &s.farm) else {
            return;
        };
        if !farm.tools.iter().any(|k| k == TOOLS[idx].0) {
            self.show_store(Tab::Tools, big, cx);
            return;
        }
        let seed = self.farm_ui.seed;
        if idx == 0 && farm.seeds[seed] == 0 {
            self.farm_ui.choose_seed(seed);
            self.show_store(Tab::Seeds, big, cx);
            return;
        }
        self.farm_ui.open(Tab::Plots, big);
        self.play_farm_action(cx, |save, now| {
            let f = &mut save.farm;
            let n = match idx {
                0 => f.batch_plant(CROPS[seed].key, now),
                1 => f.batch_water(now),
                2 => f.batch_harvest(now),
                3 => f.batch_clear(false),
                _ => return Err("没有这种农具".into()),
            }?;
            Ok(format!("{} · {n} 块地", TOOLS[idx].2))
        });
    }

    // A board click can never confirm a destructive action. Only the explicit
    // confirmation in the inspector is allowed to consume a shovel request.
    pub(super) fn shovel(&mut self, i: usize, cx: &mut Context<Self>) {
        if !self.farm_ui.take_shovel(i) {
            self.farm_ui.arm_shovel(i);
            self.notice = None;
            cx.notify();
            return;
        }
        self.play_farm_action(cx, |save, _| {
            save.farm.clear_plot(i, true)?;
            Ok(format!("已铲除第 {} 块地的作物", i + 1))
        });
    }

    pub(super) fn apply_fertilizer(&mut self, grade: usize, big: bool, cx: &mut Context<Self>) {
        self.farm_ui.open(Tab::Plots, big);
        self.farm_ui.hand = Hand::Fert(grade);
        self.use_plot(self.farm_ui.selected, big, cx);
    }

    pub(super) fn use_plot(&mut self, i: usize, big: bool, cx: &mut Context<Self>) {
        let Some(mut f) = self.save.as_ref().map(|s| s.farm.clone()) else {
            return;
        };
        let now = now_ms();
        f.settle_helper(now);
        let seed = self.farm_ui.seed;
        let hand = self.farm_ui.hand;
        let confirm = hand == Hand::Auto && self.farm_ui.confirm == Some(i);
        self.farm_ui.open(Tab::Plots, big);
        self.notice = None;
        if let Hand::Fert(grade) = hand {
            self.play_farm_with_wallet(cx, |s, now, coins| s.farm.fertilize(i, grade, now, coins));
            return;
        }
        if i >= f.unlocked {
            if i != f.unlocked || !confirm {
                if i == f.unlocked {
                    self.farm_ui.confirm = Some(i);
                } else {
                    self.notice = Some(format!("请先开垦第 {} 块地", f.unlocked + 1));
                }
                cx.notify();
                return;
            }
            self.play_farm_with_wallet(cx, |s, _, coins| {
                s.farm.unlock_plot(coins)?;
                Ok(format!("已开垦第 {} 块地", i + 1))
            });
            return;
        }
        match f.view(i, now) {
            None if f.seeds[seed] == 0 => {
                self.farm_ui.choose_seed(seed);
                self.show_store(Tab::Seeds, big, cx);
            }
            None => self.play_farm_action(cx, |s, now| {
                s.farm.plant(i, CROPS[seed].key, now)?;
                Ok(format!("已播种{}", CROPS[seed].label))
            }),
            Some(v) if v.withered => self.play_farm_action(cx, |s, _| {
                s.farm.clear_plot(i, false)?;
                Ok("已清理枯株".into())
            }),
            Some(v) if v.ripe => self.play_farm_action(cx, |s, now| {
                let (_, n) = s.farm.harvest_plot(i, now)?;
                Ok(format!("收获 {n} 份作物"))
            }),
            Some(v) if !v.pests.is_empty() => self.play_farm_action(cx, |s, now| {
                let n = s.farm.care_plot(i, now, None)?;
                Ok(format!("已照料 {n} 项"))
            }),
            Some(_) => cx.notify(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaving_big_farm_cancels_actions_outside_the_six_visible_beds() {
        let mut ui = FarmUi {
            selected: 15,
            seed: 2,
            ..Default::default()
        };
        ui.open(Tab::Plots, true);
        ui.arm_shovel(15);
        ui.return_to_garden();
        assert_eq!(ui.selected, 0);
        assert_eq!(ui.seed, 2);
        assert!(!ui.take_shovel(15));
        assert!(ui.visible_tab(false) == Tab::Plots);
    }

    #[test]
    fn shovel_confirmation_is_single_use_and_bound_to_plot_and_tab() {
        let mut ui = FarmUi::default();
        ui.arm_shovel(2);
        assert!(!ui.take_shovel(1));
        ui.arm_shovel(2);
        ui.open(Tab::Tools, false);
        assert!(!ui.take_shovel(2));
        ui.arm_shovel(2);
        assert!(ui.take_shovel(2));
        assert!(!ui.take_shovel(2));
    }
    #[test]
    fn chosen_seed_keeps_its_catalog_index_and_shelf() {
        let mut ui = FarmUi::default();
        let apple = CROPS.iter().position(|c| c.key == "apple").unwrap();
        ui.choose_seed(apple);
        ui.open(Tab::Plots, true);
        assert_eq!(ui.seed, apple);
        assert_eq!(ui.focus, apple);
        assert_eq!(ui.category, Category::Fruit);
    }
}
