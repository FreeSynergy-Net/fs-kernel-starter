//! Diagnostic only (test branch): draws small pictures of growing kinds, one per test, to see which kind loses the device on WARP.
use blinc_layout::div::div;
use blinc_layout::text::text;
use fs_components_render::{Canvas, RenderError, draw_to_png};

fn run(name: &str, css: &str, build: impl FnOnce(f32, f32) -> blinc_layout::div::Div) {
    let path = std::env::temp_dir().join(format!("warp-{name}.png"));
    let canvas = Canvas::new(200, 120, css);
    let r = draw_to_png(&canvas, |w, h| build(w, h), || {}, &path);
    println!("CASE {name}: {r:?}");
    if let Err(RenderError::NoGraphics(why)) = &r {
        println!("skipped: {why}");
        return;
    }
    r.unwrap();
}

#[test]
fn c1_box() {
    run("c1_box", ".b{background:#336699;}", |w, h| div().w(w).h(h).class("b"));
}
#[test]
fn c2_radius_border() {
    run("c2_radius_border", ".b{background:#336699;border-radius:12px;border:2px solid #000000;}", |w, h| div().w(w).h(h).class("b"));
}
#[test]
fn c3_shadow() {
    run("c3_shadow", ".o{background:#ffffff;} .b{background:#336699;box-shadow:0 4px 12px rgba(0,0,0,0.4);border-radius:8px;}", |w, h| {
        div().w(w).h(h).class("o").child(div().w(100.0).h(60.0).m(20.0).class("b"))
    });
}
#[test]
fn c4_text() {
    run("c4_text", ".b{background:#ffffff;}", |w, h| div().w(w).h(h).class("b").child(text("Hello WARP")));
}
#[test]
fn c5_many() {
    run("c5_many", ".b{background:#ffffff;} .c{background:#336699;border-radius:3px;}", |w, h| {
        let mut d = div().w(w).h(h).class("b").flex_row().flex_wrap();
        for _ in 0..300 {
            d = d.child(div().w(8.0).h(8.0).m(1.0).class("c"));
        }
        d
    });
}
#[test]
fn c6_opacity_layer() {
    run("c6_opacity_layer", ".b{background:#ffffff;} .c{background:#336699;opacity:0.5;}", |w, h| {
        div().w(w).h(h).class("b").child(div().w(100.0).h(60.0).class("c").child(text("x")))
    });
}
#[test]
fn c7_overflow_clip() {
    run("c7_clip", ".b{background:#ffffff;overflow:hidden;border-radius:10px;} .c{background:#336699;}", |w, h| {
        div().w(w).h(h).class("b").overflow_clip().child(div().w(400.0).h(300.0).class("c"))
    });
}
