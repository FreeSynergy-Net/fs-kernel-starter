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
const COMPONENTS: &str = "git+https://github.com/FreeSynergy-Net/fs-kernel-components?tag=v0.11.0#6e505af46a858ee3c57da4b6a9d489b3aa59d6d1@0.11.0";
const FORMS: &str = "git+https://github.com/FreeSynergy-Net/fs-kernel-forms?tag=v0.15.0#9f5ba123b183abae33ff8b432c393418624ed1fa@0.15.0";
const SETTING_GIT: &str = "git+https://github.com/FreeSynergy-Net/fs-module-setting?tag=v0.11.0#33a9e6218492f2ee07088f11574fce0ccce49582@0.11.0";

/// Each lifted library is its registry version, or its tag at exactly the commit of that tag (forms and components: not served by the registry).
/// The lock holds exactly the listed copies of each name, no other source.
#[test]
fn the_lifted_libraries_are_pinned_by_their_versions_or_tags() {
    let reg = |v: &str| format!("{REG}{v}");
    let table: Vec<(&str, Vec<String>)> = vec![
        ("fs-types", vec![reg("0.1.17")]),
        ("fs-conformance", vec![reg("0.1.17")]),
        ("fs-interfaces", vec![reg("0.7.9")]),
        ("fs-module", vec![reg("0.7.8")]),
        ("fs-objects", vec![reg("0.2.1")]),
        ("fs-rpc", vec![reg("0.7.1")]),
        // KNOWN EXCEPTION (card in CHECKLIST.md: person 0.7.3 on trusted-path 0.7): `fs-person-service` v0.7.2 asks for `fs-trusted-path ^0.6.0`,
        // so the lock also holds the registry copy 0.6.7, reached ONLY through the person service (a dev-dependency of the host tests).
        ("fs-trusted-path", vec![reg("0.6.7"), reg("0.7.1")]),
        ("fs-kernel-service-kit", vec![reg("0.7.1")]),
        ("fs-modules-planning", vec![reg("0.7.2")]),
        ("fs-tasks-core", vec![reg("0.7.2")]),
        ("fs-person", vec![reg("0.7.2")]),
        ("fs-person-service", vec![reg("0.7.2")]),
        // `fs-setting-service` is not served (it reads catalog/ outside its crate): the dev-dependency of the scaffold test is the tag v0.11.0, and
        // its sibling crates come with it from the same tag (a second copy of `fs-settings-rpc` next to the registry one, dev-only).
        ("fs-setting", vec![SETTING_GIT.to_owned()]),
        ("fs-setting-service", vec![SETTING_GIT.to_owned()]),
        (
            "fs-settings-rpc",
            vec![reg("0.11.0"), SETTING_GIT.to_owned()],
        ),
        ("fs-forms-run", vec![FORMS.to_owned()]),
        ("fs-forms-bind", vec![FORMS.to_owned()]),
        ("fs-forms-testdata", vec![FORMS.to_owned()]),
        ("fs-forms-layout", vec![FORMS.to_owned()]),
        ("fs-forms-exchange", vec![FORMS.to_owned()]),
        ("fs-components", vec![COMPONENTS.to_owned()]),
        ("fs-components-commands", vec![COMPONENTS.to_owned()]),
        ("fs-components-kanban", vec![COMPONENTS.to_owned()]),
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

/// `fs-conformance` and `fs-types` both come from the registry of our crates (versions are pinned exactly in the test above).
#[test]
fn the_conformance_and_the_types_come_from_the_registry() {
    assert!(source_of("fs-conformance").starts_with(REG));
    assert!(source_of("fs-types").starts_with(REG));
}

/// The `[patch]` of the workspace: ONE section (our registry source), exactly the four component names, each on the components tag v0.11.0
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
        format!("{name} = {{ git = \"https://github.com/FreeSynergy-Net/fs-kernel-components\", tag = \"v0.11.0\" }}")
    });
    assert_eq!(lines, want);
}
