use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn apply_auto_fish(
        &mut self,
        on: bool,
        minutes: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if on && self.has_activity() {
            self.request_switch(SwitchTarget::AutoFishing(minutes), window, cx);
            return;
        }
        let minutes = minutes.clamp(30, 240);
        let every = if on { minutes * 60_000 } else { 0 };
        let at = if on { now_ms() + every } else { 0 };
        let change = PendingChange::AutoFish { on, at, every };
        let mut candidate = self.save.clone();
        if let Some(pig) = candidate.as_mut().and_then(|save| save.pig.as_object_mut()) {
            pig.insert("autoFish".to_string(), Value::Bool(on));
            pig.insert("autoFishAt".to_string(), Value::from(at));
            pig.insert("autoFishEvery".to_string(), Value::from(every));
        }
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.auto_fish_generation = self.auto_fish_generation.wrapping_add(1);
        let succeeded = result.is_ok();
        self.notice = Some(match result {
            Ok(_) if on => format!("自动钓鱼已开启：每 {minutes} 分钟收一竿（已保存）"),
            Ok(_) => "自动钓鱼已关闭（已保存）".to_string(),
            Err(error) => format!("自动钓鱼保存失败，可点重试：{error}"),
        });
        if on && succeeded {
            self.start_auto_fish_timer(cx);
        }
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn start_auto_fish_timer(&mut self, cx: &mut Context<Self>) {
        if !self.view.extension_enabled("fishing")
            || !self.view.auto_fish
            || self.retry_save.is_some()
        {
            return;
        }
        self.auto_fish_generation = self.auto_fish_generation.wrapping_add(1);
        let generation = self.auto_fish_generation;
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_secs(1)).await;
                let keep_going = this
                    .update(cx, |state, cx| {
                        if state.auto_fish_generation != generation {
                            return false;
                        }
                        if !state.view.auto_fish {
                            return false;
                        }
                        let at = state.view.auto_fish_at;
                        if at > 0 && now_ms() >= at {
                            state.settle_auto_fish_now(cx);
                            cx.notify();
                            false
                        } else {
                            cx.notify();
                            true
                        }
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn ensure_auto_fish_timer(&mut self, cx: &mut Context<Self>) {
        if self.view.auto_fish && self.auto_fish_generation == 0 && self.retry_save.is_none() {
            self.start_auto_fish_timer(cx);
        }
    }

    pub(crate) fn settle_auto_fish_now(&mut self, cx: &mut Context<Self>) {
        self.auto_fish_generation = self.auto_fish_generation.wrapping_add(1);
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let Some(catch) = catch_auto_fish(&mut candidate, now_ms(), 1) else {
            self.notice = Some("自动钓鱼没有可结算的鱼。".to_string());
            cx.notify();
            return;
        };
        let dex = candidate
            .owner
            .get("dex")
            .cloned()
            .unwrap_or_else(|| self.view.dex.clone());
        let at = candidate
            .pig
            .get("autoFishAt")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let fish_list = candidate
            .pig
            .get("fishing")
            .and_then(|fishing| fishing.get("bag"))
            .cloned()
            .unwrap_or_else(|| self.view.fish_list.clone());
        let change = PendingChange::AutoFishCatch { dex, at, fish_list };
        let message = if catch.count > 1 {
            format!(
                "自动钓鱼：收 {} 条，首条「{}」{}",
                catch.count, catch.label, catch.emoji
            )
        } else {
            format!("自动钓鱼：钓到「{}」{}", catch.label, catch.emoji)
        };
        let result = self.save_change(candidate, change);
        let succeeded = result.is_ok();
        self.notice = Some(match result {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("自动钓鱼保存失败，可点重试：{error}"),
        });
        if succeeded && self.view.auto_fish {
            self.start_auto_fish_timer(cx);
        }
        cx.notify();
    }
}

impl PiggyPanel {
    pub(crate) fn apply_auto_upgrade(
        &mut self,
        kind: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        match piggy_core::fishing::automation::buy_upgrade(&mut candidate, kind) {
            Ok(coins) => {
                let view = PanelView::from_native(&candidate);
                self.notice = Some(
                    match self.save_change(candidate, PendingChange::View(view)) {
                        Ok(_) => format!("升级完成，剩余 {coins}🪙"),
                        Err(error) => format!("升级保存失败，可点重试：{error}"),
                    },
                );
            }
            Err(error) => self.notice = Some(error),
        }
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn apply_collect_auto_fish(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let (moved, left) = piggy_core::fishing::automation::collect(&mut candidate);
        let view = PanelView::from_native(&candidate);
        self.notice = Some(
            match self.save_change(candidate, PendingChange::View(view)) {
                Ok(_) if moved > 0 && left > 0 => {
                    format!("收了 {moved} 条鱼，鱼篓满了，还剩 {left} 条")
                }
                Ok(_) if moved > 0 => format!("收了 {moved} 条鱼，鱼篓已空"),
                Ok(_) => format!("鱼篓满了，还剩 {left} 条等位置"),
                Err(error) => format!("收鱼保存失败，可点重试：{error}"),
            },
        );
        self.resize_panel(window, cx);
        cx.notify();
    }
}
