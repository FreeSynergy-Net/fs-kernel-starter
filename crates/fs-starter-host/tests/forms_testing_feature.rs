//! Proves: no manifest of this workspace switches on the feature `testing` of the forms crates. That feature holds `press_confirm`,
//! the one way to confirm a module form without the person; it must never reach a program (also not as a dev-dependency here: the
//! tests of this repo use their own fake owner).
//!
//! Pattern: Guard test (reads the manifests as text; a new line that names the feature is red).

const MANIFESTS: [(&str, &str); 3] = [
    ("Cargo.toml", include_str!("../../../Cargo.toml")),
    ("fs-starter", include_str!("../../fs-starter/Cargo.toml")),
    ("fs-starter-host", include_str!("../Cargo.toml")),
];

#[test]
fn no_manifest_enables_the_testing_feature_of_a_forms_crate() {
    for (name, text) in MANIFESTS {
        for line in text.lines().filter(|l| !l.trim_start().starts_with('#')) {
            let forms = line.contains("fs-forms-") || line.contains("fs-kernel-forms");
            assert!(
                !(forms && line.contains("testing")),
                "{name}: the feature `testing` of a forms crate is on: {line}"
            );
        }
    }
}
