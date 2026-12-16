//! Minimal reproducer: one box with a bottom border only, drawn headless by Blinc. Blinc routes it to the
//! `SDF Core Simple Pipeline` (simple core primitive that is not "plain": non-uniform border). On the WARP
//! DX12 adapter ("Microsoft Basic Render Driver", windows-2022 runner) the device is removed (0x887A0005)
//! as soon as that pipeline executes; every later wgpu call then fails. Passes on other adapters.
//! Run with `RUST_LOG`-style output not needed: the wgpu logger below prints warnings/errors.
use blinc_app::{BlincApp, BlincConfig};
use blinc_core::Color;
use blinc_layout::div::div;
use blinc_layout::prelude::RenderTree;

struct L;
impl log::Log for L {
    fn enabled(&self, m: &log::Metadata) -> bool { m.level() <= log::Level::Warn }
    fn log(&self, r: &log::Record) { eprintln!("{} {}: {}", r.level(), r.target(), r.args()); }
    fn flush(&self) {}
}

fn main() {
    static LOGGER: L = L;
    let _ = log::set_logger(&LOGGER);
    log::set_max_level(log::LevelFilter::Warn);
    let (w, h) = (200u32, 120u32);
    let mut app = BlincApp::with_config(BlincConfig { sample_count: 1, ..Default::default() }).expect("app");
    app.device().set_device_lost_callback(|r, m| eprintln!("DEVICE LOST {r:?}: {m}"));
    app.device().on_uncaptured_error(Box::new(|e| eprintln!("uncaptured: {e}")));
    blinc_layout::init_text_measurer();
    // Only the bottom border: a non-uniform border. Replace with `.border(1.0, c)` and the plain pipeline is used: passes.
    let uniform = std::env::args().any(|a| a == "uniform");
    let base = div().w(w as f32).h(h as f32).bg(Color::WHITE);
    let ui = if uniform { base.border(1.0, Color::BLACK) } else { base.border_bottom(1.0, Color::BLACK) };
    let mut tree = RenderTree::from_element(&ui);
    tree.compute_layout(w as f32, h as f32);
    let tex = app.device().create_texture(&wgpu::TextureDescriptor {
        label: Some("target"),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
        format: app.texture_format(),
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    app.render_tree(&tree, &view, w, h).expect("render");
    let px = app.read_texture_to_rgba8(&tex, w, h).expect("read back");
    println!("OK: {} bytes", px.len());
}
