//! The pins of the lifted libraries, read from `Cargo.lock` (K4b, mutant P4: `fs-conformance` back on the `rev` of fs-types main 339aa24
//! has no `fs-types` of its own and so keeps "one source" green; only the exact tag shows it).

/// The `source` line of the package `name` in the workspace lock (there must be exactly one, no exceptions).
fn source_of(name: &str) -> String {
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
    assert_eq!(
        found.len(),
        1,
        "{name}: one source in the lock, found {found:?}"
    );
    found.remove(0)
}

/// Each lifted library is its registry version, or its tag at exactly the commit of that tag (fs-forms, fs-components: not in the registry yet).
#[test]
fn the_lifted_libraries_are_pinned_by_their_versions_or_tags() {
    const FORMS: &str = "TAG:v0.4.1#b730394d97e50dba09882415537efd8870af9e40";
    const COMPONENTS: &str = "TAG:v0.5.6#519466d1fb778c8fcf2c5bf6d865a5d30cfdafd7";
    for (name, pin) in [
        ("fs-types", "REG:0.1.7"),
        ("fs-conformance", "REG:0.1.0"),
        ("fs-interfaces", "REG:0.6.1"),
        ("fs-module", "REG:0.6.1"),
        ("fs-objects", "REG:0.2.0"),
        ("fs-rpc", "REG:0.6.2"),
        ("fs-trusted-path", "REG:0.6.2"),
        ("fs-settings-rpc", "REG:0.6.2"),
        ("fs-kernel-service-kit", "REG:0.6.2"),
        ("fs-modules-planning", "REG:0.6.0"),
        ("fs-tasks-core", "REG:0.6.0"),
        ("fs-person", "REG:0.5.0"),
        ("fs-forms-run", FORMS),
        ("fs-forms-bind", FORMS),
        ("fs-forms-testdata", FORMS),
        ("fs-forms-layout", FORMS),
        ("fs-forms-exchange", FORMS),
        ("fs-components", COMPONENTS),
        ("fs-components-commands", COMPONENTS),
        ("fs-components-kanban", COMPONENTS),
        ("fs-components-words", COMPONENTS),
        ("fs-components-mf2", COMPONENTS),
        ("fs-settings", COMPONENTS),
    ] {
        let source = source_of(name);
        // `REG:<version>`: the registry of our crates at exactly this version; `TAG:<tag>#<commit>`: the tag at that commit.
        let want = match (pin.strip_prefix("REG:"), pin.strip_prefix("TAG:")) {
            (Some(v), _) => format!("registry+https://github.com/FreeSynergy-Net/fs-crates@{v}"),
            (None, Some(tag)) => format!("?tag={tag}@"),
            (None, None) => panic!("{name}: {pin} is neither REG nor TAG"),
        };
        assert!(source.contains(&want), "{name}: {source} is not {pin}");
    }
}

/// `fs-conformance` and `fs-types` both come from the registry of our crates (versions are pinned exactly in the test above; conformance 0.1.0 is the newest and needs `fs-types ^0.1`).
#[test]
fn the_conformance_and_the_types_come_from_the_registry() {
    let registry = "registry+https://github.com/FreeSynergy-Net/fs-crates@";
    assert!(source_of("fs-conformance").starts_with(registry));
    assert!(source_of("fs-types").starts_with(registry));
}

/// The `[patch]` of the workspace: one section, only the transition lines (fs-settings, -words, -mf2) on the tag of fs-components.
#[test]
fn the_only_patch_is_the_transition_on_the_components_tag() {
    let manifest = include_str!("../../../Cargo.toml");
    let sections: Vec<&str> = manifest
        .lines()
        .filter(|l| l.starts_with("[patch") || l.starts_with("[replace"))
        .collect();
    assert_eq!(
        sections,
        ["[patch.\"https://github.com/FreeSynergy-Net/fs-crates\"]"]
    );
    let lines: Vec<&str> = manifest
        .split(sections[0])
        .nth(1)
        .expect("the patch section of the registry")
        .lines()
        .take_while(|l| !l.starts_with('['))
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .collect();
    let want = ["fs-settings", "fs-components-words", "fs-components-mf2"].map(|n| {
        format!("{n} = {{ git = \"https://github.com/FreeSynergy-Net/fs-components\", tag = \"v0.5.6\" }}")
    });
    assert_eq!(lines, want);
}
