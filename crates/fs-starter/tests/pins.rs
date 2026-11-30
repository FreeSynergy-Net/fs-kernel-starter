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
            found.push(source);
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
        ("fs-types", "REV:722d3ce0156711d40cb278f2e835e865d9448290"),
        (
            "fs-conformance",
            "REV:722d3ce0156711d40cb278f2e835e865d9448290",
        ),
        (
            "fs-interfaces",
            "REV:4d2e804faf125f67d2c6738c5c208971dab04556",
        ),
        ("fs-objects", "REV:e38093f1ec61b7c9faaa6f6046f65addb11dcf46"),
        (
            "fs-settings-rpc",
            "REV:55f100f5e924afc61baec8dc1e1b9b8250bf48f5",
        ),
        (
            "fs-settings",
            "REV:465134bb1fb90907d875d64a4c826f20cfe10128",
        ),
        (
            "fs-components-commands",
            "REV:465134bb1fb90907d875d64a4c826f20cfe10128",
        ),
        ("fs-rpc", "REV:55f100f5e924afc61baec8dc1e1b9b8250bf48f5"),
        (
            "fs-components-kanban",
            "REV:465134bb1fb90907d875d64a4c826f20cfe10128",
        ),
        (
            "fs-trusted-path",
            "REV:55f100f5e924afc61baec8dc1e1b9b8250bf48f5",
        ),
        (
            "fs-forms-run",
            "REV:66f7bc10898868af8f6d953035135ad7df114bff",
        ),
        (
            "fs-forms-bind",
            "REV:66f7bc10898868af8f6d953035135ad7df114bff",
        ),
        (
            "fs-forms-testdata",
            "REV:66f7bc10898868af8f6d953035135ad7df114bff",
        ),
        (
            "fs-forms-layout",
            "REV:66f7bc10898868af8f6d953035135ad7df114bff",
        ),
        (
            "fs-forms-exchange",
            "REV:66f7bc10898868af8f6d953035135ad7df114bff",
        ),
        (
            "fs-components",
            "REV:465134bb1fb90907d875d64a4c826f20cfe10128",
        ),
        ("fs-module", "REV:4d2e804faf125f67d2c6738c5c208971dab04556"),
        (
            "fs-modules-planning",
            "REV:cfac3888eb02402e5b0f5b106ba4328af42bff62",
        ),
        (
            "fs-tasks-core",
            "REV:cfac3888eb02402e5b0f5b106ba4328af42bff62",
        ),
        ("fs-person", "REV:8d7a034159ee10cdc1463d0cd66b17236a2cb993"),
    ] {
        let source = source_of(name);
        let want = match tag.strip_prefix("REV:") {
            Some(sha) => format!("?rev={sha}#{sha}"),
            None => format!("?tag={tag}#"),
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
    assert!(source_of("fs-rpc").contains("github.com/FreeSynergy-Net/fs-rpc?rev="));
}
