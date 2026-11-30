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
            "REV:a249f1748c2be9cf9b7d736852c8d0c0ffc62029",
        ),
        ("fs-objects", "REV:e38093f1ec61b7c9faaa6f6046f65addb11dcf46"),
        (
            "fs-settings-rpc",
            "REV:e57e6071c5f7b7b7644e63c080f1a31c86ebaf92",
        ),
        (
            "fs-settings",
            "REV:b760029fece346f6b10e1191c17665b519eee66b",
        ),
        (
            "fs-components-commands",
            "REV:b760029fece346f6b10e1191c17665b519eee66b",
        ),
        ("fs-rpc", "REV:e57e6071c5f7b7b7644e63c080f1a31c86ebaf92"),
        (
            "fs-components-kanban",
            "REV:b760029fece346f6b10e1191c17665b519eee66b",
        ),
        (
            "fs-trusted-path",
            "REV:e57e6071c5f7b7b7644e63c080f1a31c86ebaf92",
        ),
        (
            "fs-forms-run",
            "REV:8e69b2bc23dea4d498941dadb4c73c08754a1dfc",
        ),
        (
            "fs-forms-bind",
            "REV:8e69b2bc23dea4d498941dadb4c73c08754a1dfc",
        ),
        (
            "fs-forms-testdata",
            "REV:8e69b2bc23dea4d498941dadb4c73c08754a1dfc",
        ),
        (
            "fs-forms-layout",
            "REV:8e69b2bc23dea4d498941dadb4c73c08754a1dfc",
        ),
        (
            "fs-forms-exchange",
            "REV:8e69b2bc23dea4d498941dadb4c73c08754a1dfc",
        ),
        (
            "fs-components",
            "REV:b760029fece346f6b10e1191c17665b519eee66b",
        ),
        ("fs-module", "REV:a249f1748c2be9cf9b7d736852c8d0c0ffc62029"),
        (
            "fs-modules-planning",
            "REV:83d641079f52031d286cf7db9d80ab24c9f74103",
        ),
        (
            "fs-tasks-core",
            "REV:83d641079f52031d286cf7db9d80ab24c9f74103",
        ),
        ("fs-person", "REV:33d2a38a694d0e597c261181603809c301ab13e6"),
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
