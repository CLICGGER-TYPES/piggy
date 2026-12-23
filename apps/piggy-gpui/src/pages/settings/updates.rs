use super::*;
use crate::update_helpers::StableRelease;

pub(crate) mod history;
mod manual;
use manual::UpdatePlatform;

fn heading(title: &'static str) -> Div {
    div()
        .text_size(px(12.))
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(theme::TEXT))
        .child(title)
}

fn caption(text: impl Into<gpui::SharedString>) -> Div {
    div()
        .text_size(px(11.))
        .line_height(px(16.))
        .text_color(rgb(0x75634f))
        .child(text.into())
}

// Leave room for the manual channels without resizing on progress or pagination.
pub(crate) const HEIGHT: f32 = 456.;

fn section() -> Div {
    div()
        .w_full()
        .flex_none()
        .flex()
        .flex_col()
        .gap(px(8.))
        .p(px(10.))
        .rounded(px(13.))
        .border_1()
        .border_color(rgb(theme::BORDER_LIGHT))
}

fn row() -> Div {
    div().flex().items_center().gap(px(6.))
}

fn brief_notes(notes: &str) -> String {
    let text = update_helpers::release_summary(notes);
    let mut chars = text.chars();
    let mut short: String = chars.by_ref().take(39).collect();
    if chars.next().is_some() {
        short.push('…');
    }
    short
}

impl PiggyPanel {
    pub(super) fn update_settings(
        &mut self,
        content: PanelFrame,
        cx: &mut Context<Self>,
    ) -> PanelFrame {
        self.mark_discovery_read();
        if self.update_check_id == 0 {
            self.start_update_check(cx);
        }
        let platform = UpdatePlatform::current();
        content.child(
            div()
                .w_full()
                .flex_none()
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(self.overview(platform, cx))
                .child(self.manual_downloads(platform, cx))
                .child(self.history_card(platform, cx))
                .child(self.advanced_updates(platform, cx)),
        )
    }

    fn overview(&self, platform: UpdatePlatform, cx: &mut Context<Self>) -> Div {
        let failed = self.update_error.is_some();
        let manifest = self.update_manifest.as_ref();
        let release = self.latest_update_release();
        let version = manifest
            .map(|m| &m.version)
            .or_else(|| release.map(|r| &r.version));
        let checking = self.update_checking;
        let (badge, bg, color, message) = if let Some((done, total)) = self.update_progress {
            let mb = done as f64 / 1_000_000.;
            let value = if total == 0 {
                format!("已下载 {mb:.1} MB")
            } else {
                format!(
                    "{:.0}%  ·  {mb:.1} / {:.1} MB",
                    (100. * done as f64 / total as f64).min(100.),
                    total as f64 / 1_000_000.
                )
            };
            ("下载中", 0xe2efff, 0x245682, value)
        } else if checking {
            ("检查中", 0xe2efff, 0x245682, "正在获取最新版本…".into())
        } else if failed || self.update_check_failed {
            let badge = if failed {
                "更新未完成"
            } else {
                "检查未完成"
            };
            (badge, 0xffedda, 0x8c4b28, platform.guidance().into())
        } else if self.dev.fake_update && !self.dev.update_read {
            ("有新版本", 0xffe3ec, 0x913957, "发现 v9.9.9（调试）".into())
        } else if let Some(version) = version {
            let message = if self.update_status.as_deref() == Some("已取消下载") {
                format!("已取消下载 · v{version}")
            } else if manifest.is_some() {
                format!("可以更新到 v{version}")
            } else {
                format!("请在下方手动下载 v{version}")
            };
            ("有新版本", 0xffe3ec, 0x913957, message)
        } else {
            ("已是最新", 0xdaf3df, 0x256142, "当前版本无需更新".into())
        };

        let mut card = section()
            .bg(rgb(theme::BG_INPUT))
            .child(
                row()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::TEXT))
                            .child(format!("当前版本 v{}", piggy_core::VERSION)),
                    )
                    .child(
                        div()
                            .rounded(px(10.))
                            .px(px(8.))
                            .py(px(2.))
                            .text_size(px(10.))
                            .bg(rgb(bg))
                            .text_color(rgb(color))
                            .child(badge),
                    ),
            )
            .child(caption(message));
        if let Some((done, total)) = self.update_progress {
            let fraction = (done as f32 / total.max(1) as f32).clamp(0., 1.);
            return card
                .child(
                    div()
                        .w_full()
                        .h(px(6.))
                        .rounded(px(3.))
                        .bg(rgb(theme::SAND))
                        .child(
                            div()
                                .h_full()
                                .w(gpui::relative(fraction))
                                .rounded(px(3.))
                                .bg(rgb(theme::PRIMARY)),
                        ),
                )
                .when(self.update_fallback.is_some(), |card| {
                    card.child(caption("已自动重试下载"))
                })
                .child(
                    mini_button("cancel-update-download", "取消下载", false)
                        .on_click(cx.listener(|this, _, _, cx| this.cancel_update_download(cx))),
                );
        }
        if checking {
            return card;
        }
        if let Some(notes) = manifest
            .and_then(|m| m.notes.as_deref())
            .filter(|n| !n.trim().is_empty())
            .or_else(|| {
                release
                    .filter(|r| Some(&r.version) == version)
                    .map(|r| r.notes.as_str())
                    .filter(|n| !n.trim().is_empty())
            })
        {
            card = card.child(caption(brief_notes(notes)).max_h(px(48.)).overflow_hidden());
        }
        if self.history_busy {
            return card;
        }
        if let Some(manifest) = manifest.cloned() {
            if self.retry_save.is_some() {
                return card.child(caption("请先重试保存，再更新"));
            }
            return card.child(caption("更新会保留存档，完成后自动重启")).child(
                mini_button("download-update", "立即更新", true).on_click(cx.listener(
                    move |this, _, _, cx| this.start_update_download(manifest.clone(), cx),
                )),
            );
        }
        card.child(
            mini_button("check-update", "检查更新", true).on_click(cx.listener(
                |this, _, _, cx| {
                    this.start_update_check(cx);
                    this.refresh_release_list(cx);
                },
            )),
        )
    }
}
