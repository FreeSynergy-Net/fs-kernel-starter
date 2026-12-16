//! Lists the adapters of the machine with wgpu (the one copy of the graph: the window toolkit's), before the window opens.
//!
//! Pattern: Adapter - wgpu's `AdapterInfo` into our [`Adapter`] words, once, at the edge.

use super::adapter::{Adapter, Kind};

/// The adapters the compiled backends see, or `None` when a backend panicked while it was loaded (a broken driver stack).
pub(super) fn adapters() -> Option<Vec<Adapter>> {
    std::panic::catch_unwind(|| {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });
        instance
            .enumerate_adapters(wgpu::Backends::all())
            .iter()
            .map(|a| {
                let info = a.get_info();
                Adapter {
                    name: info.name,
                    backend: backend_word(info.backend).to_owned(),
                    kind: kind_of(info.device_type),
                    driver: format!("{} {}", info.driver, info.driver_info)
                        .trim()
                        .to_owned(),
                    meets_limits: wgpu::Limits::downlevel_webgl2_defaults()
                        .check_limits(&a.limits()),
                }
            })
            .collect()
    })
    .ok()
}

/// The stable word of a backend (the report format does not follow wgpu's debug names).
fn backend_word(backend: wgpu::Backend) -> &'static str {
    match backend {
        wgpu::Backend::Dx12 => "dx12",
        wgpu::Backend::Vulkan => "vulkan",
        wgpu::Backend::Metal => "metal",
        wgpu::Backend::Gl => "gl",
        wgpu::Backend::BrowserWebGpu => "webgpu",
        wgpu::Backend::Noop => "noop",
    }
}

fn kind_of(device: wgpu::DeviceType) -> Kind {
    match device {
        wgpu::DeviceType::DiscreteGpu => Kind::Discrete,
        wgpu::DeviceType::IntegratedGpu => Kind::Integrated,
        wgpu::DeviceType::VirtualGpu => Kind::Virtual,
        wgpu::DeviceType::Cpu => Kind::Software,
        wgpu::DeviceType::Other => Kind::Other,
    }
}
