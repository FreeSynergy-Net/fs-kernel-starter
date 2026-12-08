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
        ("fs-types", "REG:0.1.7"),
        ("fs-conformance", "REG:0.1.0"),
        ("fs-interfaces", "REG:0.6.1"),
        ("fs-objects", "REV:503c139c6affded5c2d363557942555a49f854a0"),
        (
            "fs-settings-rpc",
            "REV:1fdc2a74ac044467c24069822afbcd3dbe084787",
        ),
        (
            "fs-settings",
            "REV:3feceefd36f77dd1499b3e33809955f83106e879",
        ),
        (
            "fs-components-commands",
            "REV:3feceefd36f77dd1499b3e33809955f83106e879",
        ),
        ("fs-rpc", "REV:2fa2b10f6ddf747c933d8f791c198b8e0c89540f"),
        (
            "fs-components-kanban",
            "REV:3feceefd36f77dd1499b3e33809955f83106e879",
        ),
        (
            "fs-trusted-path",
            "REV:2fa2b10f6ddf747c933d8f791c198b8e0c89540f",
        ),
        (
            "fs-forms-run",
            "REV:31f887f4d5dae4710ef4a44f89ca200242c8d158",
        ),
        (
            "fs-forms-bind",
            "REV:31f887f4d5dae4710ef4a44f89ca200242c8d158",
        ),
        (
            "fs-forms-testdata",
            "REV:31f887f4d5dae4710ef4a44f89ca200242c8d158",
        ),
        (
            "fs-forms-layout",
            "REV:31f887f4d5dae4710ef4a44f89ca200242c8d158",
        ),
        (
            "fs-forms-exchange",
            "REV:31f887f4d5dae4710ef4a44f89ca200242c8d158",
        ),
        (
            "fs-components",
            "REV:3feceefd36f77dd1499b3e33809955f83106e879",
        ),
        ("fs-module", "REG:0.6.1"),
        (
            "fs-modules-planning",
            "REV:d863b8b32ca19ea4249a651b4c07407c5a03c734",
        ),
        (
            "fs-tasks-core",
            "REV:d863b8b32ca19ea4249a651b4c07407c5a03c734",
        ),
        ("fs-person", "REG:0.5.0"),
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
    assert!(source_of("fs-rpc").contains("?rev=2fa2b10f6ddf747c933d8f791c198b8e0c89540f#"));
}

/// The `[patch]` of the workspace: exactly these registry names on exactly these commits. DEV-ONLY on this branch (rpc, planning); at
/// landing only the transition lines stay (fs-settings, -words, -mf2, on the tag of fs-components).
#[test]
fn the_registry_patch_names_exactly_these_crates_on_these_commits() {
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
    let at = |repo: &str, rev: &str, names: &[&str]| -> Vec<String> {
        names
            .iter()
            .map(|n| format!("{n} = {{ git = \"https://github.com/FreeSynergy-Net/{repo}\", rev = \"{rev}\" }}"))
            .collect()
    };
    let want = [
        at(
            "fs-kernel-rpc",
            "2fa2b10f6ddf747c933d8f791c198b8e0c89540f",
            &[
                "fs-rpc",
                "fs-trusted-path",
                "fs-kernel-service-kit",
            ],
        ),
        at(
            "fs-modules-planning",
            "d863b8b32ca19ea4249a651b4c07407c5a03c734",
            &["fs-modules-planning", "fs-tasks-core"],
        ),
        // SN-11: the settings module is a local head (not on origin yet), the others are heads of the settings chain
        ["fs-settings-rpc", "fs-setting-service"]
            .iter()
            .map(|n| format!("{n} = {{ git = \"file:///srv/FreeSynergy/.scratch/c3/sm-r/repo\", rev = \"1fdc2a74ac044467c24069822afbcd3dbe084787\" }}"))
            .collect(),
        at(
            "fs-kernel-interfaces",
            "2a8aeab2f0bc730ed54f762c6f96f72fccaa2abb",
            &["fs-kernel-decision", "fs-kernel-registry"],
        ),
        at(
            "fs-kernel-objects",
            "503c139c6affded5c2d363557942555a49f854a0",
            &["fs-objects"],
        ),
        at(
            "fs-kernel-components",
            "3feceefd36f77dd1499b3e33809955f83106e879",
            &["fs-settings", "fs-components-words", "fs-components-mf2"],
        ),
    ]
    .concat();
    assert_eq!(lines, want.iter().map(String::as_str).collect::<Vec<_>>());
}
