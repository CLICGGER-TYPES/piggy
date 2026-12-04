use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_stats(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.route = Route::Home;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });
        let coin = self
            .save
            .as_ref()
            .map(piggy_core::stats::coin_stats)
            .unwrap_or(piggy_core::stats::CoinStats {
                coins: self.view.coins,
                income: 0,
                expense: 0,
            });
        let fish_has_history = self
            .save
            .as_ref()
            .is_some_and(piggy_core::stats::has_fish_history);
        let fish = self
            .save
            .as_ref()
            .map(|save| {
                piggy_core::stats::fishing_stats_since(
                    save,
                    stats_since_ms(self.stats_range, now_ms()),
                )
            })
            .unwrap_or_else(|| piggy_core::stats::FishingStats {
                caught: self
                    .view
                    .fish_list
                    .as_array()
                    .map(|fish| fish.len() as i64)
                    .unwrap_or(0),
                ..Default::default()
            });
        let coin_history = coin_history_buckets(&self.save, self.stats_range, now_ms());
        let range_income: i64 = coin_history.iter().map(|(_, income, _)| *income).sum();
        let range_expense: i64 = coin_history.iter().map(|(_, _, expense)| *expense).sum();
        let mut range_control = div().flex().gap(px(4.)).mb(px(4.));
        for range in [StatsRange::Day, StatsRange::Week, StatsRange::Month] {
            range_control = range_control.child(
                mini_button(
                    gpui::SharedString::from(format!("stats-range-{}", range.label())),
                    range.label(),
                    self.stats_range == range,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.stats_range = range;
                    cx.notify();
                })),
            );
        }
        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
            .child(app_header("📊", "统计", None, on_back))
            .child(key_value_row("🪙 当前金币", format!("{} 🪙", coin.coins)))
            .child(range_control)
            .child(key_value_row("📈 区间收入", format!("{} 🪙", range_income)))
            .child(key_value_row(
                "📉 区间支出",
                format!("{} 🪙", range_expense),
            ))
            .child(section_title(
                "钓鱼战绩",
                Some(if fish_has_history { "区间" } else { "全期" }.into()),
            ))
            .child(key_value_row("🐟 钓获总数", format!("{} 条", fish.caught)))
            .child(key_value_row("📏 最大尺寸", format!("{} cm", fish.max_cm)))
            .child(
                div()
                    .pt(px(6.))
                    .text_size(px(11.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child("稀有度分布"),
            )
            .child(key_value_row("普通", fish.common.to_string()))
            .child(key_value_row("少见", fish.uncommon.to_string()))
            .child(key_value_row("稀有", fish.rare.to_string()))
            .child(key_value_row("传说", fish.legend.to_string()))
            .child(
                div()
                    .mt(px(8.))
                    .child(section_title(
                        self.stats_range.title(),
                        Some("收入/支出".into()),
                    ))
                    .child(if coin_history.is_empty() {
                        empty_state("暂无按天记录")
                    } else {
                        stats_coin_chart(&coin_history)
                    }),
            )
            .child(
                div()
                    .mt(px(8.))
                    .child(section_title("鱼获尺寸分布", Some("cm".into())))
                    .child(stats_size_chart(fish.size_buckets)),
            )
    }
}
