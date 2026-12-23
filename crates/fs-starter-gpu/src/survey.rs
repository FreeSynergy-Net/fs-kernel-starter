//! Lists the adapters of the machine with wgpu (the one copy of the graph: the window toolkit's), before the window opens.
//!
//! Pattern: Adapter - wgpu's `AdapterInfo` into our [`Adapter`] words, once, at the edge.

use super::adapter::{Adapter, Kind};
use super::rules::rules;

/// Which backends are started for the list.
#[derive(Clone, Copy)]
pub(super) enum Scope {
    /// Only the `needs` of this operating system (`data/graphics.toml`): nothing the window never uses is touched.
    Needed,
    /// Every backend of the build (only after a graphics failure).
    All,
}

fn backends(scope: Scope) -> wgpu::Backends {
    match scope {
        Scope::All => wgpu::Backends::all(),
        Scope::Needed => rules()
            .backends_for(std::env::consts::OS)
            .iter()
            .fold(wgpu::Backends::empty(), |all, word| {
                all | backend_flag(word)
            }),
    }
}

/// The wgpu flag of a stable backend word (an unknown word adds nothing).
fn backend_flag(word: &str) -> wgpu::Backends {
    match word {
        "dx12" => wgpu::Backends::DX12,
        "vulkan" => wgpu::Backends::VULKAN,
        "metal" => wgpu::Backends::METAL,
        "gl" => wgpu::Backends::GL,
        _ => wgpu::Backends::empty(),
    }
}

/// The adapters the chosen backends see, or `None` when a backend panicked while it was loaded (a broken driver stack).
pub(super) fn adapters(scope: Scope) -> Option<Vec<Adapter>> {
    let chosen = backends(scope);
    if chosen.is_empty() {
        return Some(Vec::new());
    }
    std::panic::catch_unwind(|| {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: chosen,
            ..Default::default()
        });
        instance
            .enumerate_adapters(chosen)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_needed_backends_are_fewer_than_all_and_unknown_words_add_nothing() {
        assert!(backend_flag("nonsense").is_empty());
        assert_eq!(backend_flag("dx12"), wgpu::Backends::DX12);
        assert_ne!(backends(Scope::Needed), wgpu::Backends::all());
    }
}
