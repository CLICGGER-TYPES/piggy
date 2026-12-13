use anyhow::{Context, Result};
use util::ResultExt;
use windows::Win32::{
    Foundation::HMODULE,
    Graphics::{
        Direct3D::{
            D3D_DRIVER_TYPE_UNKNOWN, D3D_DRIVER_TYPE_WARP, D3D_FEATURE_LEVEL,
            D3D_FEATURE_LEVEL_10_1, D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_11_1,
        },
        Direct3D11::{
            D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_CREATE_DEVICE_DEBUG,
            D3D11_FEATURE_D3D10_X_HARDWARE_OPTIONS, D3D11_FEATURE_DATA_D3D10_X_HARDWARE_OPTIONS,
            D3D11_SDK_VERSION, D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext,
        },
        Dxgi::{
            CreateDXGIFactory2, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_CREATE_FACTORY_DEBUG,
            DXGI_CREATE_FACTORY_FLAGS, IDXGIAdapter, IDXGIAdapter1, IDXGIDevice, IDXGIFactory2,
        },
    },
};
use windows::core::Interface;

pub(crate) fn try_to_recover_from_device_lost<T>(
    mut f: impl FnMut() -> Result<T>,
    on_success: impl FnOnce(T),
    on_error: impl FnOnce(),
) {
    let result = (0..5).find_map(|i| {
        if i > 0 {
            // Add a small delay before retrying
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        f().log_err()
    });

    if let Some(result) = result {
        on_success(result);
    } else {
        on_error();
    }
}

#[derive(Clone)]
pub(crate) struct DirectXDevices {
    pub(crate) adapter: IDXGIAdapter1,
    pub(crate) dxgi_factory: IDXGIFactory2,
    pub(crate) device: ID3D11Device,
    pub(crate) device_context: ID3D11DeviceContext,
}

impl DirectXDevices {
    pub(crate) fn new() -> Result<Self> {
        let debug_layer_available = check_debug_layer_available();
        let dxgi_factory =
            get_dxgi_factory(debug_layer_available).context("Creating DXGI factory")?;
        if std::env::var("GPUI_FORCE_WARP").as_deref() == Ok("1") {
            return Self::create(&dxgi_factory, None, false).context("Creating forced WARP device");
        }
        // A software adapter may be enumerated before usable hardware. Try
        // each hardware device once, then explicitly ask the runtime for WARP.
        for index in 0.. {
            let Ok(adapter) = (unsafe { dxgi_factory.EnumAdapters1(index) }) else {
                break;
            };
            if unsafe { adapter.GetDesc1() }
                .is_ok_and(|desc| desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0)
            {
                continue;
            }
            match Self::create(&dxgi_factory, Some(&adapter), debug_layer_available) {
                Ok(devices) => return Ok(devices),
                Err(error) => log::warn!("D3D11 adapter {index} unavailable: {error:#}"),
            }
        }
        log::warn!("No usable hardware D3D11 adapter. Trying WARP.");
        Self::create(&dxgi_factory, None, false).context("Creating D3D11 WARP software device")
    }

    fn create(
        dxgi_factory: &IDXGIFactory2,
        adapter: Option<&IDXGIAdapter>,
        debug: bool,
    ) -> Result<Self> {
        let mut device = None;
        let mut context = None;
        let mut level = D3D_FEATURE_LEVEL::default();
        let mut flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT;
        if debug {
            flags |= D3D11_CREATE_DEVICE_DEBUG;
        }
        let driver = if adapter.is_some() {
            D3D_DRIVER_TYPE_UNKNOWN
        } else {
            D3D_DRIVER_TYPE_WARP
        };
        unsafe {
            D3D11CreateDevice(
                adapter,
                driver,
                HMODULE::default(),
                flags,
                Some(&[
                    D3D_FEATURE_LEVEL_11_1,
                    D3D_FEATURE_LEVEL_11_0,
                    D3D_FEATURE_LEVEL_10_1,
                ]),
                D3D11_SDK_VERSION,
                Some(&mut device),
                Some(&mut level),
                Some(&mut context),
            )
        }
        .context("D3D11CreateDevice")?;
        let device = device.context("D3D11 returned no device")?;
        // Structured buffers are core at FL 11. The optional Direct3D 10.x
        // feature bit only describes the Shader Model 4.x path.
        if level == D3D_FEATURE_LEVEL_10_1 {
            let mut data = D3D11_FEATURE_DATA_D3D10_X_HARDWARE_OPTIONS::default();
            unsafe {
                device.CheckFeatureSupport(
                    D3D11_FEATURE_D3D10_X_HARDWARE_OPTIONS,
                    (&raw mut data).cast(),
                    std::mem::size_of_val(&data) as u32,
                )
            }
            .context("Checking D3D10.x structured buffer support")?;
            anyhow::ensure!(
                data.ComputeShaders_Plus_RawAndStructuredBuffers_Via_Shader_4_x
                    .as_bool(),
                "D3D10.x adapter lacks structured buffers"
            );
        }
        let adapter: IDXGIAdapter1 = unsafe { device.cast::<IDXGIDevice>()?.GetAdapter()?.cast()? };
        if let Ok(desc) = unsafe { adapter.GetDesc1() } {
            let name = String::from_utf16_lossy(&desc.Description);
            log::info!(
                "D3D11 device: {} (feature level {:#x})",
                name.trim_end_matches('\0'),
                level.0
            );
        }
        Ok(Self {
            adapter,
            dxgi_factory: dxgi_factory.clone(),
            device,
            device_context: context.context("D3D11 returned no immediate context")?,
        })
    }
}

#[inline]
fn check_debug_layer_available() -> bool {
    #[cfg(debug_assertions)]
    {
        use windows::Win32::Graphics::Dxgi::{DXGIGetDebugInterface1, IDXGIInfoQueue};

        unsafe { DXGIGetDebugInterface1::<IDXGIInfoQueue>(0) }
            .log_err()
            .is_some()
    }
    #[cfg(not(debug_assertions))]
    {
        false
    }
}

#[inline]
fn get_dxgi_factory(debug_layer_available: bool) -> Result<IDXGIFactory2> {
    let factory_flag = if debug_layer_available {
        DXGI_CREATE_FACTORY_DEBUG
    } else {
        #[cfg(debug_assertions)]
        log::warn!(
            "Failed to get DXGI debug interface. DirectX debugging features will be disabled."
        );
        DXGI_CREATE_FACTORY_FLAGS::default()
    };
    unsafe { Ok(CreateDXGIFactory2(factory_flag)?) }
}
