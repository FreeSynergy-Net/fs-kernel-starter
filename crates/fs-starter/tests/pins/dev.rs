//! The DEV state of the pin table: the patch block of the root manifest (0.7 line, CLAUDE.md 4b), read and checked. Pattern: Specification by example.

pub const ROOT: &str = include_str!("../../../../Cargo.toml");
const GH: &str = "https://github.com/FreeSynergy-Net";

/// DEV-ONLY: the whole patch block of the 0.7 line, by repo and the crates it sends there (a named table, shrink it as crates reach the registry;
/// a crate or repo outside it is red). Every repo has ONE rev in the block, a full 40-hex sha.
pub const DEV_PATCHES: [(&str, &[&str]); 6] = [
    (
        "fs-kernel-components",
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

/// Is the dev patch block there? Then the DEV branch of each test is taken; without it the release rules hold.
pub fn dev_block() -> bool {
    ROOT.lines()
        .any(|l| l.starts_with("[patch") || l.starts_with("[replace"))
}

/// The entries of the dev patch block as `(name, repo, rev)`; every line must be `name = { git = ".../<repo>", rev = "<40 hex>" }` or `tag = "vX.Y.Z"`.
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
            // A pin is a full 40-hex rev (`rev = "<sha>"`) or a release tag (`tag = "vX.Y.Z"`); the tag form is kept as `tag:<name>`.
            let word = |key: &str| {
                spec.split(&format!("{key} = \""))
                    .nth(1)
                    .and_then(|r| r.split('"').next())
            };
            let rev = match (word("rev"), word("tag")) {
                (Some(rev), None) => {
                    assert!(
                        rev.len() == 40 && rev.bytes().all(|b| b.is_ascii_hexdigit()),
                        "{name}: rev {rev} is not a full 40-hex sha"
                    );
                    rev.to_owned()
                }
                (None, Some(tag)) => {
                    assert!(
                        tag.starts_with('v')
                            && tag[1..].split('.').count() == 3
                            && tag[1..].split('.').all(|n| n.parse::<u32>().is_ok()),
                        "{name}: tag {tag} is not a release tag vX.Y.Z"
                    );
                    format!("tag:{tag}")
                }
                _ => panic!("{l}: exactly one of rev or tag"),
            };
            let repo = git
                .strip_prefix(&format!("{GH}/"))
                .unwrap_or_else(|| panic!("{name}: {git} is not of our org"))
                .to_owned();
            (name.to_owned(), repo, rev)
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

/// Does the lock `source` (`git+<url>?rev=<sha>#<sha>@<version>` or `git+<url>?tag=<tag>#<sha>@<version>`) come from `repo` at exactly `pin`
/// (a full rev, or `tag:<name>`), with a full 40-hex commit after the `#`? `version` (when given) is the version after the `@`.
pub fn pin_matches(source: &str, repo: &str, pin: &str, version: Option<&str>) -> bool {
    let head = match pin.strip_prefix("tag:") {
        Some(tag) => format!("git+{GH}/{repo}?tag={tag}#"),
        None => format!("git+{GH}/{repo}?rev={pin}#"),
    };
    let Some(rest) = source.strip_prefix(&head) else {
        return false;
    };
    let Some((sha, ver)) = rest.split_once('@') else {
        return false;
    };
    let full = sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit());
    full && (pin.starts_with("tag:") || sha == pin) && version.is_none_or(|v| v == ver)
}

/// A git source of `repo` at any full 40-hex rev or any tag (the pin is returned), for dependencies the host manifest pins by itself.
pub fn git_pin_of(source: &str, repo: &str) -> String {
    let rest = source
        .strip_prefix(&format!("git+{GH}/{repo}?"))
        .unwrap_or_else(|| panic!("{source} is not a git pin of {repo}"));
    let pin = if let Some(r) = rest.strip_prefix("rev=") {
        r.split('#').next().expect("rev").to_owned()
    } else if let Some(t) = rest.strip_prefix("tag=") {
        format!("tag:{}", t.split('#').next().expect("tag"))
    } else {
        panic!("{source}: neither rev nor tag")
    };
    assert!(
        pin_matches(source, repo, &pin, None),
        "{source}: pin and lock commit differ or the commit is not a full sha"
    );
    pin
}
