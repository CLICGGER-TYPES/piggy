//! Source selection is independent of the signed artifact pipeline.
use super::*;
use piggy_core::update::{
    GithubRelease, RELEASE_API, RELEASES, UpdateManifest, check_manifest,
    check_manifest_with_prerelease,
};
use url::Url;

pub(crate) const DEFAULT_PAN_URL: &str = "https://pan.quark.cn/s/2c97245679ad";
const RELEASE_LIST_API: &str =
    "https://api.github.com/repos/CLICGGER-TYPES/piggy/releases?per_page=100";

/// Update source: HTTP(S) URL or a local manifest path.
pub(crate) fn update_source() -> String {
    if let Ok(url) = std::env::var("PIGGY_UPDATE_URL") {
        return url;
    }
    if let Some(path) = std::env::var_os("PIGGY_UPDATE_MANIFEST") {
        return PathBuf::from(path).display().to_string();
    }
    RELEASE_API.to_string()
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Sources {
    pub mirrors: Vec<String>,
    pub pan_url: String,
    #[serde(skip)]
    pub proxy: String,
}

impl Default for Sources {
    fn default() -> Self {
        Self {
            mirrors: Vec::new(),
            pan_url: DEFAULT_PAN_URL.to_owned(),
            proxy: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct StableRelease {
    pub(crate) version: String,
    pub(crate) tag: String,
    pub(crate) url: String,
    pub(crate) notes: String,
    pub(crate) assets: Vec<ReleaseAssetInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ReleaseAssetInfo {
    pub(crate) name: String,
    pub(crate) url: String,
}

pub(crate) fn offline_history_releases() -> Vec<StableRelease> {
    let mut releases = ["0.1.2", "0.1.0"]
        .into_iter()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .map(|version| StableRelease {
            version: version.to_owned(),
            tag: format!("v{version}"),
            url: format!("{RELEASES}/tag/v{version}"),
            notes: "官方历史稳定版".to_owned(),
            assets: if matches!(version, "0.1.0" | "0.1.2") {
                ["linux-x86_64.tar.gz", "windows-x86_64.zip"]
                    .into_iter()
                    .map(|platform| {
                        let name = format!("piggy-{version}-{platform}");
                        ReleaseAssetInfo {
                            url: format!("{RELEASES}/download/v{version}/{name}"),
                            name,
                        }
                    })
                    .collect()
            } else {
                Vec::new()
            },
        })
        .collect::<Vec<_>>();
    releases.sort_by(|left, right| super::compare_versions(&right.version, &left.version));
    releases
}

#[derive(Deserialize)]
struct GithubReleaseInfo {
    tag_name: String,
    body: Option<String>,
    draft: bool,
    prerelease: bool,
    assets: Vec<GithubAssetInfo>,
}

#[derive(Deserialize)]
struct GithubAssetInfo {
    name: String,
    browser_download_url: String,
}

pub(crate) fn stable_version(tag: &str) -> Option<String> {
    let version = tag.strip_prefix('v')?;
    let mut components = version.split('.');
    let major = components.next()?.parse::<u64>().ok()?;
    let minor = components.next()?.parse::<u64>().ok()?;
    let patch = components.next()?.parse::<u64>().ok()?;
    (components.next().is_none()).then(|| format!("{major}.{minor}.{patch}"))
}

pub(crate) fn complete_release_asset<'a>(
    release: &'a StableRelease,
    platform: &str,
) -> Option<&'a str> {
    let name = match platform {
        "linux" => format!("piggy-{}-linux-x86_64.tar.gz", release.version),
        "windows" => format!("piggy-{}-windows-x86_64.zip", release.version),
        _ => return None,
    };
    release
        .assets
        .iter()
        .find(|asset| asset.name == name)
        .map(|asset| asset.url.as_str())
}

pub(crate) fn release_summary(text: &str) -> String {
    let mut lines = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("<!--"))
        .map(|line| {
            let line = line.trim_start_matches(['#', '-', '*', ' ', '>', '`']);
            let mut clean = String::new();
            let mut rest = line;
            while let Some(open) = rest.find('[') {
                clean.push_str(&rest[..open]);
                let after = &rest[open + 1..];
                let Some(close) = after.find("](") else {
                    clean.push_str(&rest[open..]);
                    rest = "";
                    break;
                };
                clean.push_str(&after[..close]);
                let after_url = &after[close + 2..];
                let Some(end) = after_url.find(')') else {
                    rest = "";
                    break;
                };
                rest = &after_url[end + 1..];
            }
            clean.push_str(rest);
            let mut compact = clean.trim().to_owned();
            if let Some(start) = compact.find("http://").or_else(|| compact.find("https://")) {
                compact.truncate(start);
            }
            compact
        })
        .filter(|line| !line.is_empty())
        .take(2)
        .collect::<Vec<_>>();
    if lines.is_empty() {
        return "官方发布版本".into();
    }
    for line in &mut lines {
        if line.chars().count() > 92 {
            *line = line.chars().take(89).collect::<String>() + "…";
        }
    }
    lines.join(" · ")
}

pub(crate) fn web_link(link: &str) -> bool {
    (link.starts_with("https://") || link.starts_with("http://"))
        && !link.contains(['\r', '\n', '\t', ' '])
        && Url::parse(link).is_ok_and(|url| {
            url.has_host() && url.username().is_empty() && url.password().is_none()
        })
}

pub(crate) fn parse_mirrors(text: &str) -> Vec<String> {
    text.split([',', '，', '\n'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect()
}

impl Sources {
    pub fn load() -> Self {
        let mut sources: Self = save_root()
            .and_then(|root| std::fs::read(root.join("piggy.update.sources.json")).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        if let Ok(value) = std::env::var("PIGGY_UPDATE_MIRRORS") {
            sources.mirrors = parse_mirrors(&value);
        }
        if let Ok(value) = std::env::var("PIGGY_FALLBACK_DOWNLOAD_URL") {
            sources.pan_url = value.trim().to_owned();
        }
        if sources.pan_url.trim().is_empty() {
            sources.pan_url = DEFAULT_PAN_URL.to_owned();
        }
        sources
    }

    pub fn save(&self) -> Result<(), String> {
        if self.mirrors.iter().any(|m| !web_link(m))
            || (!self.pan_url.is_empty() && !web_link(&self.pan_url))
        {
            return Err("请输入完整的 http 或 https 链接".into());
        }
        let root = save_root().ok_or("没有可写入的存档目录")?;
        write_update_json(&root.join("piggy.update.sources.json"), self)
    }

    pub fn fallback(&self, manifest: Option<&UpdateManifest>) -> (String, String) {
        let custom = self.pan_url.as_str();
        let pan = manifest
            .and_then(|m| m.pan_url.as_deref())
            .filter(|url| web_link(url));
        if web_link(custom) && custom != DEFAULT_PAN_URL {
            return (custom.into(), "自定义备用下载".into());
        }
        if let Some(url) = pan {
            let label = manifest
                .and_then(|m| m.pan_label.as_deref())
                .unwrap_or("发布方备用下载");
            return (url.into(), label.chars().take(24).collect());
        }
        if web_link(custom) {
            return (custom.into(), "夸克网盘备用下载".into());
        }
        if let Some(url) = self.mirrors.iter().find(|m| web_link(m)) {
            let page = if url.contains("{url}") {
                url.replace("{url}", &format!("{RELEASES}/latest"))
            } else if let Ok(base) = Url::parse(url)
                && base.path().ends_with(".json")
                && let Ok(dir) = base.join(".")
            {
                dir.into()
            } else {
                url.clone()
            };
            return (page, "已配置镜像".into());
        }
        (
            format!("{RELEASES}/latest"),
            "未配置网盘，暂用最新发布页".into(),
        )
    }

    // A mirror can be a directory, a manifest URL, or a proxy template.
    fn candidates(&self, primary: &str, manifest: Option<&UpdateManifest>) -> Vec<String> {
        let mut urls = vec![primary.to_owned()];
        let mut push = |url: String| {
            if web_link(&url) && !urls.contains(&url) {
                urls.push(url);
            }
        };
        if let Some(m) = manifest {
            for url in &m.mirrors {
                push(url.clone());
            }
        }
        let asset = if manifest.is_some() {
            primary
                .split(['?', '#'])
                .next()
                .and_then(|s| s.rsplit('/').next())
                .unwrap_or("piggy-panel")
        } else {
            "latest.json"
        };
        for mirror in &self.mirrors {
            if mirror.contains("{url}") {
                let target = if primary == RELEASE_API {
                    format!("{RELEASES}/latest/download/latest.json")
                } else {
                    primary.into()
                };
                if web_link(&target) {
                    push(mirror.replace("{url}", &target));
                }
            } else if mirror
                .split('?')
                .next()
                .is_some_and(|path| path.ends_with(".json"))
            {
                if manifest.is_none() {
                    push(mirror.clone());
                } else if let Ok(url) = Url::parse(mirror).and_then(|u| u.join(asset)) {
                    push(url.into());
                }
            } else {
                push(format!("{}/{asset}", mirror.trim_end_matches('/')));
            }
        }
        urls
    }

    pub(super) fn downloads(&self, manifest: &UpdateManifest) -> Vec<String> {
        self.candidates(&manifest.archive.url, Some(manifest))
    }

    pub(super) fn network_config(
        &self,
    ) -> Result<ureq::config::ConfigBuilder<ureq::typestate::AgentScope>, String> {
        let mut builder = ureq::Agent::config_builder()
            .user_agent(concat!("piggy/", env!("CARGO_PKG_VERSION")))
            .timeout_resolve(Some(Duration::from_secs(8)))
            .timeout_connect(Some(Duration::from_secs(8)))
            .timeout_recv_response(Some(Duration::from_secs(15)))
            // ureq's recv_body timeout is cumulative. Limit each transport read
            // instead so a slow but progressing large transfer has time to finish.
            .timeout_per_read(Some(Duration::from_secs(6)))
            .timeout_per_write(Some(Duration::from_secs(6)));
        if !self.proxy.is_empty() {
            builder = builder.proxy(Some(
                ureq::Proxy::new(&self.proxy).map_err(|_| "代理地址格式不正确")?,
            ));
        }
        Ok(builder)
    }

    fn agent(&self, seconds: u64) -> Result<ureq::Agent, String> {
        Ok(self
            .network_config()?
            .timeout_global(Some(Duration::from_secs(seconds)))
            .build()
            .into())
    }

    pub(super) fn download_agent(&self) -> Result<ureq::Agent, String> {
        self.agent(300)
    }

    pub fn check(&self, include_rc: bool) -> Result<(String, Option<UpdateManifest>), String> {
        let primary = update_source();
        let agent = self.agent(10)?;
        self.check_with(&primary, include_rc, |url| {
            if !web_link(url) {
                return std::fs::read(url).map_err(|_| "无法读取本地更新清单".into());
            }
            let mut response = agent.get(url).call().map_err(|e| match e {
                ureq::Error::StatusCode(404) => "未找到公开的稳定发布，请稍后再试",
                _ => "暂时无法连接更新源，请试试备用下载或设置镜像",
            })?;
            response
                .body_mut()
                .with_config()
                .limit(2 * 1024 * 1024)
                .read_to_vec()
                .map_err(|_| "更新清单读取失败，请重试".into())
        })
    }

    fn check_with(
        &self,
        primary: &str,
        include_rc: bool,
        mut read: impl FnMut(&str) -> Result<Vec<u8>, String>,
    ) -> Result<(String, Option<UpdateManifest>), String> {
        let mut error = String::new();
        let target = if include_rc && primary == RELEASE_API {
            let list = parse_release_list(&read(RELEASE_LIST_API)?, true)?;
            let Some(latest) = list.first() else {
                return Ok(("GitHub".into(), None));
            };
            if !piggy_core::update::is_newer(&latest.version, piggy_core::VERSION) {
                return Ok(("GitHub".into(), None));
            }
            Some((
                format!("{RELEASES}/download/{}/latest.json", latest.tag),
                latest.tag.clone(),
            ))
        } else {
            None
        };
        let primary = target.as_ref().map_or(primary, |(url, _)| url.as_str());
        for (i, source) in self.candidates(primary, None).iter().enumerate() {
            let label = if i > 0 {
                format!("镜像 {i}")
            } else if source == RELEASE_API || target.is_some() {
                "GitHub".into()
            } else {
                "自定义源".into()
            };
            match read_manifest(source, include_rc, &mut read) {
                Ok(Some(ref m))
                    if target
                        .as_ref()
                        .is_some_and(|(_, tag)| m.tag.as_ref() != Some(tag)) =>
                {
                    error = format!("{label} · 清单与所选版本不符");
                }
                Ok(manifest) => return Ok((label, manifest)),
                Err(reason) => error = format!("{label} · {reason}"),
            }
        }
        Err(error)
    }

    pub(crate) fn discover_releases(&self, include_rc: bool) -> Result<Vec<StableRelease>, String> {
        const LIST_LIMIT: u64 = 2 * 1024 * 1024;
        // Offline visual QA. This file only supplies release-list metadata,
        // never an install manifest or an override for signature verification.
        if let Some(path) = std::env::var_os("PIGGY_UPDATE_RELEASES_FILE") {
            let mut bytes = Vec::new();
            std::fs::File::open(path)
                .and_then(|file| file.take(LIST_LIMIT + 1).read_to_end(&mut bytes))
                .map_err(|_| "本地版本列表暂不可用")?;
            if bytes.len() as u64 > LIST_LIMIT {
                return Err("本地版本列表过大".into());
            }
            return parse_release_list(&bytes, include_rc);
        }
        let agent = self.agent(12)?;
        let mut response = agent
            .get(RELEASE_LIST_API)
            .call()
            .map_err(|_| "暂时无法连接版本源")?;
        let bytes = response
            .body_mut()
            .with_config()
            .limit(LIST_LIMIT)
            .read_to_vec()
            .map_err(|_| "版本列表暂不可用")?;
        parse_release_list(&bytes, include_rc)
    }
}

fn parse_release_list(bytes: &[u8], include_rc: bool) -> Result<Vec<StableRelease>, String> {
    let releases: Vec<GithubReleaseInfo> =
        serde_json::from_slice(bytes).map_err(|_| "版本列表暂不可用")?;
    let mut stable = releases
        .into_iter()
        .filter_map(|release| {
            if release.draft || (release.prerelease && !include_rc) {
                return None;
            }
            let version = if release.prerelease {
                let (base, suffix) = release.tag_name.split_once('-')?;
                if suffix.split('.').any(|part| {
                    part.is_empty() || !part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                }) {
                    return None;
                }
                format!("{}-{suffix}", stable_version(base)?)
            } else {
                stable_version(&release.tag_name)?
            };
            Some(StableRelease {
                version,
                tag: release.tag_name.clone(),
                url: format!("{RELEASES}/tag/{}", release.tag_name),
                notes: release.body.unwrap_or_default().trim().to_owned(),
                assets: release
                    .assets
                    .into_iter()
                    .filter(|asset| {
                        Url::parse(&asset.browser_download_url).is_ok_and(|url| {
                            url.scheme() == "https" && url.host_str() == Some("github.com")
                        })
                    })
                    .map(|asset| ReleaseAssetInfo {
                        name: asset.name,
                        url: asset.browser_download_url,
                    })
                    .collect(),
            })
        })
        .collect::<Vec<_>>();
    stable.sort_by(|left, right| super::compare_versions(&right.version, &left.version));
    stable.dedup_by(|left, right| left.version == right.version);
    Ok(stable)
}

fn read_manifest(
    source: &str,
    include_rc: bool,
    read: &mut impl FnMut(&str) -> Result<Vec<u8>, String>,
) -> Result<Option<UpdateManifest>, String> {
    let mut bytes = read(source)?;
    let mut remote = web_link(source);
    let mut release_tag = None;
    if let Ok(index) = serde_json::from_slice::<GithubRelease>(&bytes) {
        let url = index
            .manifest_url()
            .filter(|url| web_link(url))
            .ok_or("此版本未附带 latest.json，可手动下载")?;
        bytes = read(url)?;
        remote = true;
        release_tag = Some(index.tag_name);
    }
    let manifest = if include_rc {
        check_manifest_with_prerelease(&bytes, piggy_core::VERSION, true)
    } else {
        check_manifest(&bytes, piggy_core::VERSION)
    }
    .map_err(|_| "更新清单格式错误")?;
    if let Some(m) = &manifest {
        if release_tag
            .as_ref()
            .is_some_and(|tag| Some(tag) != m.tag.as_ref())
        {
            return Err("发布版本与清单标签不符，已停止更新".into());
        }
        if remote
            && (!web_link(&m.archive.url)
                || m.installer.as_ref().is_some_and(|p| !web_link(&p.url)))
        {
            return Err("发布清单中的下载链接无效".into());
        }
        verify_release(m, include_rc)?;
    }
    Ok(manifest)
}

pub(super) fn verify_release(manifest: &UpdateManifest, include_rc: bool) -> Result<(), String> {
    piggy_core::update::verify_package_signature(manifest, &update_public_key()?, include_rc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_release_discovery_filters_prereleases_and_sorts_numeric_versions() {
        let releases = parse_release_list(
            br###"[
                {"tag_name":"v0.1.10","html_url":"https://github.com/releases/tag/v0.1.10","body":"## Fixes\n- Better [save](https://example.org)","draft":false,"prerelease":false,"assets":[{"name":"piggy-0.1.10-linux-x86_64.tar.gz","browser_download_url":"https://github.com/a.tar.gz"}]},
                {"tag_name":"v0.1.11-rc.1","html_url":"https://github.com/releases/tag/v0.1.11-rc.1","body":"pre","draft":false,"prerelease":true,"assets":[]},
                {"tag_name":"v0.1.2","html_url":"https://github.com/releases/tag/v0.1.2","body":"","draft":false,"prerelease":false,"assets":[]},
                {"tag_name":"not-a-version","html_url":"https://github.com/releases/tag/no","body":"","draft":false,"prerelease":false,"assets":[]}
            ]"###, false,
        )
        .unwrap();
        assert_eq!(
            releases
                .iter()
                .map(|release| release.version.as_str())
                .collect::<Vec<_>>(),
            ["0.1.10", "0.1.2"]
        );
        assert_eq!(
            releases[0].assets[0].name,
            "piggy-0.1.10-linux-x86_64.tar.gz"
        );
        assert_eq!(stable_version("v0.1.10"), Some("0.1.10".into()));
        assert_eq!(stable_version("0.1.10-rc.1"), None);
    }

    #[test]
    fn quark_is_default_but_a_saved_custom_link_wins() {
        let mut sources = Sources::default();
        assert_eq!(sources.fallback(None).0, DEFAULT_PAN_URL);
        sources.pan_url = "https://pan.example/custom".into();
        assert_eq!(sources.fallback(None).0, sources.pan_url);
        let offline = offline_history_releases();
        let versions = offline
            .iter()
            .map(|release| release.version.as_str())
            .collect::<Vec<_>>();
        assert!(versions.contains(&"0.1.0"));
        assert!(versions.contains(&"0.1.2"));
        assert!(!versions.contains(&"0.1.1"));
        assert!(
            offline
                .iter()
                .find(|release| release.version == "0.1.2")
                .is_some_and(|release| release.assets.len() == 2)
        );
    }

    #[test]
    fn platform_links_only_select_the_complete_package_archive() {
        let release = StableRelease {
            version: "0.1.3".into(),
            tag: "v0.1.3".into(),
            url: "https://github.com/CLICGGER-TYPES/piggy/releases/tag/v0.1.3".into(),
            notes: String::new(),
            assets: [
                "piggy-0.1.3-linux-x86_64.tar.gz",
                "piggy-0.1.3-windows-x86_64.zip",
                "piggy-0.1.3-windows-x86_64-update.exe",
            ]
            .into_iter()
            .map(|name| ReleaseAssetInfo {
                name: name.into(),
                url: format!(
                    "https://github.com/CLICGGER-TYPES/piggy/releases/download/v0.1.3/{name}"
                ),
            })
            .collect(),
        };
        assert_eq!(
            complete_release_asset(&release, "linux"),
            Some(
                "https://github.com/CLICGGER-TYPES/piggy/releases/download/v0.1.3/piggy-0.1.3-linux-x86_64.tar.gz"
            )
        );
        assert_eq!(
            complete_release_asset(&release, "windows"),
            Some(
                "https://github.com/CLICGGER-TYPES/piggy/releases/download/v0.1.3/piggy-0.1.3-windows-x86_64.zip"
            )
        );
        assert_eq!(complete_release_asset(&release, "win32"), None);
    }

    fn fixture(version: &str, url: &str) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({"version":version, "channel":"stable", "tag":format!("v{version}"), "url":url, "size":1, "sha256":"a".repeat(64), "signature":"0".repeat(128), "kind":"archive"})).unwrap()
    }

    #[test]
    fn github_asset_is_read_then_mirrors_are_tried_in_order() {
        let config = Sources {
            mirrors: parse_mirrors("https://mirror.example, https://backup.example/{url}"),
            ..Default::default()
        };
        let mut calls = Vec::new();
        let index = br#"{"tag_name":"v0.1.0","assets":[
            {"name":"latest.json","browser_download_url":"https://example.org/latest.json"}
        ]}"#;
        let (source, manifest) = config
            .check_with(RELEASE_API, false, |url| {
                calls.push(url.to_owned());
                match calls.len() {
                    1 => Ok(index.to_vec()),
                    2 => Err("连接超时".into()),
                    3 => Ok(b"broken".to_vec()),
                    _ => Ok(fixture("0.0.1", "https://example.org/piggy.zip")),
                }
            })
            .unwrap();
        assert_eq!(
            calls,
            [
                RELEASE_API,
                "https://example.org/latest.json",
                "https://mirror.example/latest.json",
                "https://backup.example/https://github.com/CLICGGER-TYPES/piggy/releases/latest/download/latest.json"
            ]
        );
        assert_eq!(source, "镜像 2");
        assert!(manifest.is_none());
    }

    #[test]
    fn only_web_downloads_and_manual_links_are_offered_from_remote_sources() {
        let mut sources = Sources {
            mirrors: vec!["https://cdn.example/latest.json".into()],
            ..Default::default()
        };
        let mut m: UpdateManifest = serde_json::from_value(serde_json::json!({
            "version": "1.0", "kind":"archive", "size":1, "signature":"00","sha256":"a".repeat(64),
            "url": "https://example.net/piggy.zip?key=123",
            "mirrors": ["https://mirror.example/piggy", "https://mirror.example/piggy", "file:///unsafe"],
            "pan_url": "https://pan.quark.cn/s/example",
            "pan_label": "夸克"
        })).unwrap();
        assert_eq!(
            sources.downloads(&m),
            [
                "https://example.net/piggy.zip?key=123",
                "https://mirror.example/piggy",
                "https://cdn.example/piggy.zip"
            ]
        );
        assert_eq!(
            sources.fallback(Some(&m)),
            ("https://pan.quark.cn/s/example".into(), "夸克".into())
        );
        sources.pan_url = "https://mirror.example/releases".into();
        assert_eq!(sources.fallback(Some(&m)).0, sources.pan_url);
        m.pan_url = Some("file:///unsafe".into());
        assert_eq!(Sources::default().fallback(Some(&m)).0, DEFAULT_PAN_URL);
        for link in [
            "javascript:alert(1)",
            "--help",
            "file:///tmp",
            "https://user:secret@example.org/",
            "http://",
        ] {
            assert!(!web_link(link));
        }
        let error = read_manifest(RELEASE_API, false, &mut |_| {
            Ok(fixture("9.0", "/tmp/local.zip"))
        })
        .unwrap_err();
        assert!(error.contains("链接无效"));
    }

    #[test]
    fn opt_in_selects_newest_rc_tag_and_stable_outranks_same_version_rc() {
        let list = br#"[
          {"tag_name":"v90.1.2-rc.2","draft":false,"prerelease":true,"assets":[]},
          {"tag_name":"v90.1.2-rc.10","draft":false,"prerelease":true,"assets":[]},
          {"tag_name":"v90.1.1-rc.4","draft":false,"prerelease":true,"assets":[]},
          {"tag_name":"v90.1.1","draft":false,"prerelease":false,"assets":[]},
          {"tag_name":"v91.0.0","draft":true,"prerelease":false,"assets":[]}
        ]"#;
        let versions = parse_release_list(list, true).unwrap();
        assert_eq!(
            versions
                .iter()
                .map(|r| r.version.as_str())
                .collect::<Vec<_>>(),
            ["90.1.2-rc.10", "90.1.2-rc.2", "90.1.1", "90.1.1-rc.4"]
        );
        assert_eq!(parse_release_list(list, false).unwrap().len(), 1);
        let mut urls = Vec::new();
        let _ = Sources::default().check_with(RELEASE_API, true, |url| {
            urls.push(url.to_string());
            if url == RELEASE_LIST_API {
                Ok(list.to_vec())
            } else {
                Err("offline".into())
            }
        });
        assert_eq!(
            urls[1],
            format!("{RELEASES}/download/v90.1.2-rc.10/latest.json")
        );
    }
}
