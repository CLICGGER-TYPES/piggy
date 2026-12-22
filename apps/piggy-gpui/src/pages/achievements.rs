use crate::*;
use gpui::{img, prelude::*};
use piggy_core::achievements::AchievementView;

impl PiggyPanel {
    pub(super) fn render_achievements(
        &mut self,
        content: PanelFrame,
        detail: Option<&DexDetail>,
        cx: &mut Context<Self>,
    ) -> PanelFrame {
        let entries = &self.view.achievements;
        let total = entries.len();
        let earned = entries.iter().filter(|entry| entry.acquired).count();
        let on_back = cx.listener(|this, _, window, cx| this.dex_back(window, cx));
        let content = content.header(app_header(
            "🏆",
            "小猪成就",
            Some(format!("{earned}/{total}").into()),
            on_back,
        ));
        if let Some(entry) =
            detail.and_then(|detail| entries.iter().find(|e| e.def.key == detail.key))
        {
            return content.child(achievement_detail(entry));
        }
        let grid_key = Grid::Dex(Some(DexSection::Achievements));
        let active = self.catalogue_filter(grid_key);
        let progress = self.dex_browser.achievement_progress;
        let content = content
            .child(self.catalogue_filters(grid_key, &["全部", "已获得", "未获得"], cx))
            .child(
                div().flex().gap(px(5.)).mb(px(9.)).children(
                    ["分类排列", "快达成优先"]
                        .into_iter()
                        .enumerate()
                        .map(|(index, label)| {
                            filter_chip(
                                ("achievement-sort", index),
                                "",
                                label,
                                None,
                                progress == (index == 1),
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    if this.dex_browser.achievement_progress == (index == 1) {
                                        return;
                                    }
                                    this.dex_browser.achievement_progress = index == 1;
                                    this.pager.reset(grid_key);
                                    this.reset_scroll();
                                    cx.notify();
                                },
                            ))
                        }),
                ),
            );
        let mut visible: Vec<_> = entries
            .iter()
            .filter(|entry| active == 0 || entry.acquired == (active == 1))
            .collect();
        if visible.is_empty() {
            return content.child(super::grid::empty_tiles(if active == 1 {
                "还没有获得成就，慢慢积累吧"
            } else {
                "暂无成就"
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
        } else {
            visible.sort_by_key(|e| e.def.group);
        }
        let grid = visible.into_iter().fold(Tiles::default(), |grid, entry| {
            let key = entry.def.key;
            grid.child(
                super::dex::catalogue_tile(
                    DexSection::Achievements,
                    entry.def.label,
                    entry.acquired,
                    None,
                    &progress_label(entry),
                    badge(entry, 39.).into_any_element(),
                )
                .id(key)
                .tooltip(
                    super::hover::Preview::new(
                        format!("🏆 {}", entry.def.label),
                        vec![entry.def.description.into(), progress_label(entry)],
                    )
                    .tooltip(),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_dex_entry(DexSection::Achievements, key, window, cx)
                })),
            )
        });
        content.child(self.paged_tiles(grid_key, grid, cx))
    }
}

fn badge(entry: &AchievementView, edge: f32) -> impl IntoElement + use<> {
    img(format!("piggy-badge/{}", entry.def.key))
        .size(px(edge))
        .object_fit(gpui::ObjectFit::Contain)
        .grayscale(!entry.acquired)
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
