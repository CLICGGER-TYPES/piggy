//! GPU selection policy for hybrid Linux machines.
//!
//! On an Intel iGPU + discrete GPU laptop the Vulkan loader enumerates the
//! discrete ICD first. Both GPUI/Blade and Bevy/wgpu then load the discrete
//! driver's shader compiler and buffers even when the selected adapter is the
//! integrated one, which costs ~70-200 MiB of process RSS for a 2D desktop
//! pet. Restricting the loader to the integrated ICD keeps the same rendering
//! (verified 60 fps and identical screenshots) at a much lower footprint.
//!
//! `PIGGY_GPU=discrete` opts out. An explicit `VK_ICD_FILENAMES` always wins.

#[cfg(target_os = "linux")]
const INTEL_ICD: &str = "/usr/share/vulkan/icd.d/intel_icd.json";
#[cfg(target_os = "linux")]
const DISCRETE_ICDS: [&str; 2] = [
    "/usr/share/vulkan/icd.d/nvidia_icd.json",
    "/usr/share/vulkan/icd.d/radeon_icd.json",
];

/// Pure decision used by tests and by the Linux wrapper below.
pub fn should_force_integrated(
    explicit_icd: bool,
    setting: &str,
    intel_icd: bool,
    discrete_icd: bool,
) -> bool {
    if explicit_icd || !intel_icd {
        return false;
    }
    match setting.trim().to_ascii_lowercase().as_str() {
        "discrete" | "nvidia" | "dgpu" => false,
        "integrated" | "intel" | "igpu" => true,
        "" | "auto" => discrete_icd,
        _ => false,
    }
}

/// Point the Vulkan loader at the integrated Intel driver on hybrid Linux.
///
/// Call this once at the top of `main`, before any renderer or worker thread
/// starts. It is a no-op off Linux, when `VK_ICD_FILENAMES` is already set,
/// when `PIGGY_GPU=discrete`, or when there is no Intel ICD.
pub fn prefer_integrated_vulkan() {
    #[cfg(target_os = "linux")]
    {
        let explicit = std::env::var_os("VK_ICD_FILENAMES").is_some();
        let setting = std::env::var("PIGGY_GPU").unwrap_or_default();
        let intel = std::path::Path::new(INTEL_ICD).is_file();
        let discrete = DISCRETE_ICDS
            .iter()
            .any(|path| std::path::Path::new(path).is_file());
        if should_force_integrated(explicit, &setting, intel, discrete) {
            // SAFETY: called from `main` before any other thread exists; the
            // app does not spawn Vulkan clients from child processes.
            unsafe {
                std::env::set_var("VK_ICD_FILENAMES", INTEL_ICD);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::should_force_integrated;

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
        assert!(should_force_integrated(false, "integrated", true, false));
        assert!(!should_force_integrated(false, "integrated", false, true));
        assert!(!should_force_integrated(false, "unknown", true, true));
    }
}
