//! Pattern: Specification by example - the pin table follows the lock: the served crates are registry versions, forms and components are git by tag
//! (they are not in the registry), the `[patch]` of the workspace is exactly the four component names. No dev state: this is the release layout.
//! The pins of the lifted libraries, read from `Cargo.lock` (K4b, mutant P4: `fs-conformance` back on a `rev` has no `fs-types` of its own and so
//! keeps "one source" green; only the exact tag shows it).

/// The `source` line of the package `name` in the workspace lock (there must be exactly one, no exceptions).
fn source_of(name: &str) -> String {
    let mut found = sources_of(name);
    assert_eq!(
        found.len(),
        1,
        "{name}: one source in the lock, found {found:?}"
    );
    found.remove(0)
}

/// All `source@version` entries of the package `name` in the workspace lock.
fn sources_of(name: &str) -> Vec<String> {
    let lock = include_str!("../../../Cargo.lock");
    let mut found = Vec::new();
    for block in lock.split("[[package]]") {
        if block
            .lines()
            .any(|l| l.trim() == format!("name = \"{name}\""))
        {
            let source = block
                .lines()
                .find_map(|l| l.strip_prefix("source = "))
                .unwrap_or("")
                .trim_matches('"')
                .to_owned();
            let version = block
                .lines()
                .find_map(|l| l.strip_prefix("version = "))
                .unwrap_or("")
                .trim_matches('"');
            found.push(format!("{source}@{version}"));
        }
    }
    found
}

const ROOT: &str = include_str!("../../../Cargo.toml");
const REG: &str = "registry+https://github.com/FreeSynergy-Net/fs-crates@";
const COMPONENTS: &str = "git+https://github.com/FreeSynergy-Net/fs-kernel-components?tag=v0.16.1#2b09b6a0eaaab56351f5b19269cc2267c8043c1e@0.16.1";
const FORMS: &str = "git+https://github.com/FreeSynergy-Net/fs-kernel-forms?tag=v0.22.4#06194b48cb0ff09f993b39f7dced9f229a31f723@0.22.4";
const SETTING_GIT: &str = "git+https://github.com/FreeSynergy-Net/fs-module-setting?tag=v0.12.0#7a99378e7b05464d01ee7e3f200b7e5cb64aa8e0@0.12.0";

/// Each lifted library is its registry version, or its tag at exactly the commit of that tag (forms and components: not served by the registry).
/// The lock holds exactly the listed copies of each name, no other source.
#[test]
fn the_lifted_libraries_are_pinned_by_their_versions_or_tags() {
    let reg = |v: &str| format!("{REG}{v}");
    let table: Vec<(&str, Vec<String>)> = vec![
        ("fs-types", vec![reg("0.2.5")]),
        ("fs-kernel-types-conformance", vec![reg("0.2.5")]),
        ("fs-kernel-interfaces", vec![reg("0.8.6")]),
        ("fs-kernel-module", vec![reg("0.8.6")]),
        ("fs-objects", vec![reg("0.5.1")]),
        ("fs-rpc", vec![reg("0.14.4")]),
        ("fs-kernel-trusted-path", vec![reg("0.14.7")]),
        ("fs-kernel-service-kit", vec![reg("0.14.4")]),
        ("fs-person", vec![reg("0.8.0")]),
        ("fs-person-service", vec![reg("0.8.0")]),
        // `fs-setting-service` is not served (it reads catalog/ outside its crate): the dev-dependency of the scaffold test is the tag v0.12.0, and
        // its sibling crates come with it from the same tag (a second copy of `fs-settings-rpc` next to the registry one, dev-only).
        ("fs-setting", vec![SETTING_GIT.to_owned()]),
        ("fs-setting-service", vec![SETTING_GIT.to_owned()]),
        (
            "fs-settings-rpc",
            vec![reg("0.12.0"), SETTING_GIT.to_owned()],
        ),
        ("fs-forms-run", vec![FORMS.to_owned()]),
        ("fs-forms-bind", vec![FORMS.to_owned()]),
        ("fs-forms-testdata", vec![FORMS.to_owned()]),
        ("fs-forms-layout", vec![FORMS.to_owned()]),
        ("fs-forms-exchange", vec![FORMS.to_owned()]),
        ("fs-components", vec![COMPONENTS.to_owned()]),
        ("fs-components-commands", vec![COMPONENTS.to_owned()]),
        ("fs-components-words", vec![COMPONENTS.to_owned()]),
        ("fs-components-mf2", vec![COMPONENTS.to_owned()]),
        ("fs-settings", vec![COMPONENTS.to_owned()]),
    ];
    for (name, want) in table {
        let mut got = sources_of(name);
        let mut want = want;
        got.sort();
        want.sort();
        assert_eq!(got, want, "{name}: the copies in the lock");
    }
}

/// `fs-kernel-types-conformance` and `fs-types` both come from the registry of our crates (versions are pinned exactly in the test above).
#[test]
fn the_conformance_and_the_types_come_from_the_registry() {
    assert!(source_of("fs-kernel-types-conformance").starts_with(REG));
    assert!(source_of("fs-types").starts_with(REG));
}

/// The `[patch]` of the workspace: ONE section (our registry source), exactly the four component names, each on the components tag v0.16.1
/// (the git crates of forms and components ask for them by path; without the block the graph holds two copies with unequal types).
#[test]
fn the_only_patch_is_the_four_component_names_on_the_components_tag() {
    let sections: Vec<&str> = ROOT
        .lines()
        .filter(|l| l.starts_with("[patch") || l.starts_with("[replace"))
        .collect();
    assert_eq!(
        sections,
        ["[patch.\"https://github.com/FreeSynergy-Net/fs-crates\"]"]
    );
    let lines: Vec<&str> = ROOT
        .split(sections[0])
        .nth(1)
        .expect("the patch section")
        .lines()
        .take_while(|l| !l.starts_with('['))
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .collect();
    let want = [
        "fs-settings",
        "fs-components-words",
        "fs-components-mf2",
        "fs-components-commands",
    ]
    .map(|name| {
        format!("{name} = {{ git = \"https://github.com/FreeSynergy-Net/fs-kernel-components\", tag = \"v0.16.1\" }}")
    });
    assert_eq!(lines, want);
}
