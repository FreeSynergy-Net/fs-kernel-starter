//! The window libraries are loaded at run time, so the packages RECOMMEND them (rpm `recommends`, deb `recommends`) and never require them: a machine
//! without a display must still install the starter. Tests: example-based. Mutants: a library moved under `requires`; the deb without its libraries;
//! the rpm without `recommends`.
//!
//! Pattern: Contract Test - the manifest keeps the weak relation of the window libraries.

use std::fs;

fn manifest() -> toml::Table {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
    fs::read_to_string(path)
        .expect("read Cargo.toml")
        .parse()
        .expect("parse Cargo.toml")
}

fn rpm(m: &toml::Table, key: &str) -> toml::Table {
    m["package"]["metadata"]["generate-rpm"][key]
        .as_table()
        .cloned()
        .unwrap_or_else(|| panic!("[generate-rpm.{key}]"))
}

#[test]
fn rpm_recommends_the_window_libraries_and_does_not_require_them() {
    let m = manifest();
    let recommends = rpm(&m, "recommends");
    let requires = rpm(&m, "requires");
    for name in ["libxkbcommon", "libX11", "vulkan-loader", "mesa-libEGL"] {
        assert!(recommends.contains_key(name), "recommends lacks `{name}`");
        assert!(
            !requires.contains_key(name),
            "`{name}` must not be required"
        );
    }
}

#[test]
fn deb_recommends_the_window_libraries_and_does_not_depend_on_them() {
    let m = manifest();
    let deb = &m["package"]["metadata"]["deb"];
    let recommends = deb["recommends"].as_str().expect("deb recommends");
    let depends = deb["depends"].as_str().expect("deb depends");
    for name in ["libxkbcommon0", "libx11-6", "libvulkan1", "libegl1"] {
        assert!(recommends.contains(name), "recommends lacks `{name}`");
        assert!(!depends.contains(name), "`{name}` must not be a depends");
    }
}
