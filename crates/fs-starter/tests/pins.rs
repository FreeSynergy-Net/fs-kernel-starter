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
        ("fs-types", "REG:0.1.0"),
        ("fs-conformance", "REG:0.1.0"),
        ("fs-interfaces", "REG:0.5.0"),
        ("fs-objects", "REG:0.1.0"),
        ("fs-settings-rpc", "REG:0.3.0"),
        (
            "fs-settings",
            "REV:85804e43c9d3c457af38c8a8fc448b0012bd3547",
        ),
        (
            "fs-components-commands",
            "REV:85804e43c9d3c457af38c8a8fc448b0012bd3547",
        ),
        ("fs-rpc", "REG:0.3.0"),
        (
            "fs-components-kanban",
            "REV:85804e43c9d3c457af38c8a8fc448b0012bd3547",
        ),
        ("fs-trusted-path", "REG:0.3.0"),
        (
            "fs-forms-run",
            "REV:704a872bc08ad4747bc2fbfca5958abb5b93fef9",
        ),
        (
            "fs-forms-bind",
            "REV:704a872bc08ad4747bc2fbfca5958abb5b93fef9",
        ),
        (
            "fs-forms-testdata",
            "REV:704a872bc08ad4747bc2fbfca5958abb5b93fef9",
        ),
        (
            "fs-forms-layout",
            "REV:704a872bc08ad4747bc2fbfca5958abb5b93fef9",
        ),
        (
            "fs-forms-exchange",
            "REV:704a872bc08ad4747bc2fbfca5958abb5b93fef9",
        ),
        (
            "fs-components",
            "REV:85804e43c9d3c457af38c8a8fc448b0012bd3547",
        ),
        ("fs-module", "REG:0.5.0"),
        (
            "fs-modules-planning",
            "REV:646abe7feebe6457dca9939a8aec0ce5f878e2ab",
        ),
        (
            "fs-tasks-core",
            "REV:646abe7feebe6457dca9939a8aec0ce5f878e2ab",
        ),
        ("fs-person", "REG:0.2.0"),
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

/// `fs-conformance` lives in the repo fs-types: the same commit as `fs-types` (one source, and the right one).
#[test]
fn the_conformance_is_the_commit_of_fs_types() {
    assert_eq!(source_of("fs-conformance"), source_of("fs-types"));
}

/// `fs-rpc` and `fs-trusted-path` are two crates of one repository: the same repository URL and the same commit (one source each).
#[test]
fn the_rpc_and_the_trusted_path_come_from_one_repository_at_one_commit() {
    assert_eq!(source_of("fs-rpc"), source_of("fs-trusted-path"));
    assert!(source_of("fs-rpc").contains("registry+https://github.com/FreeSynergy-Net/fs-crates@"));
}
