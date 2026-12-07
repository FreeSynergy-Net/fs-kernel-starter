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

/// Each lifted library is its tag, or (value "REV:<sha>") the exact commit of a main head not yet tagged (fs-forms, fs-components).
#[test]
fn the_lifted_libraries_are_pinned_by_their_tags_or_commits() {
    for (name, tag) in [
        ("fs-types", "REG:0.1.2"),
        ("fs-conformance", "REG:0.1.0"),
        ("fs-interfaces", "REG:0.5.2"),
        ("fs-objects", "REG:0.1.2"),
        ("fs-settings-rpc", "REG:0.4.0"),
        ("fs-settings", "v0.2.5"),
        ("fs-components-commands", "v0.2.5"),
        ("fs-rpc", "REG:0.4.0"),
        ("fs-components-kanban", "v0.2.5"),
        ("fs-trusted-path", "REG:0.4.0"),
        (
            "fs-forms-run",
            "REV:adf542bc40b548a5c8ae6c91d8181463320d54d9",
        ),
        (
            "fs-forms-bind",
            "REV:adf542bc40b548a5c8ae6c91d8181463320d54d9",
        ),
        (
            "fs-forms-testdata",
            "REV:adf542bc40b548a5c8ae6c91d8181463320d54d9",
        ),
        (
            "fs-forms-layout",
            "REV:adf542bc40b548a5c8ae6c91d8181463320d54d9",
        ),
        (
            "fs-forms-exchange",
            "REV:adf542bc40b548a5c8ae6c91d8181463320d54d9",
        ),
        ("fs-components", "v0.2.5"),
        ("fs-module", "REG:0.5.1"),
        ("fs-modules-planning", "REG:0.3.0"),
        ("fs-tasks-core", "REG:0.3.0"),
        ("fs-person", "REG:0.3.0"),
    ] {
        let source = source_of(name);
        // `REG:<version>`: the registry of our crates at exactly this version; `REV:<sha>`: the exact commit (fs-forms, fs-components: not in the registry yet).
        let want = match (tag.strip_prefix("REG:"), tag.strip_prefix("REV:")) {
            (Some(v), _) => format!("registry+https://github.com/FreeSynergy-Net/fs-crates@{v}"),
            (None, Some(sha)) => format!("?rev={sha}#{sha}"),
            (None, None) => format!("?tag={tag}#"),
        };
        assert!(source.contains(&want), "{name}: {source} is not {tag}");
    }
}

/// `fs-conformance` and `fs-types` both come from the registry of our crates (versions are pinned exactly in the test above; conformance 0.1.0 is the newest and needs `fs-types ^0.1`).
#[test]
fn the_conformance_and_the_types_come_from_the_registry() {
    let registry = "registry+https://github.com/FreeSynergy-Net/fs-crates@";
    assert!(source_of("fs-conformance").starts_with(registry));
    assert!(source_of("fs-types").starts_with(registry));
}

/// `fs-rpc` and `fs-trusted-path` are two crates of one repository: the same repository URL and the same commit (one source each).
#[test]
fn the_rpc_and_the_trusted_path_come_from_one_repository_at_one_commit() {
    assert_eq!(source_of("fs-rpc"), source_of("fs-trusted-path"));
    assert!(source_of("fs-rpc").contains("registry+https://github.com/FreeSynergy-Net/fs-crates@"));
}

/// The transition `[patch]` of the workspace (ends as soon as the core of fs-components is in the registry): exactly these three registry names on exactly the tag `v0.2.5`.
#[test]
fn the_transition_patch_names_exactly_the_three_crates_on_the_tag() {
    let manifest = include_str!("../../../Cargo.toml");
    let section = manifest
        .split("[patch.\"https://github.com/FreeSynergy-Net/fs-crates\"]")
        .nth(1)
        .expect("the patch section of the registry");
    let lines: Vec<&str> = section
        .lines()
        .take_while(|l| !l.starts_with('['))
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .collect();
    let want: Vec<String> = ["fs-settings", "fs-components-words", "fs-components-mf2"]
        .iter()
        .map(|n| format!("{n} = {{ git = \"https://github.com/FreeSynergy-Net/fs-components\", tag = \"v0.2.5\" }}"))
        .collect();
    assert_eq!(lines, want.iter().map(String::as_str).collect::<Vec<_>>());
}
