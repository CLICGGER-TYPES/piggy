use crate::*;
use gpui::{img, prelude::*};
use piggy_core::achievements::AchievementView;

impl PiggyPanel {
    pub(super) fn render_achievements(
        &mut self,
        content: gpui::Stateful<Div>,
        detail: Option<&DexDetail>,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let entries = &self.view.achievements;
        let total = entries.len();
        let earned = entries.iter().filter(|entry| entry.acquired).count();
        let on_back = cx.listener(|this, _, window, cx| this.dex_back(window, cx));
        let content = content.child(app_header(
            "🏆",
            "小猪成就",
            Some(format!("{earned}/{total}").into()),
            on_back,
        ));
        if let Some(entry) =
            detail.and_then(|detail| entries.iter().find(|e| e.def.key == detail.key))
        {
            return content
                .child(
                    div()
                        .id("achievement-back")
                        .flex_none()
                        .py(px(7.))
                        .cursor_pointer()
                        .text_size(px(12.))
                        .text_color(rgb(0x578d7f))
                        .child("‹ 返回成就列表")
                        .on_click(cx.listener(|this, _, window, cx| this.dex_back(window, cx))),
                )
                .child(achievement_detail(entry));
        }

        let active = self.dex_browser.achievement_filter;
        let progress = self.dex_browser.achievement_progress;
        let filters = ["全部", "已获得", "未获得"].into_iter().enumerate().fold(
            segmented_control().flex_none().mt(px(0.)),
            |row, (index, label)| {
                row.child(
                    segment_button(("achievement-filter", index), label, active == index)
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.dex_browser.achievement_filter = index;
                            this.reset_achievement_scroll();
                            cx.notify();
                        })),
                )
            },
        );
        let sorting = ["分类排列", "快达成优先"].into_iter().enumerate().fold(
            segmented_control().flex_none().mt(px(5.)),
            |row, (index, label)| {
                row.child(
                    segment_button(("achievement-sort", index), label, progress == (index == 1))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.dex_browser.achievement_progress = index == 1;
                            this.reset_achievement_scroll();
                            cx.notify();
                        })),
                )
            },
        );
        let mut visible: Vec<_> = entries
            .iter()
            .filter(|entry| active == 0 || entry.acquired == (active == 1))
            .collect();
        let content = content
            .child(
                div()
                    .flex_none()
                    .text_size(px(12.))
                    .line_height(px(19.))
                    .py(px(4.))
                    .mb(px(7.))
                    .child("每一枚小猪徽章，都记着一段一起经历的日常。"),
            )
            .child(filters)
            .child(sorting)
            .child(
                div()
                    .flex_none()
                    .my(px(10.))
                    .text_size(px(11.))
                    .text_color(rgb(theme::TEXT_2))
                    .child(format!("显示 {} / {total} 项", visible.len())),
            );
        if visible.is_empty() {
            return content.child(empty_state(match active {
                1 => "还没有获得成就，慢慢积累吧",
                2 => "当前成就都已获得",
                _ => "暂无成就",
            }));
        }
        if progress {
            let ratio = |entry: &AchievementView| {
                (entry.progress as f64 / entry.def.target.max(1) as f64).clamp(0., 1.)
            };
            visible.sort_by(|a, b| {
                a.acquired
                    .cmp(&b.acquired)
                    .then_with(|| ratio(b).total_cmp(&ratio(a)))
            });
            return content.child(achievement_grid(visible, cx));
        }
        let mut groups = Vec::new();
        for entry in &visible {
            if !groups.contains(&entry.def.group) {
                groups.push(entry.def.group);
            }
        }
        groups.into_iter().fold(content, |content, group| {
            content
                .child(
                    div()
                        .flex_none()
                        .mt(px(9.))
                        .mb(px(7.))
                        .text_size(px(12.))
                        .font_weight(FontWeight(800.))
                        .child(group),
                )
                .child(achievement_grid(
                    visible.iter().copied().filter(|e| e.def.group == group),
                    cx,
                ))
        })
    }
}

fn achievement_grid<'a>(
    entries: impl IntoIterator<Item = &'a AchievementView>,
    cx: &mut Context<PiggyPanel>,
) -> Div {
    entries.into_iter().fold(
        div().flex_none().grid().grid_cols(2).gap(px(10.)),
        |grid, entry| {
            let key = entry.def.key;
            grid.child(
                div()
                    .id(key)
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .px(px(6.))
                    .py(px(12.))
                    .rounded(px(18.))
                    .border_1()
                    .border_color(rgb(if entry.acquired { 0xc5ddba } else { 0xe8e2d5 }))
                    .bg(rgb(if entry.acquired { 0xf3faf0 } else { 0xfffdf7 }))
                    .text_color(rgb(0x514341))
                    .cursor_pointer()
                    .hover(|style| style.border_color(rgb(0x81b5a6)))
                    .child(badge(entry, 74.))
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::BOLD)
                            .text_center()
                            .child(entry.def.label),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(0x81786d))
                            .child(progress_label(entry)),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_dex_entry(DexSection::Achievements, key, window, cx);
                    })),
            )
        },
    )
}

fn badge(entry: &AchievementView, edge: f32) -> impl IntoElement {
    img(format!("piggy-badge/{}", entry.def.key))
        .size(px(edge))
        .object_fit(gpui::ObjectFit::Contain)
        .grayscale(!entry.acquired)
        .opacity(if entry.acquired { 1. } else { 0.48 })
}

fn progress_label(entry: &AchievementView) -> String {
    if entry.acquired {
        "已获得".into()
    } else {
        format!("{}/{} {}", entry.progress, entry.def.target, entry.def.unit)
    }
}

fn achievement_detail(entry: &AchievementView) -> Div {
    let date = if entry.acquired {
        entry
            .first_at
            .filter(|_| !entry.recovered)
            .and_then(|at| Local.timestamp_millis_opt(at).single())
            .map(|at| format!("获得于 {}", at.format("%Y/%m/%d")))
            .unwrap_or_else(|| "旧存档补录 · 完成日期未知".into())
    } else {
        "解锁后永久保留这枚小猪徽章".into()
    };
    div()
        .flex()
        .flex_col()
        .flex_none()
        .items_center()
        .gap(px(12.))
        .px(px(16.))
        .py(px(21.))
        .mt(px(5.))
        .text_center()
        .rounded(px(22.))
        .border_1()
        .border_color(rgb(if entry.acquired { 0xc5ddba } else { 0xe8e2d5 }))
        .bg(rgb(if entry.acquired { 0xf3faf0 } else { 0xfffdf7 }))
        .child(badge(entry, 132.))
        .child(
            div()
                .text_size(px(18.))
                .font_weight(FontWeight::BOLD)
                .child(entry.def.label),
        )
        .child(
            div()
                .text_size(px(13.))
                .line_height(px(22.))
                .child(entry.def.description),
        )
        .child(
            div()
                .font_weight(FontWeight::BOLD)
                .child(progress_label(entry)),
        )
        .child(
            div()
                .text_size(px(11.))
                .text_color(rgb(0x81786d))
                .child(date),
        )
}
