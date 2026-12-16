//! Diagnostic only (test branch): draws small pictures of growing kinds, one per test, to see which kind loses the device on WARP.
use blinc_layout::div::div;
use blinc_layout::svg::svg;
use blinc_layout::text::text;
use fs_components_render::{Canvas, RenderError, draw_to_png};

fn run(name: &str, css: &str, build: impl FnOnce(f32, f32) -> blinc_layout::div::Div) {
    run_sized(name, 200, 120, false, css, build);
}

fn run_sized(name: &str, w: u32, h: u32, window_styles: bool, css: &str, build: impl FnOnce(f32, f32) -> blinc_layout::div::Div) {
    let path = std::env::temp_dir().join(format!("warp-{name}.png"));
    let mut canvas = Canvas::new(w, h, css);
    if window_styles {
        canvas = canvas.with_window_styles();
    }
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

const WORDS: [&str; 15] = ["Tasks", "Program", "Task", "View", "Edit", "Help", "rerum", "3/86", "qui", "quaerat", "et sunt", "architecto quia d…", "voluptatem velit aut quae", "+ Add card", "Locked: detail; the rest works · Sample data (not your records)"];

#[test]
fn c8_big_texts() {
    run_sized("c8_big_texts", 1000, 760, false, ".b{background:#ffffff;}", |w, h| {
        let mut d = div().w(w).h(h).class("b");
        for t in WORDS {
            d = d.child(text(t));
        }
        d
    });
}
#[test]
fn c9_big_prims() {
    run_sized("c9_big_prims", 1000, 760, false, ".b{background:#ffffff;} .c{background:#336699;border-radius:3px;}", |w, h| {
        let mut d = div().w(w).h(h).class("b").flex_row().flex_wrap();
        for _ in 0..350 {
            d = d.child(div().w(40.0).h(20.0).m(1.0).class("c"));
        }
        d
    });
}
#[test]
fn c10_symbols() {
    run_sized("c10_symbols", 400, 120, false, ".b{background:#ffffff;}", |w, h| div().w(w).h(h).class("b").child(text("\u{22EF} \u{00B7} \u{2026} \u{2713} \u{25B6}")));
}
#[test]
fn c11_window_styles() {
    run_sized("c11_window_styles", 400, 200, true, ".b{background:#ffffff;}", |w, h| div().w(w).h(h).class("b").child(text("Tasks")));
}
#[test]
fn c12_size_1000x760_box() {
    run_sized("c12_1000x760_box", 1000, 760, false, ".b{background:#336699;}", |w, h| div().w(w).h(h).class("b"));
}

const ICON: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"#000000\" stroke-width=\"2\"><path d=\"M4 4h16v16H4z\"/><circle cx=\"12\" cy=\"12\" r=\"5\"/></svg>";

#[test]
fn c13_svg_one() {
    run_sized("c13_svg_one", 200, 120, false, ".b{background:#ffffff;}", |w, h| div().w(w).h(h).class("b").child(svg(ICON).size(24.0, 24.0)));
}
#[test]
fn c14_svg_many() {
    run_sized("c14_svg_many", 400, 200, false, ".b{background:#ffffff;}", |w, h| {
        let mut d = div().w(w).h(h).class("b").flex_row().flex_wrap();
        for _ in 0..15 {
            d = d.child(svg(ICON).size(24.0, 24.0));
        }
        d
    });
}

#[test]
fn c15_linear_gradient() {
    run("c15_linear_gradient", ".b{background:linear-gradient(90deg,#ff0000,#0000ff);}", |w, h| div().w(w).h(h).class("b"));
}
#[test]
fn c16_radial_gradient() {
    run("c16_radial_gradient", ".b{background:radial-gradient(circle,#ff0000,#0000ff);}", |w, h| div().w(w).h(h).class("b"));
}
#[test]
fn c17_alternating_kinds() {
    run("c17_alternating", ".p{background:#336699;} .r{background:#996633;border-radius:10px;} .s{background:#ffffff;border:2px solid #000000;border-radius:6px;}", |w, h| {
        div().w(w).h(h).flex_row().child(div().w(30.0).h(30.0).class("p")).child(div().w(30.0).h(30.0).class("r")).child(div().w(30.0).h(30.0).class("p")).child(div().w(30.0).h(30.0).class("s")).child(div().w(30.0).h(30.0).class("r"))
    });
}
#[test]
fn c18_border_only() {
    run("c18_border_only", ".s{border:2px solid #000000;}", |w, h| div().w(w).h(h).class("s"));
}
#[test]
fn c19_border_radius_plain_mix_with_text() {
    run("c19_mix_text", ".p{background:#eeeeee;} .r{background:#996633;border-radius:10px;}", |w, h| {
        div().w(w).h(h).class("p").child(text("a")).child(div().w(40.0).h(20.0).class("r")).child(text("b")).child(div().w(40.0).h(20.0).class("p"))
    });
}

#[test]
fn c20_alpha_bar() {
    run_sized("c20_alpha_bar", 1000, 760, false, ".b{background:#f3f3f3;} .a{background:rgba(209,52,56,0.1);}", |w, h| {
        div().w(w).h(h).class("b").flex_col().child(div().w(w).h(688.0)).child(div().w(w).h(28.0).class("a"))
    });
}
#[test]
fn c21_clipped_transparent_rounded() {
    run_sized("c21_clip_transparent", 1000, 760, false, ".b{background:#f3f3f3;} .bar{background:#ffffff;overflow:hidden;} .t{background:transparent;border-radius:2px;}", |w, h| {
        div().w(w).h(h).class("b").child(div().w(w).h(44.0).class("bar").overflow_clip().child(div().w(48.0).h(28.0).class("t")))
    });
}
#[test]
fn c22_all_four_rects() {
    run_sized("c22_four_rects", 1000, 760, false, ".b{background:#f3f3f3;} .bar{background:#ffffff;overflow:hidden;} .t{background:transparent;border-radius:2px;} .a{background:rgba(209,52,56,0.1);}", |w, h| {
        div().w(w).h(h).class("b").flex_col()
            .child(div().w(w).h(44.0).class("bar").overflow_clip().child(div().w(48.0).h(28.0).class("t")).child(text("Tasks")))
            .child(div().w(w).h(688.0))
            .child(div().w(w).h(28.0).class("a").overflow_clip().child(text("Locked: detail; the rest works")))
    });
}

#[test]
fn c23_border_bottom_only() {
    run("c23_border_bottom", ".b{background:#ffffff;border-bottom:1px solid #cccccc;}", |w, h| div().w(w).h(h).class("b"));
}
#[test]
fn c24_border_left_only_rounded() {
    run("c24_border_left_rounded", ".b{background:#ffffff;border-left:3px solid #336699;border-radius:4px;}", |w, h| div().w(w).h(h).class("b"));
}
#[test]
fn c25_bar_with_bottom_border_in_page() {
    run_sized("c25_bar_page", 1000, 760, false, ".p{background:#f3f3f3;} .bar{background:#ffffff;border-bottom:1px solid #d0d0d0;}", |w, h| {
        div().w(w).h(h).class("p").child(div().w(w).h(44.0).class("bar"))
    });
}
