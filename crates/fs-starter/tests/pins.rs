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
            "REV:360cbd94bf4ec4d768e63d555346e86b566bc41d",
        ),
        ("fs-objects", "REV:c566bf1d0376d8e10f59ca11cf8789dc46a07e03"),
        (
            "fs-settings-rpc",
            "REV:92168675fe3a945fe2e37a4ef6aeb3e3084f8f96",
        ),
        (
            "fs-settings",
            "REV:ca9e0b20cf2dcd766ac46636017f836394ef678b",
        ),
        (
            "fs-components-commands",
            "REV:ca9e0b20cf2dcd766ac46636017f836394ef678b",
        ),
        ("fs-rpc", "REV:92168675fe3a945fe2e37a4ef6aeb3e3084f8f96"),
        (
            "fs-components-kanban",
            "REV:ca9e0b20cf2dcd766ac46636017f836394ef678b",
        ),
        (
            "fs-trusted-path",
            "REV:92168675fe3a945fe2e37a4ef6aeb3e3084f8f96",
        ),
        (
            "fs-forms-run",
            "REV:347cd4ccaf60453f6cb226a798ac108c47ef6ae8",
        ),
        (
            "fs-forms-bind",
            "REV:347cd4ccaf60453f6cb226a798ac108c47ef6ae8",
        ),
        (
            "fs-forms-testdata",
            "REV:347cd4ccaf60453f6cb226a798ac108c47ef6ae8",
        ),
        (
            "fs-forms-layout",
            "REV:347cd4ccaf60453f6cb226a798ac108c47ef6ae8",
        ),
        (
            "fs-forms-exchange",
            "REV:347cd4ccaf60453f6cb226a798ac108c47ef6ae8",
        ),
        (
            "fs-components",
            "REV:ca9e0b20cf2dcd766ac46636017f836394ef678b",
        ),
        ("fs-module", "REV:360cbd94bf4ec4d768e63d555346e86b566bc41d"),
        (
            "fs-modules-planning",
            "REV:519b0f3e689e88a8b37095678066a06cfd8bb0cd",
        ),
        (
            "fs-tasks-core",
            "REV:519b0f3e689e88a8b37095678066a06cfd8bb0cd",
        ),
        ("fs-person", "REV:7d251427395255706f9bcf477b4b75c82a012b16"),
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
