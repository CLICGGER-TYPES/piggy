//! Shared domain core for the GPUI native shell and the future DSH WASM shell.

/// Version from the repository VERSION file, injected by build.rs.
pub const VERSION: &str = env!("PIGGY_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_exposed() {
        assert!(!VERSION.is_empty());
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
