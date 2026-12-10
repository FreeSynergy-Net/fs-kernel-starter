//! The pins of the lifted libraries, read from `Cargo.lock` (K4b, mutant P4: `fs-conformance` back on the `rev` of fs-types main 339aa24
//! has no `fs-types` of its own and so keeps "one source" green; only the exact tag shows it).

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

/// Each lifted library is its registry version, or its tag at exactly the commit of that tag (fs-forms, fs-components: not in the registry yet).
/// The settings module: its two shared crates from the registry, the test-only service (not in the registry) at its tag.
#[test]
fn the_lifted_libraries_are_pinned_by_their_versions_or_tags() {
    const FORMS: &str = "TAG:v0.7.0#e01cc996c314192145cdfb80c7ead15e7f763729";
    const COMPONENTS: &str = "TAG:v0.7.0#a84f7493d89f93b735158458a06b0fb596805255";
    const SERVICE: &str = "TAG:v0.8.0#50d17d751031b1d5630bc86b748e9291c5ff02f7";
    for (name, pin) in [
        ("fs-types", "REG:0.1.7"),
        ("fs-conformance", "REG:0.1.0"),
        ("fs-interfaces", "REG:0.6.13"),
        ("fs-module", "REG:0.6.13"),
        ("fs-objects", "REG:0.2.1"),
        ("fs-rpc", "REG:0.6.5"),
        ("fs-trusted-path", "REG:0.6.5"),
        ("fs-kernel-service-kit", "REG:0.6.2"),
        ("fs-modules-planning", "REG:0.6.0"),
        ("fs-tasks-core", "REG:0.6.0"),
        ("fs-person", "REG:0.5.0"),
        ("fs-setting", "REG:0.8.0"),
        ("fs-settings-rpc", "REG:0.8.0"),
        ("fs-setting-service", SERVICE),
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
        // fs-person: the registry crate (0.5.0) plus the test-only person service's own copy (git, dev-dependency, below).
        let source = if name == "fs-person" {
            sources_of(name)
                .into_iter()
                .find(|s| s.starts_with("registry+"))
                .unwrap_or_default()
        } else {
            source_of(name)
        };
        // `REG:<version>`: the registry of our crates at exactly this version; `TAG:<tag>#<commit>`: the tag at that commit.
        let want = match pin.split_once(':') {
            Some(("REG", v)) => {
                format!("registry+https://github.com/FreeSynergy-Net/fs-crates@{v}")
            }
            Some(("TAG", tag)) => format!("?tag={tag}@"),
            _ => panic!("{name}: {pin} is neither REG nor TAG"),
        };
        assert!(source.contains(&want), "{name}: {source} is not {pin}");
    }
}

/// The only second copy in the lock: the person service (git, test-only dev-dependency of the host) with its own `fs-person` 0.6.0.
#[test]
fn the_person_service_brings_its_own_person_crate_for_tests_only() {
    let all = sources_of("fs-person");
    assert_eq!(
        all.len(),
        2,
        "fs-person: registry and the service copy, found {all:?}"
    );
    assert!(all.iter().any(|s| {
        s.contains("fs-module-person?rev=9c79e852#9c79e85260389c9b187a27bc6b073273db11a023@0.6.0")
    }));
}

/// `fs-conformance` and `fs-types` both come from the registry of our crates (versions are pinned exactly in the test above; conformance 0.1.0 is the newest and needs `fs-types ^0.1`).
#[test]
fn the_conformance_and_the_types_come_from_the_registry() {
    let registry = "registry+https://github.com/FreeSynergy-Net/fs-crates@";
    assert!(source_of("fs-conformance").starts_with(registry));
    assert!(source_of("fs-types").starts_with(registry));
}

/// The `[patch]` of the workspace: two sections; the transition lines (fs-settings, -words, -mf2) on the tag of fs-components, and the two
/// siblings the test-only settings service names by path, sent to the registry (it ends when fs-setting-service is in the registry).
#[test]
fn the_only_patches_are_the_transition_and_the_siblings_of_the_settings_service() {
    let manifest = include_str!("../../../Cargo.toml");
    let sections: Vec<&str> = manifest
        .lines()
        .filter(|l| l.starts_with("[patch") || l.starts_with("[replace"))
        .collect();
    assert_eq!(
        sections,
        [
            "[patch.\"https://github.com/FreeSynergy-Net/fs-crates\"]",
            "[patch.\"https://github.com/FreeSynergy-Net/fs-module-setting\"]"
        ]
    );
    let lines = |section: &str| -> Vec<&str> {
        manifest
            .split(section)
            .nth(1)
            .expect("the patch section")
            .lines()
            .take_while(|l| !l.starts_with('['))
            .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
            .collect()
    };
    let transition = ["fs-settings", "fs-components-words", "fs-components-mf2"].map(|name| {
        format!("{name} = {{ git = \"https://github.com/FreeSynergy-Net/fs-components\", tag = \"v0.7.0\" }}")
    });
    assert_eq!(lines(sections[0]), transition);
    let siblings = ["fs-setting", "fs-settings-rpc"]
        .map(|name| format!("{name} = {{ version = \"0.8.0\", registry = \"freesynergy\" }}"));
    assert_eq!(lines(sections[1]), siblings);
}
