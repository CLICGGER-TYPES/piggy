use super::*;
use piggy_core::update::UpdateManifest;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum UpdatePlatform {
    Windows,
    Linux,
}

impl UpdatePlatform {
    pub(super) fn current() -> Self {
        // A visual preview only. Installation always targets the running binary's OS.
        if cfg!(windows)
            || std::env::var("PIGGY_UPDATE_PLATFORM_PREVIEW").as_deref() == Ok("windows")
        {
            Self::Windows
        } else {
            Self::Linux
        }
    }

    pub(super) fn asset(self, release: &StableRelease) -> Option<&str> {
        update_helpers::complete_release_asset(
            release,
            match self {
                Self::Windows => "windows",
                Self::Linux => "linux",
            },
        )
    }

    fn github_download<'a>(
        self,
        manifest: Option<&'a UpdateManifest>,
        release: Option<&'a StableRelease>,
    ) -> Option<(&'static str, &'a str)> {
        let manifest = manifest.filter(|m| {
            release
                .is_none_or(|r| !update_helpers::compare_versions(&r.version, &m.version).is_gt())
        });
        if self == Self::Windows {
            let installer = manifest
                .and_then(|m| m.installer.as_ref())
                .map(|i| i.url.as_str())
                .filter(|url| update_helpers::web_link(url))
                .or_else(|| {
                    let release = release?;
                    let name = format!("Piggy-Setup-{}-windows-x86_64.exe", release.version);
                    release
                        .assets
                        .iter()
                        .find(|asset| asset.name == name && update_helpers::web_link(&asset.url))
                        .map(|asset| asset.url.as_str())
                });
            if let Some(link) = installer {
                return Some(("GitHub 一键安装包（.exe）", link));
            }
        }
        let (label, suffix) = match self {
            Self::Linux => ("GitHub 下载 Linux 版", ".tar.gz"),
            Self::Windows => ("GitHub 下载 Windows 版（.zip）", ".zip"),
        };
        let link = release.and_then(|r| self.asset(r)).or_else(|| {
            manifest
                .map(|m| m.archive.url.as_str())
                .filter(|url| url.ends_with(suffix) && update_helpers::web_link(url))
        })?;
        Some((label, link))
    }

    pub(super) fn guidance(self) -> &'static str {
        match self {
            Self::Linux => "请重试，或从下方 GitHub 下载。",
            Self::Windows => "请重试，或下载下方一键更新包。",
        }
    }

    fn pan(
        self,
        sources: &update_helpers::Sources,
        manifest: Option<&UpdateManifest>,
    ) -> Option<String> {
        (self == Self::Windows).then(|| {
            if !update_helpers::web_link(&sources.pan_url)
                && !manifest
                    .and_then(|m| m.pan_url.as_deref())
                    .is_some_and(update_helpers::web_link)
            {
                return update_helpers::Sources::default().pan_url;
            }
            sources.fallback(manifest).0
        })
    }
}

impl PiggyPanel {
    pub(super) fn manual_downloads(&self, platform: UpdatePlatform, cx: &mut Context<Self>) -> Div {
        let latest = self.stable_releases.first().filter(|release| {
            update_helpers::compare_versions(&release.version, piggy_core::VERSION).is_ge()
                && self.update_manifest.as_ref().is_none_or(|m| {
                    update_helpers::compare_versions(&release.version, &m.version).is_ge()
                })
        });
        let mut card = section().child(heading("手动下载"));
        let manifest = self.update_manifest.as_ref();
        if let Some(url) = platform.pan(&self.update_sources, manifest) {
            card = card
                .child(
                    mini_button("open-pan", "夸克网盘一键更新包（.exe）", false).on_click(
                        cx.listener(move |this, _, _, cx| this.open_download_link(&url, cx)),
                    ),
                )
                .child(caption("下载后双击自动更新，保留已有存档或导入旧存档"));
        }
        let (label, url) = platform
            .github_download(manifest, latest)
            .unwrap_or_else(|| {
                (
                    "GitHub 发布页",
                    latest.map_or(piggy_core::update::RELEASES, |r| r.url.as_str()),
                )
            });
        let url = url.to_owned();
        card.child(
            mini_button("download-latest", label, false)
                .on_click(cx.listener(move |this, _, _, cx| this.open_download_link(&url, cx))),
        )
    }

    pub(super) fn advanced_updates(&self, platform: UpdatePlatform, cx: &mut Context<Self>) -> Div {
        let windows = platform == UpdatePlatform::Windows;
        let mut card = section()
            .child(heading("高级设置"))
            .child(
                row()
                    .justify_between()
                    .child(caption("接收预发布版更新"))
                    .child(
                        switch("include-rc-updates", self.include_rc())
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_rc(cx))),
                    ),
            )
            .child(
                row()
                    .child(
                        mini_button("update-proxy", "网络代理", false).on_click(cx.listener(
                            |this, _, window, cx| {
                                this.settings_section = Some(SettingsSection::SystemNet);
                                this.reset_scroll();
                                this.resize_panel(window, cx);
                                cx.notify();
                            },
                        )),
                    )
                    .child(
                        mini_button(
                            "update-mirrors",
                            if self.source_editor.is_some() {
                                "收起更新源"
                            } else {
                                "自定义更新源"
                            },
                            false,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.source_editor.take().is_none() {
                                this.source_editor = Some((
                                    cx.new(|cx| {
                                        TextField::new(
                                            this.update_sources.mirrors.join(", "),
                                            "镜像目录或 latest.json 网址",
                                            Some(2048),
                                            cx,
                                        )
                                    }),
                                    windows.then(|| {
                                        cx.new(|cx| {
                                            TextField::new(
                                                this.update_sources.pan_url.clone(),
                                                "夸克分享链接或备用下载页",
                                                Some(1024),
                                                cx,
                                            )
                                        })
                                    }),
                                ));
                            }
                            cx.notify();
                        })),
                    ),
            );
        if let Some((mirror, pan)) = self.source_editor.clone() {
            let width = theme::PANEL_WIDTH - 2. * theme::CONTENT_PAD_X - 26.;
            let field = |label: &'static str, input: Entity<TextField>| {
                row()
                    .w(px(width))
                    .child(caption(label))
                    .child(div().flex().w(px(width - 32.)).child(input))
            };
            card = card
                .child(caption("多个镜像用逗号分隔，代理模板可用 {url}"))
                .child(field("镜像", mirror))
                .when_some(pan, |body, pan| body.child(field("网盘", pan)))
                .child(
                    mini_button("save-mirrors", "保存并重新检查", true)
                        .on_click(cx.listener(|this, _, _, cx| this.save_update_sources(cx))),
                );
        }
        card
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn channels_are_platform_specific_even_offline() {
        let sources = update_helpers::Sources::default();
        for platform in [UpdatePlatform::Linux, UpdatePlatform::Windows] {
            let windows = platform == UpdatePlatform::Windows;
            let mut release = update_helpers::offline_history_releases().remove(0);
            let url = platform.asset(&release).unwrap();
            assert_eq!(url.ends_with(".zip"), windows);
            assert_eq!(url.ends_with(".tar.gz"), !windows);
            assert_eq!(
                platform.github_download(None, Some(&release)).unwrap().1,
                url
            );
            assert!(!platform.guidance().contains("夸克"));
            assert_eq!(
                platform.pan(&sources, None).iter().count(),
                usize::from(windows)
            );
            release
                .assets
                .retain(|a| a.name.ends_with(".zip") != windows);
            assert!(platform.asset(&release).is_none());
        }
    }

    #[test]
    fn installer_is_for_windows_manual_download_only() {
        let mut manifest: UpdateManifest = serde_json::from_value(serde_json::json!({
            "version":"1.2.3",
            "kind":"archive",
            "url":"https://example.org/piggy-1.2.3-windows-x86_64.zip",
            "sha256":"ab".repeat(32), "signature":"cd".repeat(64), "size":23,
            "installer":{
                "kind":"installer",
                "url":"https://example.org/Piggy-Setup-1.2.3-windows-x86_64.exe",
                "size":34, "sha256":"ef".repeat(32), "signature":"de".repeat(64)
            },
            "pan_url":"https://pan.quark.cn/s/example"
        }))
        .unwrap();
        let windows = UpdatePlatform::Windows;
        let linux = UpdatePlatform::Linux;
        let sources = update_helpers::Sources::default();
        let (label, link) = windows.github_download(Some(&manifest), None).unwrap();
        assert!(label.contains(".exe") && link.ends_with(".exe"));
        assert_eq!(windows.pan(&sources, Some(&manifest)), manifest.pan_url);
        assert!(linux.pan(&sources, Some(&manifest)).is_none());
        assert!(linux.github_download(Some(&manifest), None).is_none());
        manifest.installer = None;
        let (label, link) = windows.github_download(Some(&manifest), None).unwrap();
        assert!(label.contains(".zip") && link.ends_with(".zip"));
        manifest.archive.url = "https://example.org/piggy-1.2.3-linux-x86_64.tar.gz".into();
        assert!(
            linux
                .github_download(Some(&manifest), None)
                .unwrap()
                .1
                .ends_with(".tar.gz")
        );
        assert!(windows.github_download(Some(&manifest), None).is_none());
    }
}
