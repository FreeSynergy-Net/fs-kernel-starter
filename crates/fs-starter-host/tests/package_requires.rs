//! The starter package REQUIRES the settings module in version >= 0.11.2 (rpm `requires`; deb `recommends` until the deb channel carries the module), under the real package name of its release
//! (`fs-module-settings`), and does not only recommend it: without the module the starter's own start of the settings service fails, and before 0.11.2
//! the AI seat could switch `fs.mcp.enabled`. Tests: example-based. Mutants: the minimum lowered to 0.11.1; the name `fs-module-setting`; the line back
//! under `recommends`; the deb without `recommends`.

use std::fs;

const MODULE: &str = "fs-module-settings";
const MINIMUM: (u32, u32, u32) = (0, 11, 2);

fn manifest() -> toml::Table {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
    fs::read_to_string(path)
        .expect("read Cargo.toml")
        .parse()
        .expect("parse Cargo.toml")
}

fn rpm(m: &toml::Table, key: &str) -> Option<toml::Table> {
    m.get("package")?
        .get("metadata")?
        .get("generate-rpm")?
        .get(key)?
        .as_table()
        .cloned()
}

fn version(text: &str) -> (u32, u32, u32) {
    let digits: String = text
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let mut parts = digits.split('.').map(|p| p.parse::<u32>().expect("number"));
    (
        parts.next().expect("major"),
        parts.next().expect("minor"),
        parts.next().expect("patch"),
    )
}

#[test]
fn rpm_requires_the_settings_module_from_the_minimum() {
    let requires = rpm(&manifest(), "requires").expect("[generate-rpm.requires]");
    let spec = requires
        .get(MODULE)
        .and_then(|v| v.as_str())
        .unwrap_or_else(|| panic!("rpm requires lacks `{MODULE}`"));
    assert!(
        spec.trim_start().starts_with(">="),
        "a minimum, got `{spec}`"
    );
    assert!(version(spec) >= MINIMUM, "minimum below 0.11.2: `{spec}`");
}

#[test]
fn rpm_does_not_only_recommend_the_settings_module() {
    let recommends = rpm(&manifest(), "recommends");
    assert!(
        recommends.is_none_or(|t| !t.contains_key(MODULE) && !t.contains_key("fs-module-setting")),
        "the settings module is required, not recommended"
    );
}

#[test]
fn deb_recommends_the_same_name_and_minimum_and_does_not_depend_on_it_yet() {
    let m = manifest();
    let deb = &m["package"]["metadata"]["deb"];
    let depends = deb.get("depends").and_then(|v| v.as_str()).unwrap_or("");
    assert!(
        !depends.contains(MODULE),
        "the deb channel has no module packages: a `depends` makes the deb uninstallable: {depends}"
    );
    let recommends = deb
        .get("recommends")
        .and_then(|v| v.as_str())
        .expect("deb `recommends`");
    let entry = recommends
        .split(',')
        .map(str::trim)
        .find(|e| e.starts_with(MODULE))
        .unwrap_or_else(|| panic!("deb recommends lacks `{MODULE}`: {recommends}"));
    assert!(entry.contains(">="), "a minimum, got `{entry}`");
    assert!(version(entry) >= MINIMUM, "minimum below 0.11.2: `{entry}`");
}

#[test]
fn deb_breaks_a_settings_module_below_the_minimum() {
    let m = manifest();
    let breaks = m["package"]["metadata"]["deb"]
        .get("breaks")
        .and_then(|v| v.as_str())
        .expect("deb `breaks`");
    let entry = breaks
        .split(',')
        .map(str::trim)
        .find(|e| e.starts_with(MODULE))
        .unwrap_or_else(|| panic!("deb breaks lacks `{MODULE}`: {breaks}"));
    assert!(entry.contains("<<"), "an upper bound (<<), got `{entry}`");
    assert_eq!(
        version(entry),
        MINIMUM,
        "breaks below the minimum: `{entry}`"
    );
}
