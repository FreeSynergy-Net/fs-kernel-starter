//! The pins of the lifted libraries, read from `Cargo.lock` (K4b, mutant P4: `fs-conformance` back on the `rev` of fs-types main 339aa24
//! has no `fs-types` of its own and so keeps "one source" green; only the exact tag shows it).

/// The doubles that are KNOWN and wait for a follow-up commit of their owner: fs-settings and its fs-components-words at fs-components
/// 0c784b56, pulled only by fs-settings-rpc of fs-rpc b07ef0dd (owner: fs-rpc, one pin wave to fs-components b2ab7e03; the starter itself
/// uses 0c784b56 for `fs-settings` until then, so the settings types of `open_setting` are one type).
/// A line here is allowed only with the reason and the owner that has to move; the test below fails when it is no longer needed.
const KNOWN_OLD: [(&str, &str); 2] = [
    (
        "fs-settings",
        "?rev=0c784b560ba033f8e04c70c0930793cdbf80c237",
    ),
    (
        "fs-components-words",
        "?rev=0c784b560ba033f8e04c70c0930793cdbf80c237",
    ),
];

/// The `source` line of the package `name` in the workspace lock (there must be exactly one, apart from the `KNOWN_OLD` doubles).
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
    let old: Vec<&str> = KNOWN_OLD
        .iter()
        .filter(|(n, _)| *n == name)
        .map(|(_, s)| *s)
        .collect();
    found.retain(|s| !old.iter().any(|o| s.contains(o)));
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
            "REV:1eb7daae7a1edb9e3f70fba7267d91cf8955a34f",
        ),
        ("fs-objects", "REV:e38093f1ec61b7c9faaa6f6046f65addb11dcf46"),
        (
            "fs-settings-rpc",
            "REV:b07ef0ddfa9b3773fdf64795a52d70cc06349158",
        ),
        (
            "fs-settings",
            "REV:b2ab7e03d0e42a54fa085e5f66fe66bdc01276ed",
        ),
        (
            "fs-components-commands",
            "REV:b2ab7e03d0e42a54fa085e5f66fe66bdc01276ed",
        ),
        ("fs-rpc", "REV:b07ef0ddfa9b3773fdf64795a52d70cc06349158"),
        (
            "fs-components-kanban",
            "REV:b2ab7e03d0e42a54fa085e5f66fe66bdc01276ed",
        ),
        (
            "fs-trusted-path",
            "REV:b07ef0ddfa9b3773fdf64795a52d70cc06349158",
        ),
        (
            "fs-forms-run",
            "REV:853cbe4562b3f04220913b8bb908c2b32c5bb4d9",
        ),
        (
            "fs-forms-bind",
            "REV:853cbe4562b3f04220913b8bb908c2b32c5bb4d9",
        ),
        (
            "fs-forms-testdata",
            "REV:853cbe4562b3f04220913b8bb908c2b32c5bb4d9",
        ),
        (
            "fs-forms-layout",
            "REV:853cbe4562b3f04220913b8bb908c2b32c5bb4d9",
        ),
        (
            "fs-forms-exchange",
            "REV:853cbe4562b3f04220913b8bb908c2b32c5bb4d9",
        ),
        (
            "fs-components",
            "REV:b2ab7e03d0e42a54fa085e5f66fe66bdc01276ed",
        ),
        ("fs-module", "REV:1eb7daae7a1edb9e3f70fba7267d91cf8955a34f"),
        (
            "fs-modules-planning",
            "REV:dd737a710faa5133c96afe3aa6beac05fae7f710",
        ),
        (
            "fs-tasks-core",
            "REV:dd737a710faa5133c96afe3aa6beac05fae7f710",
        ),
        ("fs-person", "REV:6056a999a6a56a33ca908d61172b2f4df4fa7c50"),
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

/// A `KNOWN_OLD` line that the lock no longer has is removed (the double is gone: the one-source rule is strict again).
#[test]
fn every_known_old_double_is_still_in_the_lock() {
    let lock = include_str!("../../../Cargo.lock");
    for (name, source) in KNOWN_OLD {
        let has = lock.split("[[package]]").any(|b| {
            b.lines().any(|l| l.trim() == format!("name = \"{name}\"")) && b.contains(source)
        });
        assert!(
            has,
            "{name} {source} is gone from the lock: delete the line of KNOWN_OLD"
        );
    }
}
