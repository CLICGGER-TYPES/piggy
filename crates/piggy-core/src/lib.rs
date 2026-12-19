//! Shared domain core for the GPUI native shell and the future DSH WASM shell.

/// Version from the repository VERSION file, injected by build.rs.
pub const VERSION: &str = env!("PIGGY_VERSION");

/// Compare two version strings using SemVer precedence (including `-rc.N` prereleases),
/// falling back to dot-separated numeric comparison for non-SemVer inputs.
pub fn compare_versions(left: &str, right: &str) -> std::cmp::Ordering {
    fn clean(v: &str) -> &str {
        v.trim().trim_start_matches('v')
    }
    if let (Ok(a), Ok(b)) = (
        semver::Version::parse(clean(left)),
        semver::Version::parse(clean(right)),
    ) {
        return a.cmp(&b);
    }
    let parse = |v: &str| {
        clean(v)
            .split('.')
            .map(|part| part.parse::<u64>().unwrap_or(0))
            .collect::<Vec<_>>()
    };
    parse(left).cmp(&parse(right))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_exposed() {
        assert!(!VERSION.is_empty());
    }

    #[test]
    fn compare_versions_handles_prereleases() {
        use std::cmp::Ordering;
        assert_eq!(compare_versions("0.1.4", "0.1.5-rc.1"), Ordering::Less);
        assert_eq!(compare_versions("0.1.5-rc.1", "0.1.5-rc.2"), Ordering::Less);
        assert_eq!(compare_versions("0.1.5-rc.1", "0.1.5"), Ordering::Less);
        assert_eq!(
            compare_versions("0.1.5-rc.1", "0.1.5-rc.1"),
            Ordering::Equal
        );
        assert_eq!(compare_versions("0.1.6", "0.1.5-rc.1"), Ordering::Greater);
    }
}

pub mod achievements;
pub mod activity;
pub mod animalese;
pub mod dex_catalog;
pub mod dialogue;
pub mod event_auth;
pub mod extension_ipc;
pub mod extensions;
pub mod farm;
pub mod fishing;
pub mod gpu;
pub mod growth;
pub mod interests;
pub mod items;
pub mod jobs;
pub mod life;
pub mod mine;
pub mod motion;
pub mod offline;
pub mod panel_lock;
pub mod profile;
pub mod save;
pub mod scene_actions;
pub mod school;
pub mod skins;
pub mod stats;
pub mod travel;
pub mod update;
pub mod voice;
pub mod wardrobe;
pub mod work_events;
