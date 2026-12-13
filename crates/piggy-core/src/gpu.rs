//! Keep the always-on desktop pet on a low-power GPU without hiding adapters
//! from the independently rendered 3D world.

use std::{process::Command, sync::OnceLock};

const ICD: &str = "VK_ICD_FILENAMES";
static INJECTED_ICD: OnceLock<&'static str> = OnceLock::new();

fn integrated(setting: &str) -> bool {
    matches!(
        setting.trim().to_ascii_lowercase().as_str(),
        "integrated" | "intel" | "igpu"
    )
}

pub fn integrated_requested() -> bool {
    integrated(&std::env::var("PIGGY_GPU").unwrap_or_default())
}

pub fn should_force_integrated(
    explicit_icd: bool,
    setting: &str,
    has_integrated: bool,
    hybrid: bool,
) -> bool {
    !explicit_icd
        && has_integrated
        && (integrated(setting)
            || (hybrid
                && (setting.trim().is_empty() || setting.trim().eq_ignore_ascii_case("auto"))))
}

#[cfg(target_os = "linux")]
struct IntegratedDriver {
    path: &'static str,
    hybrid: bool,
    primary: bool,
}

#[cfg(target_os = "linux")]
impl IntegratedDriver {
    fn prefer_secondary(&self, setting: &str) -> bool {
        self.primary
            && self.hybrid
            && matches!(
                setting.trim().to_ascii_lowercase().as_str(),
                "discrete" | "dgpu" | "nvidia"
            )
    }
}

/// An installed Mesa ICD alone says nothing about installed hardware. In
/// particular, don't hide the only GPU on a machine with a discrete card.
#[cfg(target_os = "linux")]
fn integrated_driver() -> Option<IntegratedDriver> {
    use std::{fs, path::Path};
    let mut cards = 0;
    let mut intel_primary = None;
    let mut amd_primary = false;
    let mut nvidia = false;
    for entry in fs::read_dir("/sys/class/drm").ok()?.flatten() {
        let path = entry.path().join("device");
        if !entry.file_name().to_string_lossy().starts_with("card") || !path.join("drm").is_dir() {
            continue;
        }
        let Ok(vendor) = fs::read_to_string(path.join("vendor")) else {
            continue;
        };
        let primary = fs::read_to_string(path.join("boot_vga")).is_ok_and(|v| v.trim() == "1");
        cards += 1;
        match vendor.trim() {
            // Intel integrated graphics live at PCI 00:02.0, unlike Arc cards.
            "0x8086"
                if path
                    .canonicalize()
                    .is_ok_and(|p| p.ends_with("0000:00:02.0")) =>
            {
                intel_primary = Some(primary)
            }
            "0x1002" => amd_primary |= primary,
            "0x10de" => nvidia = true,
            _ => {}
        }
    }
    let drivers = if intel_primary.is_some() {
        [
            "/usr/share/vulkan/icd.d/intel_icd.json",
            "/usr/share/vulkan/icd.d/intel_icd.x86_64.json",
        ]
    } else if amd_primary && nvidia {
        [
            "/usr/share/vulkan/icd.d/radeon_icd.json",
            "/usr/share/vulkan/icd.d/radeon_icd.x86_64.json",
        ]
    } else {
        return None;
    };
    drivers
        .into_iter()
        .find(|p| Path::new(p).is_file())
        .map(|path| IntegratedDriver {
            path,
            hybrid: cards > 1,
            primary: intel_primary.unwrap_or(amd_primary),
        })
}

/// Call once at startup, before any worker threads or Vulkan clients.
pub fn prefer_integrated_vulkan() {
    #[cfg(target_os = "linux")]
    {
        if [
            ICD,
            "VK_DRIVER_FILES",
            "DRI_PRIME",
            "MESA_VK_DEVICE_SELECT",
            "__NV_PRIME_RENDER_OFFLOAD",
        ]
        .iter()
        .any(|key| std::env::var_os(key).is_some())
        {
            return;
        }
        let Some(driver) = integrated_driver() else {
            return;
        };
        let setting = std::env::var("PIGGY_GPU").unwrap_or_default();
        if should_force_integrated(false, &setting, true, driver.hybrid) {
            // SAFETY: both binaries call this from single-threaded main.
            unsafe { std::env::set_var(ICD, driver.path) };
            let _ = INJECTED_ICD.set(driver.path);
        } else if driver.prefer_secondary(&setting) {
            // Blade picks the first suitable device. PRIME reorders the list
            // without filtering devices out of the child's Vulkan instance.
            // SAFETY: as above, this runs before the first worker thread.
            unsafe { std::env::set_var("DRI_PRIME", "1") };
        }
    }
}

/// Remove only our own desktop optimisation. Even an explicit choice of the
/// very same driver must survive an exec.
pub fn configure_3d_child_env(command: &mut Command) {
    configure_child(
        command,
        INJECTED_ICD.get().copied(),
        std::env::var_os(ICD).as_deref(),
        integrated_requested(),
    );
}

fn configure_child(
    command: &mut Command,
    injected: Option<&str>,
    current: Option<&std::ffi::OsStr>,
    low_power: bool,
) {
    if !low_power && injected.is_some_and(|path| Some(std::ffi::OsStr::new(path)) == current) {
        command.env_remove(ICD);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_prefers_integrated_only_on_hybrid() {
        assert!(should_force_integrated(false, "", true, true));
        assert!(should_force_integrated(false, "auto", true, true));
        assert!(!should_force_integrated(false, "", true, false));
        assert!(!should_force_integrated(false, "", false, true));
    }

    #[test]
    fn explicit_choice_and_loader_env_win() {
        assert!(!should_force_integrated(true, "integrated", true, true));
        assert!(!should_force_integrated(false, "discrete", true, true));
        for alias in ["integrated", " Intel ", "IGPU"] {
            assert!(should_force_integrated(false, alias, true, false));
        }
        assert!(!should_force_integrated(false, "integrated", false, true));
        assert!(!should_force_integrated(false, "unknown", true, true));
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn prime_hint_only_for_discrete_on_an_integrated_primary_hybrid() {
        let mut driver = IntegratedDriver {
            path: "intel",
            hybrid: true,
            primary: true,
        };
        assert!(driver.prefer_secondary("dGPU"));
        assert!(!driver.prefer_secondary("auto"));
        driver.primary = false;
        assert!(!driver.prefer_secondary("discrete"));
        driver.primary = true;
        driver.hybrid = false;
        assert!(!driver.prefer_secondary("discrete"));
    }

    #[test]
    fn child_only_loses_automatic_filter() {
        let removed = |injected, low_power| {
            let mut cmd = Command::new("piggy-scene");
            configure_child(&mut cmd, injected, Some("intel".as_ref()), low_power);
            cmd.get_envs()
                .any(|(name, value)| name == ICD && value.is_none())
        };
        assert!(removed(Some("intel"), false));
        assert!(!removed(Some("intel"), true));
        assert!(!removed(None, false));
        assert!(!removed(Some("other"), false));
    }
}
