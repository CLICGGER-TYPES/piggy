use super::*;
use crate::update_helpers::StableRelease;

const PAGE_SIZE: usize = 3;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HistoryFilter {
    #[default]
    All,
    Stable,
    Rc,
}

struct HistoryPage<'a> {
    rows: Vec<&'a StableRelease>,
    mixed: bool,
    filter: HistoryFilter,
    index: usize,
    count: usize,
}

impl<'a> HistoryPage<'a> {
    fn new(releases: &'a [StableRelease], filter: HistoryFilter, index: usize) -> Self {
        let prerelease = |release: &StableRelease| release.version.contains('-');
        let mixed = releases.iter().any(prerelease) && releases.iter().any(|r| !prerelease(r));
        // A refresh can replace the list while a filter or the last page is active.
        let filter = if mixed { filter } else { HistoryFilter::All };
        let mut rows: Vec<_> = releases
            .iter()
            .filter(|release| match filter {
                HistoryFilter::All => true,
                HistoryFilter::Stable => !prerelease(release),
                HistoryFilter::Rc => prerelease(release),
            })
            .collect();
        let count = rows.len().div_ceil(PAGE_SIZE);
        let index = index.min(count.saturating_sub(1));
        rows.drain(..index * PAGE_SIZE);
        rows.truncate(PAGE_SIZE);
        Self {
            rows,
            mixed,
            filter,
            index,
            count,
        }
    }
}

impl PiggyPanel {
    pub(super) fn history_card(
        &self,
        platform: UpdatePlatform,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let count = self.stable_releases.len();
        let mut card = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .w_full()
            .flex_shrink_0()
            .child(
                mini_button(
                    "toggle-release-history",
                    format!("历史版本管理（共 {count} 个）"),
                    false,
                )
                .w_full()
                .justify_between()
                .child(if self.history_list_open {
                    "收起  −"
                } else {
                    "展开  +"
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.history_list_open = !this.history_list_open;
                    this.confirm_history_version = None;
                    cx.notify();
                })),
            );
        if let Some(status) = self.history_switch_status.clone() {
            card = card.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .text_size(px(11.))
                    .text_color(rgb(theme::TEXT_BODY))
                    .child(div().flex_1().min_w_0().child(status))
                    .when(self.history_busy, |row| {
                        row.child(
                            mini_button("cancel-history-download", "取消", false).on_click(
                                cx.listener(|this, _, _, cx| this.cancel_update_download(cx)),
                            ),
                        )
                    }),
            );
        }
        if !self.history_list_open {
            return card;
        }
        let page = HistoryPage::new(
            &self.stable_releases,
            self.history_filter,
            self.history_page,
        );
        if page.count == 0 {
            return card.child(
                div()
                    .text_size(px(11.))
                    .child("暂无历史版本，请稍后检查更新。"),
            );
        }
        if page.mixed || page.count > 1 {
            card = card.child(self.history_controls(&page, cx));
        }
        // Reserve three rows across pages so the scroll offset and pager stay
        // under the pointer even when the last page contains a single release.
        let mut rows = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .flex_none()
            .when(self.stable_releases.len() > PAGE_SIZE, |rows| {
                rows.min_h(px(254.))
            });
        for release in page.rows {
            let latest = self.stable_releases.first() == Some(release)
                && update_helpers::compare_versions(&release.version, piggy_core::VERSION)
                    != std::cmp::Ordering::Less;
            rows = rows.child(self.history_row(release, latest, platform, cx));
        }
        card.child(rows)
    }

    fn history_controls(&self, page: &HistoryPage<'_>, cx: &mut Context<Self>) -> Div {
        let mut bar = div().flex().items_center().gap(px(4.)).w_full();
        if page.mixed {
            for (filter, id, label) in [
                (HistoryFilter::All, "history-all", "全部"),
                (HistoryFilter::Stable, "history-stable", "稳定版"),
                (HistoryFilter::Rc, "history-rc", "RC"),
            ] {
                bar = bar.child(
                    mini_button(id, label, page.filter == filter)
                        .px(px(5.))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.history_filter = filter;
                            this.history_page = 0;
                            this.confirm_history_version = None;
                            cx.notify();
                        })),
                );
            }
        }
        let arrow = |id: &'static str, label: &'static str, target: Option<usize>| {
            let button = mini_button(id, label, false).px(px(6.));
            if let Some(index) = target {
                button.on_click(cx.listener(move |this, _, _, cx| {
                    this.history_page = index;
                    this.confirm_history_version = None;
                    cx.notify();
                }))
            } else {
                button.cursor_default().opacity(0.4)
            }
        };
        bar.child(div().flex_1())
            .child(arrow("history-prev", "<", page.index.checked_sub(1)))
            .child(
                div()
                    .text_size(px(11.))
                    .child(format!("{} / {}", page.index + 1, page.count)),
            )
            .child(arrow(
                "history-next",
                ">",
                (page.index + 1 < page.count).then_some(page.index + 1),
            ))
    }

    fn history_row(
        &self,
        release: &StableRelease,
        latest: bool,
        platform: UpdatePlatform,
        cx: &mut Context<Self>,
    ) -> Div {
        let version = &release.version;
        let current = version == piggy_core::VERSION;
        let mut title = div().flex().items_center().gap(px(4.)).child(
            div()
                .min_w_0()
                .truncate()
                .text_size(px(12.))
                .font_weight(FontWeight::BOLD)
                .child(format!("v{version}")),
        );
        for (show, label) in [
            (current, "当前"),
            (latest, "最新"),
            (version.contains('-'), "预发布"),
        ] {
            if show {
                title = title.child(
                    div()
                        .flex_shrink_0()
                        .rounded(px(5.))
                        .bg(rgb(theme::SAND))
                        .px(px(4.))
                        .text_size(px(10.))
                        .child(label),
                );
            }
        }
        let mut row = div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .w_full()
            .flex_shrink_0()
            .rounded(px(8.))
            .border_1()
            .border_color(rgb(theme::BORDER_LIGHT))
            .p(px(7.))
            .child(title);
        let summary = update_helpers::release_summary(&release.notes);
        if summary != "官方发布版本" && summary != "官方历史稳定版" {
            row = row.child(
                div()
                    .truncate()
                    .text_size(px(11.))
                    .line_height(px(15.))
                    .text_color(rgb(theme::TEXT_BODY))
                    .child(summary),
            );
        }
        let can_switch = !current
            && update_helpers::history::supported(version)
            && !self.history_busy
            && self.update_progress.is_none();
        let actions = || div().flex().items_center().gap(px(5.));
        if can_switch && self.confirm_history_version.as_ref() == Some(version) {
            let version = version.clone();
            return row
                .child(
                    div()
                        .text_size(px(11.))
                        .child("使用独立存档副本，不覆盖当前进度。"),
                )
                .child(
                    actions()
                        .child(
                            mini_button("launch-history-version", "确认切换", true).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.start_history_switch(version.clone(), cx)
                                }),
                            ),
                        )
                        .child(
                            mini_button("cancel-history-version", "取消", false).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.confirm_history_version = None;
                                    cx.notify();
                                }),
                            ),
                        ),
                );
        }

        let id = |action: &str| gpui::SharedString::from(format!("history-{action}-{version}"));
        let mut buttons = actions();
        if can_switch {
            let version = version.clone();
            buttons = buttons.child(mini_button(id("try"), "切换体验", false).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.confirm_history_version = Some(version.clone());
                    this.history_switch_status = None;
                    cx.notify();
                }),
            ));
        }
        if let Some(link) = platform.asset(release) {
            let link = link.to_owned();
            buttons =
                buttons.child(mini_button(id("asset"), "下载包", false).on_click(
                    cx.listener(move |this, _, _, cx| this.open_download_link(&link, cx)),
                ));
        }
        let url = release.url.clone();
        row.child(
            buttons
                .child(mini_button(id("page"), "发布页", false).on_click(
                    cx.listener(move |this, _, _, cx| this.open_download_link(&url, cx)),
                )),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtering_precedes_paging_and_preserves_release_order() {
        let releases: Vec<_> = [
            "2.0.0-rc.3",
            "2.0.0-rc.2",
            "2.0.0-rc.1",
            "1.2.0",
            "1.1.0",
            "1.1.0-rc.1",
            "1.0.0",
        ]
        .map(|version| StableRelease {
            version: version.into(),
            tag: format!("v{version}"),
            url: String::new(),
            notes: String::new(),
            assets: vec![],
        })
        .into();
        let first = HistoryPage::new(&releases, HistoryFilter::All, 0);
        assert!(first.mixed);
        assert_eq!((first.count, first.rows.len()), (3, 3));
        let last = HistoryPage::new(&releases, HistoryFilter::All, 2);
        assert_eq!(last.rows, vec![&releases[6]]);
        let stable = HistoryPage::new(&releases, HistoryFilter::Stable, 2);
        assert_eq!((stable.count, stable.index), (1, 0));
        assert_eq!(stable.rows, vec![&releases[3], &releases[4], &releases[6]]);
        let rc = HistoryPage::new(&releases, HistoryFilter::Rc, 1);
        assert_eq!((rc.count, rc.index), (2, 1));
        assert_eq!(rc.rows, vec![&releases[5]]);
        let only_rc = HistoryPage::new(&releases[..3], HistoryFilter::Stable, 1);
        assert!(!only_rc.mixed);
        assert_eq!(only_rc.rows.len(), 3);
    }

    #[test]
    fn offline_or_empty_refresh_drops_stale_rc_filter_and_clamps_page() {
        let offline = update_helpers::offline_history_releases();
        let page = HistoryPage::new(&offline, HistoryFilter::Rc, usize::MAX);
        assert!(!page.mixed);
        assert_eq!(page.filter, HistoryFilter::All);
        assert_eq!((page.index, page.count), (0, 1));
        assert!(!page.rows.is_empty());
        assert!(page.rows.iter().all(|r| !r.version.contains('-')));
        let empty = HistoryPage::new(&[], HistoryFilter::Rc, usize::MAX);
        assert_eq!((empty.index, empty.count), (0, 0));
        assert!(empty.rows.is_empty());
    }
}
