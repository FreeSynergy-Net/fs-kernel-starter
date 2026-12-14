//! The DEV state of the pin table: the patch block of the root manifest (0.7 line, CLAUDE.md 4b), read and checked. Pattern: Specification by example.

pub const ROOT: &str = include_str!("../../../../Cargo.toml");
const GH: &str = "https://github.com/FreeSynergy-Net";

/// DEV-ONLY: the whole patch block of the 0.7 line, by repo and the crates it sends there (a named table, shrink it as crates reach the registry;
/// a crate or repo outside it is red). Every repo has ONE rev in the block, a full 40-hex sha.
pub const DEV_PATCHES: [(&str, &[&str]); 6] = [
    (
        // The URL spelling of the old repo name on purpose: cargo refuses a patch that points to the source it patches (same URL), so the forms
        // stack's pins (`fs-kernel-components`) are patched to this spelling of the same repo; the lock names it.
        "fs-components",
        &["fs-settings", "fs-components-words", "fs-components-mf2"],
    ),
    (
        "fs-kernel-interfaces",
        &[
            "fs-interfaces",
            "fs-module",
            "fs-events",
            "fs-person-directory",
            "fs-group-directory",
            "fs-proposal-directory",
            "fs-agreement-directory",
            "fs-actor-kinds",
            "fs-kernel-decision",
            "fs-kernel-registry",
            "fs-kernel-formats",
            "fs-kernel-signing",
            "fs-kernel-catalogs",
            "fs-kernel-license",
            "fs-kernel-interfaces",
            "fs-kernel-module",
            "fs-kernel-agreement-directory",
            "fs-kernel-proposal-directory",
            "fs-kernel-group-directory",
            "fs-kernel-person-directory",
            "fs-kernel-events",
            "fs-kernel-actor-kinds",
            "fs-kernel-fixture-kit",
            "fs-kernel-mcp",
            "fs-kernel-storage",
            "fs-kernel-scene-frame",
            "fs-kernel-scene-stage",
        ],
    ),
    (
        "fs-kernel-rpc",
        &[
            "fs-rpc",
            "fs-trusted-path",
            "fs-kernel-providers",
            "fs-kernel-rights",
            "fs-kernel-service-kit",
            "fs-kernel-service-shell",
        ],
    ),
    ("fs-module-setting", &["fs-setting", "fs-settings-rpc"]),
    (
        "fs-module-planning",
        &[
            "fs-modules-planning",
            "fs-modules-planning-client",
            "fs-tasks-core",
            "fs-tasks-sample",
        ],
    ),
    ("fs-module-person", &["fs-person", "fs-person-service"]),
];

/// DEV-ONLY: the second patch section (`[patch."<fs-kernel-components>"]`): every crate of fs-components the forms stack pins at r3, sent to the
/// rev of the block above (repo `fs-components`). Ends when forms is pinned on the landed components.
pub const DEV_COMPONENT_PATCHES: [&str; 26] = [
    "fs-components",
    "fs-components-app",
    "fs-components-calendar-grid",
    "fs-components-catalog",
    "fs-components-commands",
    "fs-components-contract",
    "fs-components-core",
    "fs-components-editor",
    "fs-components-fields",
    "fs-components-form",
    "fs-components-kanban",
    "fs-components-lists",
    "fs-components-measures",
    "fs-components-mf2",
    "fs-components-overlays",
    "fs-components-primitives",
    "fs-components-render",
    "fs-components-replay",
    "fs-components-styles",
    "fs-components-timeline",
    "fs-components-when",
    "fs-components-widgets",
    "fs-components-words",
    "fs-components-workbenches",
    "fs-notification",
    "fs-settings",
];

/// The `(name, repo, rev)` entries of the SECOND dev patch section (see `DEV_COMPONENT_PATCHES`).
pub fn dev_component_entries() -> Vec<(String, String, String)> {
    let body = ROOT
        .split("[patch.\"https://github.com/FreeSynergy-Net/fs-kernel-components\"]")
        .nth(1)
        .expect("the second patch section");
    body.lines()
        .take_while(|l| !l.starts_with('['))
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .map(|l| {
            let (name, spec) = l
                .split_once(" = ")
                .unwrap_or_else(|| panic!("patch line {l}"));
            let git = spec
                .split("git = \"")
                .nth(1)
                .and_then(|r| r.split('"').next())
                .unwrap_or_else(|| panic!("{l}: git"));
            let rev = spec
                .split("rev = \"")
                .nth(1)
                .and_then(|r| r.split('"').next())
                .unwrap_or_else(|| panic!("{l}: rev"));
            assert!(
                rev.len() == 40 && rev.bytes().all(|b| b.is_ascii_hexdigit()),
                "{name}: rev {rev} is not a full 40-hex sha"
            );
            let repo = git
                .strip_prefix(&format!("{GH}/"))
                .unwrap_or_else(|| panic!("{name}: {git} is not of our org"))
                .to_owned();
            (name.to_owned(), repo, rev.to_owned())
        })
        .collect()
}

/// Is the dev patch block there? Then the DEV branch of each test is taken; without it the release rules hold.
pub fn dev_block() -> bool {
    ROOT.lines()
        .any(|l| l.starts_with("[patch") || l.starts_with("[replace"))
}

/// The entries of the dev patch block as `(name, repo, rev)`; every line must be `name = { git = ".../<repo>", rev = "<40 hex>" }`.
pub fn dev_entries() -> Vec<(String, String, String)> {
    let body = ROOT.split("[patch.").nth(1).expect("the patch section");
    body.lines()
        .skip(1)
        .take_while(|l| !l.starts_with('['))
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .map(|l| {
            let (name, spec) = l
                .split_once(" = ")
                .unwrap_or_else(|| panic!("patch line {l}"));
            let git = spec
                .split("git = \"")
                .nth(1)
                .and_then(|r| r.split('"').next())
                .unwrap_or_else(|| panic!("{l}: git"));
            let rev = spec
                .split("rev = \"")
                .nth(1)
                .and_then(|r| r.split('"').next())
                .unwrap_or_else(|| panic!("{l}: rev"));
            assert!(
                rev.len() == 40 && rev.bytes().all(|b| b.is_ascii_hexdigit()),
                "{name}: rev {rev} is not a full 40-hex sha"
            );
            let repo = git
                .strip_prefix(&format!("{GH}/"))
                .unwrap_or_else(|| panic!("{name}: {git} is not of our org"))
                .to_owned();
            (name.to_owned(), repo, rev.to_owned())
        })
        .collect()
}

/// The rev the dev block gives `repo` (all its entries share one).
pub fn dev_rev(repo: &str) -> Option<String> {
    let mut revs: Vec<String> = dev_entries()
        .into_iter()
        .filter(|e| e.1 == repo)
        .map(|e| e.2)
        .collect();
    revs.dedup();
    assert!(
        revs.len() <= 1,
        "{repo}: more than one rev in the patch block: {revs:?}"
    );
    revs.pop()
}

/// The lock source a dev git pin must have: `git+<url>?rev=<sha>#<sha>`, sha a full 40-hex.
pub fn git_source(repo: &str, rev: &str) -> String {
    format!("git+{GH}/{repo}?rev={rev}#{rev}")
}

/// A git source of `repo` at any full 40-hex rev (the rev is returned), for dependencies the host manifest pins by itself.
pub fn git_rev_of(source: &str, repo: &str) -> String {
    let rev = source
        .strip_prefix(&format!("git+{GH}/{repo}?rev="))
        .and_then(|r| r.split('#').next())
        .unwrap_or_else(|| panic!("{source} is not a git pin of {repo}"));
    assert!(
        rev.len() == 40 && rev.bytes().all(|b| b.is_ascii_hexdigit()),
        "{source}: not a full 40-hex rev"
    );
    assert!(
        source.starts_with(&format!("{}@", git_source(repo, rev))),
        "{source}: rev and lock commit differ"
    );
    rev.to_owned()
}
