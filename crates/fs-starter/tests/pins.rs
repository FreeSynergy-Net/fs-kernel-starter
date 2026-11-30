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
            "REV:ec5a384d66d9ceb68ef13b7071e3a7010fa45e47",
        ),
        (
            "fs-settings",
            "REV:1e20720cf1967e0c52602019fe00af000290c2f4",
        ),
        (
            "fs-components-commands",
            "REV:1e20720cf1967e0c52602019fe00af000290c2f4",
        ),
        ("fs-rpc", "REV:ec5a384d66d9ceb68ef13b7071e3a7010fa45e47"),
        (
            "fs-components-kanban",
            "REV:1e20720cf1967e0c52602019fe00af000290c2f4",
        ),
        (
            "fs-trusted-path",
            "REV:ec5a384d66d9ceb68ef13b7071e3a7010fa45e47",
        ),
        (
            "fs-forms-run",
            "REV:92aeb819f6a5041041eb72f68c3ad46ea5fb5074",
        ),
        (
            "fs-forms-bind",
            "REV:92aeb819f6a5041041eb72f68c3ad46ea5fb5074",
        ),
        (
            "fs-forms-testdata",
            "REV:92aeb819f6a5041041eb72f68c3ad46ea5fb5074",
        ),
        (
            "fs-forms-layout",
            "REV:92aeb819f6a5041041eb72f68c3ad46ea5fb5074",
        ),
        (
            "fs-forms-exchange",
            "REV:92aeb819f6a5041041eb72f68c3ad46ea5fb5074",
        ),
        (
            "fs-components",
            "REV:1e20720cf1967e0c52602019fe00af000290c2f4",
        ),
        ("fs-module", "REV:f75c6e38ba0ae4e0877c20acded0c87c4d766c0b"),
        (
            "fs-modules-planning",
            "REV:d0ca78b03a32afa22bb5e147a278529dd4f37f6c",
        ),
        (
            "fs-tasks-core",
            "REV:d0ca78b03a32afa22bb5e147a278529dd4f37f6c",
        ),
        ("fs-person", "REV:15d081c7a9a072ae837ae5d58575419904d3454c"),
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
