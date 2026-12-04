use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn apply_auto_fish(
        &mut self,
        on: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let every = if on {
            i64::try_from(activity_duration_seconds(30)).unwrap_or(1_800) * 1_000
        } else {
            0
        };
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
        let interval = if every > 0 {
            format_clock((every / 1_000) as u64)
        } else {
            "—".to_string()
        };
        self.notice = Some(match result {
            Ok(_) if on => format!("自动钓鱼已开启：每 {interval} 收一竿（已保存）"),
            Ok(_) => "自动钓鱼已关闭（已保存）".to_string(),
            Err(error) => format!("自动钓鱼保存失败，可点重试：{error}"),
        });
        if on && succeeded {
            self.start_auto_fish_timer(cx);
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn start_auto_fish_timer(&mut self, cx: &mut Context<Self>) {
        if !self.view.auto_fish || self.retry_save.is_some() {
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
