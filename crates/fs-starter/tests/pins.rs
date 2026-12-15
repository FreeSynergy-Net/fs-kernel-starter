//! Pattern: Specification by example - the pin table follows the lock and has two states, chosen by the root manifest: DEV (a `[patch]` block of git
//! revs, the 0.7 line, CLAUDE.md 4b) and RELEASE (no block, registry versions and tags, strict as before; that branch is never weakened).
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

#[path = "pins/dev.rs"]
mod dev;
use dev::{DEV_PATCHES, ROOT, dev_block, dev_entries, dev_rev, git_pin_of, pin_matches};

/// Each lifted library is its registry version, or its tag at exactly the commit of that tag (fs-forms, fs-components: not in the registry yet).
/// The third column is the DEV repo: in the dev state the library is a git pin of that repo (equal to the patch block rev where the block names
/// the repo); `None` stays on the registry in both states. Release state: only the old pins.
#[test]
fn the_lifted_libraries_are_pinned_by_their_versions_or_tags() {
    const FORMS: &str = "TAG:v0.8.2#4f6918b51e94120606f66a42f8f196dbe110793d";
    const COMPONENTS: &str = "TAG:v0.7.1#2bf1e2a840146130519fda9a8b93896a5cf9ddd1";
    const SERVICE: &str = "TAG:v0.8.0#50d17d751031b1d5630bc86b748e9291c5ff02f7";
    let dev = dev_block();
    for (name, pin, dev_repo) in [
        ("fs-types", "REG:0.1.7", None),
        ("fs-conformance", "REG:0.1.0", None),
        ("fs-interfaces", "REG:0.6.18", Some("fs-kernel-interfaces")),
        ("fs-module", "REG:0.6.14", Some("fs-kernel-interfaces")),
        ("fs-objects", "REG:0.2.1", None),
        ("fs-rpc", "REG:0.6.7", Some("fs-kernel-rpc")),
        ("fs-trusted-path", "REG:0.6.7", Some("fs-kernel-rpc")),
        ("fs-kernel-service-kit", "REG:0.6.2", Some("fs-kernel-rpc")),
        (
            "fs-modules-planning",
            "REG:0.6.0",
            Some("fs-module-planning"),
        ),
        ("fs-tasks-core", "REG:0.6.0", Some("fs-module-planning")),
        ("fs-setting", "REG:0.8.0", Some("fs-module-setting")),
        ("fs-settings-rpc", "REG:0.8.0", Some("fs-module-setting")),
        ("fs-setting-service", SERVICE, Some("fs-module-setting")),
        ("fs-forms-run", FORMS, Some("fs-kernel-forms")),
        ("fs-forms-bind", FORMS, Some("fs-kernel-forms")),
        ("fs-forms-testdata", FORMS, Some("fs-kernel-forms")),
        ("fs-forms-layout", FORMS, Some("fs-kernel-forms")),
        ("fs-forms-exchange", FORMS, Some("fs-kernel-forms")),
        ("fs-components", COMPONENTS, Some("fs-kernel-components")),
        (
            "fs-components-commands",
            COMPONENTS,
            Some("fs-kernel-components"),
        ),
        (
            "fs-components-kanban",
            COMPONENTS,
            Some("fs-kernel-components"),
        ),
        (
            "fs-components-words",
            COMPONENTS,
            Some("fs-kernel-components"),
        ),
        (
            "fs-components-mf2",
            COMPONENTS,
            Some("fs-kernel-components"),
        ),
        ("fs-settings", COMPONENTS, Some("fs-kernel-components")),
    ] {
        // KNOWN DEV EXCEPTION (card in CHECKLIST.md: person 0.7.3 on trusted-path 0.7): `fs-person-service` v0.7.2 asks for `fs-trusted-path ^0.6.0`,
        // so the dev lock also holds the registry copy 0.6.7, reached ONLY through the person service (a dev-dependency). The pin itself is still
        // checked exactly: among the copies, exactly one is the patch block pin and every other one is that registry copy. Release state: no exception.
        let source = if dev && name == "fs-trusted-path" {
            let mut all = sources_of(name);
            let reg = "registry+https://github.com/FreeSynergy-Net/fs-crates@0.6.7".to_owned();
            all.retain(|s| *s != reg);
            assert_eq!(
                all.len(),
                1,
                "{name}: one pinned copy besides the known registry 0.6.7: {all:?}"
            );
            all.remove(0)
        } else {
            source_of(name)
        };
        if let (true, Some(repo)) = (dev, dev_repo) {
            // The host manifest pins forms itself (not in the block); every other repo is the block's rev, exactly.
            match dev_rev(repo) {
                Some(rev) => assert!(
                    pin_matches(&source, repo, &rev, None),
                    "{name}: {source} is not the patch block pin"
                ),
                None => {
                    git_pin_of(&source, repo);
                }
            }
            continue;
        }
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

/// Release: the only second copy in the lock is `fs-person` 0.5.0 (the registry copy the other libraries use) and 0.6.1 (the person service, a
/// registry dev-dependency of the host for the e2e tests); both from the registry of our crates. Dev: ONE copy, the patch block's rev.
#[test]
fn the_person_crate_is_in_the_lock_twice_both_from_the_registry() {
    let mut all = sources_of("fs-person");
    all.sort();
    if dev_block() {
        let rev = dev_rev("fs-module-person").expect("the block names fs-module-person");
        assert_eq!(
            all.len(),
            1,
            "fs-person: one copy, the patch block pin: {all:?}"
        );
        assert!(
            pin_matches(&all[0], "fs-module-person", &rev, Some("0.7.2")),
            "fs-person: {} is not the patch block pin at 0.7.2",
            all[0]
        );
        return;
    }
    let reg = "registry+https://github.com/FreeSynergy-Net/fs-crates";
    assert_eq!(
        all,
        vec![format!("{reg}@0.5.0"), format!("{reg}@0.6.1")],
        "fs-person: registry 0.5.0 and the service copy 0.6.1"
    );
}

/// `fs-conformance` and `fs-types` both come from the registry of our crates in both states (versions are pinned exactly in the test above).
#[test]
fn the_conformance_and_the_types_come_from_the_registry() {
    let registry = "registry+https://github.com/FreeSynergy-Net/fs-crates@";
    assert!(source_of("fs-conformance").starts_with(registry));
    assert!(source_of("fs-types").starts_with(registry));
}

/// The `[patch]` of the workspace. Dev: ONE section (our registry source), whose entries are exactly `DEV_PATCHES` (no crate and no repo
/// outside the table, none missing), each a git dependency with a full 40-hex rev. Release (no block): the old rule, two sections: the transition
/// lines (fs-settings, -words, -mf2) on the tag of fs-components, and the two siblings of the settings service sent to the registry.
#[test]
fn the_only_patches_are_the_transition_and_the_siblings_of_the_settings_service() {
    let sections: Vec<&str> = ROOT
        .lines()
        .filter(|l| l.starts_with("[patch") || l.starts_with("[replace"))
        .collect();
    if dev_block() {
        assert_eq!(
            sections,
            ["[patch.\"https://github.com/FreeSynergy-Net/fs-crates\"]"],
            "dev: ONE section, our registry source"
        );
        let mut got: Vec<(String, String)> =
            dev_entries().into_iter().map(|e| (e.1, e.0)).collect();
        let mut want: Vec<(String, String)> = DEV_PATCHES
            .iter()
            .flat_map(|(repo, names)| {
                names
                    .iter()
                    .map(move |n| ((*repo).to_owned(), (*n).to_owned()))
            })
            .collect();
        got.sort();
        want.sort();
        assert_eq!(
            got, want,
            "the patch block is exactly the DEV_PATCHES table"
        );
        for (repo, _) in DEV_PATCHES {
            dev_rev(repo);
        }
        return;
    }
    assert_eq!(
        sections,
        [
            "[patch.\"https://github.com/FreeSynergy-Net/fs-crates\"]",
            "[patch.\"https://github.com/FreeSynergy-Net/fs-module-setting\"]"
        ]
    );
    let lines = |section: &str| -> Vec<&str> {
        ROOT.split(section)
            .nth(1)
            .expect("the patch section")
            .lines()
            .take_while(|l| !l.starts_with('['))
            .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
            .collect()
    };
    let transition = ["fs-settings", "fs-components-words", "fs-components-mf2"].map(|name| {
        format!("{name} = {{ git = \"https://github.com/FreeSynergy-Net/fs-components\", tag = \"v0.7.1\" }}")
    });
    assert_eq!(lines(sections[0]), transition);
    let siblings = ["fs-setting", "fs-settings-rpc"]
        .map(|name| format!("{name} = {{ version = \"0.8.0\", registry = \"freesynergy\" }}"));
    assert_eq!(lines(sections[1]), siblings);
}
