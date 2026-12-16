//! Diagnostic: what a Windows runner's DX12 adapters accept for the textures of the layer cache (usage RENDER_ATTACHMENT|TEXTURE_BINDING|COPY_SRC|COPY_DST).
use wgpu::*;
fn main() {
    let instance = Instance::new(&InstanceDescriptor { backends: Backends::DX12, ..Default::default() });
    for a in instance.enumerate_adapters(Backends::DX12) {
        println!("ADAPTER {:?} limits.max_tex2d={} downlevel={:?}", a.get_info(), a.limits().max_texture_dimension_2d, a.get_downlevel_capabilities().flags);
    }
    for pref in [PowerPreference::HighPerformance, PowerPreference::LowPower] {
        let adapter = match pollster::block_on(instance.request_adapter(&RequestAdapterOptions { power_preference: pref, force_fallback_adapter: false, compatible_surface: None })) {
            Ok(a) => a,
            Err(e) => { println!("request_adapter {pref:?}: {e}"); continue; }
        };
        println!("== chosen for {pref:?}: {} ({:?})", adapter.get_info().name, adapter.get_info().device_type);
        let limits = if Limits::default().check_limits(&adapter.limits()) { Limits::default() } else { adapter.limits() };
        let (device, _q) = pollster::block_on(adapter.request_device(&DeviceDescriptor { required_limits: limits, ..Default::default() })).expect("device");
        for fmt in [TextureFormat::Rgba8Unorm, TextureFormat::Bgra8Unorm, TextureFormat::Rgba8UnormSrgb, TextureFormat::Bgra8UnormSrgb] {
            for (w, h) in [(64u32, 64u32), (1000, 760), (2000, 1520)] {
                device.push_error_scope(ErrorFilter::Validation);
                device.push_error_scope(ErrorFilter::OutOfMemory);
                let t = device.create_texture(&TextureDescriptor {
                    label: Some("probe"), size: Extent3d { width: w, height: h, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1,
                    dimension: TextureDimension::D2, format: fmt,
                    usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_SRC | TextureUsages::COPY_DST,
                    view_formats: &[],
                });
                let _v = t.create_view(&TextureViewDescriptor::default());
                let oom = pollster::block_on(device.pop_error_scope());
                let val = pollster::block_on(device.pop_error_scope());
                println!("  {fmt:?} {w}x{h}: oom={oom:?} validation={val:?}");
            }
        }
    }
}
