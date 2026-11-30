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
        ("fs-types", "REV:cf1b18d76ea6271cc54f5c0bb6f0520806df27cb"),
        (
            "fs-conformance",
            "REV:cf1b18d76ea6271cc54f5c0bb6f0520806df27cb",
        ),
        (
            "fs-interfaces",
            "REV:f75c6e38ba0ae4e0877c20acded0c87c4d766c0b",
        ),
        ("fs-objects", "REV:c566bf1d0376d8e10f59ca11cf8789dc46a07e03"),
        (
            "fs-settings-rpc",
            "REV:6a7964faa66f8c79678f3bc2a5c969106fb33d7b",
        ),
        (
            "fs-settings",
            "REV:ca9e0b20cf2dcd766ac46636017f836394ef678b",
        ),
        (
            "fs-components-commands",
            "REV:ca9e0b20cf2dcd766ac46636017f836394ef678b",
        ),
        ("fs-rpc", "REV:6a7964faa66f8c79678f3bc2a5c969106fb33d7b"),
        (
            "fs-components-kanban",
            "REV:ca9e0b20cf2dcd766ac46636017f836394ef678b",
        ),
        (
            "fs-trusted-path",
            "REV:6a7964faa66f8c79678f3bc2a5c969106fb33d7b",
        ),
        (
            "fs-forms-run",
            "REV:508056160e0a73ac835785c88a752d60fc138bfa",
        ),
        (
            "fs-forms-bind",
            "REV:508056160e0a73ac835785c88a752d60fc138bfa",
        ),
        (
            "fs-forms-testdata",
            "REV:508056160e0a73ac835785c88a752d60fc138bfa",
        ),
        (
            "fs-forms-layout",
            "REV:508056160e0a73ac835785c88a752d60fc138bfa",
        ),
        (
            "fs-forms-exchange",
            "REV:508056160e0a73ac835785c88a752d60fc138bfa",
        ),
        (
            "fs-components",
            "REV:ca9e0b20cf2dcd766ac46636017f836394ef678b",
        ),
        ("fs-module", "REV:f75c6e38ba0ae4e0877c20acded0c87c4d766c0b"),
        (
            "fs-modules-planning",
            "REV:28189344b0515d35ca3ccdd19448a175ac59ce8d",
        ),
        (
            "fs-tasks-core",
            "REV:28189344b0515d35ca3ccdd19448a175ac59ce8d",
        ),
        ("fs-person", "REV:a4a1db0eff2208528df5bfdd0318f757ee5ba4c9"),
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
