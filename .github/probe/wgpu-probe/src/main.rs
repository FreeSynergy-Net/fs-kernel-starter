//! Diagnostic: replays what Blinc's renderer does to the device before its first frame, one step at a time, and says after which step a
//! DX12 adapter (WARP on the windows-2022 runner) loses the device (wgpu 26.0.1, the starter's version).
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use wgpu::*;

fn tex(device: &Device, label: &str, w: u32, h: u32, dim: TextureDimension, fmt: TextureFormat, usage: TextureUsages) -> Texture {
    device.create_texture(&TextureDescriptor {
        label: Some(label),
        size: Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: dim,
        format: fmt,
        usage,
        view_formats: &[],
    })
}

fn write(queue: &Queue, t: &Texture, w: u32, h: u32, bpp: u32) {
    let data = vec![7u8; (w * h * bpp) as usize];
    queue.write_texture(
        TexelCopyTextureInfo { texture: t, mip_level: 0, origin: Origin3d::ZERO, aspect: TextureAspect::All },
        &data,
        TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * bpp), rows_per_image: Some(h) },
        Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
}

fn main() {
    let instance = Instance::new(&InstanceDescriptor { backends: Backends::DX12, ..Default::default() });
    let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions {
        power_preference: PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
    }))
    .expect("adapter");
    println!("ADAPTER {:?}", adapter.get_info());
    println!("features {:?}", adapter.features());
    for with_bc in [false, true] {
        let features = if with_bc && adapter.features().contains(Features::TEXTURE_COMPRESSION_BC) { Features::TEXTURE_COMPRESSION_BC } else { Features::empty() };
        if with_bc && features.is_empty() { println!("BC not offered"); continue; }
        println!("=== device features {features:?}");
        let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor {
            required_features: features,
            required_limits: if Limits::default().check_limits(&adapter.limits()) { Limits::default() } else { adapter.limits() },
            memory_hints: MemoryHints::MemoryUsage,
            ..Default::default()
        }))
        .expect("device");
        let lost = Arc::new(AtomicBool::new(false));
        let l2 = lost.clone();
        device.set_device_lost_callback(move |r, m| { println!("  !! DEVICE LOST {r:?} {m}"); l2.store(true, Ordering::SeqCst); });
        device.on_uncaptured_error(Box::new(|e| println!("  !! uncaptured {e}")));
        let step = |name: &str| {
            queue.submit(None);
            let r = device.poll(PollType::Wait);
            println!("  after {name}: poll={r:?} lost={}", lost.load(Ordering::SeqCst));
        };
        step("device");
        let grad = tex(&device, "Gradient Texture", 256, 1, TextureDimension::D1, TextureFormat::Rgba8Unorm, TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING);
        write(&queue, &grad, 256, 1, 4);
        step("gradient D1 256x1 write");
        let p1 = tex(&device, "Placeholder Path Image", 1, 1, TextureDimension::D2, TextureFormat::Rgba8Unorm, TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING);
        write(&queue, &p1, 1, 1, 4);
        step("1x1 rgba write");
        let atlas = tex(&device, "Glyph Atlas Texture", 1024, 1024, TextureDimension::D2, TextureFormat::R8Unorm, TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING);
        let color = tex(&device, "Color Glyph Atlas Texture", 512, 512, TextureDimension::D2, TextureFormat::Rgba8UnormSrgb, TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING);
        step("atlas create");
        write(&queue, &atlas, 33, 16, 1);
        step("atlas small write 33x16 r8");
        write(&queue, &color, 20, 20, 4);
        step("color atlas write 20x20");
        let target = tex(&device, "picture", 1000, 760, TextureDimension::D2, TextureFormat::Bgra8Unorm, TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC | TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING);
        let view = target.create_view(&TextureViewDescriptor::default());
        step("picture texture");
        let mut enc = device.create_command_encoder(&CommandEncoderDescriptor::default());
        {
            let _p = enc.begin_render_pass(&RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(RenderPassColorAttachment { view: &view, resolve_target: None, depth_slice: None, ops: Operations { load: LoadOp::Clear(Color::WHITE), store: StoreOp::Store } })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
        }
        queue.submit(Some(enc.finish()));
        step("clear pass");
        let buf = device.create_buffer(&BufferDescriptor { label: Some("readback"), size: 1000 * 4 * 760, usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST, mapped_at_creation: false });
        let mut enc = device.create_command_encoder(&CommandEncoderDescriptor::default());
        enc.copy_texture_to_buffer(
            TexelCopyTextureInfo { texture: &target, mip_level: 0, origin: Origin3d::ZERO, aspect: TextureAspect::All },
            TexelCopyBufferInfo { buffer: &buf, layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4000), rows_per_image: Some(760) } },
            Extent3d { width: 1000, height: 760, depth_or_array_layers: 1 },
        );
        queue.submit(Some(enc.finish()));
        step("copy to buffer");
        buf.slice(..).map_async(MapMode::Read, |r| println!("  map_async: {r:?}"));
        step("map readback");
        let stage = device.create_buffer(&BufferDescriptor { label: Some("staging"), size: 4096, usage: BufferUsages::COPY_SRC | BufferUsages::MAP_WRITE, mapped_at_creation: true });
        stage.unmap();
        step("mapped_at_creation buffer");
    }
}
