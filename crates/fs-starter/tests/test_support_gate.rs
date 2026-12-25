//! Pattern: Specification by example (a gate as a test) - the K1 tag gate: the feature `test-support` is a seam that attests a program window
//! by name (`Registered::window_attested_as`) and builds own circles of trust (`SystemPlaces::for_test`). It is for tests only; a release must
//! never have it on. This test reads the manifests of the workspace and is red when a place that reaches the shipped binary switches it on.
//! Allowed: the own `[features]` entry `test-support` of the crate that defines it, and `[dev-dependencies]` (plain or target-specific).
//! The CI half (`cargo tree -e features -i fs-starter-host` on the shipped graph) is a card in CHECKLIST.md (owner fs-tool-release).

use std::path::PathBuf;
use toml::Table;

/// The feature this gate guards.
const FEATURE: &str = "test-support";

/// The crates that carry the feature (a dependency on one of these with the feature in a non-dev table is refused).
const GUARDED_CRATES: &[&str] = &["fs-starter-host", "fs-starter", "fs-kernel-trusted-path"];

/// Where a dependency edge may switch the feature on: the table kind (the key, also below `target.<cfg>.` and `workspace.`) and the verdict.
/// Anything with another `*dependencies` key is refused too (a new table kind must be named here first).
const TABLE_PLACES: &[(&str, bool)] = &[
    ("dev-dependencies", true),
    ("dependencies", false),
    ("build-dependencies", false),
];

/// The binary the release ships (the `[[bin]]` name, also the `target/release/` asset of the packages).
const SHIPPED_BIN: &str = "fs-starter";

/// Every refusal of one manifest (`name` only labels the lines); empty = clean.
fn violations(name: &str, manifest: &str) -> Vec<String> {
    let doc: Table = manifest.parse().expect("a manifest is TOML");
    let mut found = Vec::new();
    resolver_table(name, &doc, &mut found);
    features_table(name, &doc, &mut found);
    bin_requirements(name, &doc, &mut found);
    dependency_tables(name, "", &doc, &mut found);
    if let Some(Some(target)) = doc.get("target").map(toml::Value::as_table) {
        for (cfg, body) in target {
            if let Some(body) = body.as_table() {
                dependency_tables(name, &format!("target.{cfg}."), body, &mut found);
            }
        }
    }
    if let Some(Some(ws)) = doc.get("workspace").map(toml::Value::as_table) {
        dependency_tables(name, "workspace.", ws, &mut found);
    }
    found
}

/// The resolvers under which a dev-dependency does not switch features on for a normal build (resolver "2" and "3").
const SAFE_RESOLVERS: &[&str] = &["2", "3"];

/// The first edition of the root's OWN `[package]` whose default resolver is safe (2021 implies "2", 2024 implies "3").
const FIRST_SAFE_EDITION: u32 = 2021;

/// `[workspace]` root: the allowance for `[dev-dependencies]` rests on the resolver. An explicit `resolver` must be "2" or "3". When absent it is
/// accepted only if the root has its OWN `[package]` with edition >= 2021; a virtual workspace (no `[package]`) falls back to "1" whatever
/// `[workspace.package] edition` says, so it is refused.
fn resolver_table(name: &str, doc: &Table, found: &mut Vec<String>) {
    if !doc.contains_key("workspace") {
        return;
    }
    let ws = &doc["workspace"];
    match ws.get("resolver").map(toml::Value::as_str) {
        Some(Some(r)) if SAFE_RESOLVERS.contains(&r) => {}
        Some(other) => found.push(format!(
            "{name}: [workspace] resolver {other:?} is not one of {SAFE_RESOLVERS:?}"
        )),
        None => {
            let edition = doc
                .get("package")
                .and_then(|p| p.get("edition"))
                .and_then(toml::Value::as_str)
                .and_then(|e| e.parse::<u32>().ok());
            if edition.is_none_or(|e| e < FIRST_SAFE_EDITION) {
                found.push(format!(
                    "{name}: [workspace] has no resolver and the root has no own [package] with edition >= {FIRST_SAFE_EDITION} (a virtual workspace uses \"1\")"
                ));
            }
        }
    }
}

/// `item` of a `[features]` list names the feature itself (`test-support`, `dep/test-support`, `dep?/test-support`).
fn names_feature(item: &str) -> bool {
    item.rsplit('/').next() == Some(FEATURE)
}

/// `[features]`: only the entry `test-support` itself may list it (the forwarding to the next crate); `default` and every other feature may not.
fn features_table(name: &str, doc: &Table, found: &mut Vec<String>) {
    let Some(features) = doc.get("features").and_then(toml::Value::as_table) else {
        return;
    };
    for (feature, list) in features {
        let items = list
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(toml::Value::as_str);
        for item in items.filter(|i| names_feature(i)) {
            if feature != FEATURE {
                found.push(format!(
                    "{name}: [features] `{feature}` lists `{item}` (only the entry `{FEATURE}` itself may)"
                ));
            }
        }
    }
}

/// `[[bin]]`: the shipped binary is never built only with the feature (`required-features`).
fn bin_requirements(name: &str, doc: &Table, found: &mut Vec<String>) {
    for bin in doc
        .get("bin")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
    {
        let required = bin.get("required-features").and_then(toml::Value::as_array);
        if required
            .into_iter()
            .flatten()
            .any(|f| f.as_str() == Some(FEATURE))
        {
            found.push(format!("{name}: [[bin]] requires `{FEATURE}`"));
        }
    }
}

/// The dependency tables of `scope` (`prefix` labels the path): a guarded crate with the feature in `features` is refused where the place says so.
fn dependency_tables(name: &str, prefix: &str, scope: &Table, found: &mut Vec<String>) {
    for (key, deps) in scope {
        if !key.ends_with("dependencies") {
            continue;
        }
        let Some(allowed) = TABLE_PLACES.iter().find(|(k, _)| k == key).map(|p| p.1) else {
            found.push(format!(
                "{name}: unknown dependency table `{prefix}{key}` (name it in TABLE_PLACES)"
            ));
            continue;
        };
        for (dep, spec) in deps.as_table().into_iter().flatten() {
            let package = spec
                .get("package")
                .and_then(toml::Value::as_str)
                .unwrap_or(dep);
            let features = spec.get("features").and_then(toml::Value::as_array);
            let on = features
                .into_iter()
                .flatten()
                .any(|f| f.as_str() == Some(FEATURE));
            if on && !allowed && GUARDED_CRATES.contains(&package) {
                found.push(format!(
                    "{name}: `{prefix}{key}` switches `{FEATURE}` on for `{package}`"
                ));
            }
        }
    }
}

/// The workspace root (two folders above this crate).
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The manifests: the root and every member, read from disk.
fn workspace_manifests() -> Vec<(String, String)> {
    let read =
        |p: PathBuf| std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let rootfile = read(root().join("Cargo.toml"));
    let doc: Table = rootfile.parse().expect("the root manifest is TOML");
    let members: Vec<String> = doc["workspace"]["members"]
        .as_array()
        .expect("workspace members")
        .iter()
        .map(|m| m.as_str().expect("a member is a path").to_owned())
        .collect();
    let mut all = vec![("Cargo.toml".to_owned(), rootfile)];
    for member in members {
        let text = read(root().join(&member).join("Cargo.toml"));
        all.push((format!("{member}/Cargo.toml"), text));
    }
    all
}

/// The real workspace: no manifest switches `test-support` on outside the allowed places.
#[test]
fn no_manifest_of_the_workspace_switches_test_support_on_for_a_release() {
    let all = workspace_manifests();
    let bad: Vec<String> = all.iter().flat_map(|(n, t)| violations(n, t)).collect();
    assert!(
        bad.is_empty(),
        "K1 gate (feature `{FEATURE}` never for release):\n{}",
        bad.join("\n")
    );
}

/// The gate is not vacuous: the shipped binary and the crate that defines the feature are both among the manifests read.
#[test]
fn the_gate_reads_the_shipped_binary_and_the_crate_with_the_seam() {
    let all = workspace_manifests();
    let host = &all
        .iter()
        .find(|(n, _)| n.contains("fs-starter-host"))
        .expect("the host manifest")
        .1;
    let doc: Table = host.parse().expect("TOML");
    let bins = doc["bin"].as_array().expect("[[bin]]");
    assert!(
        bins.iter().any(|b| b["name"].as_str() == Some(SHIPPED_BIN)),
        "the shipped binary `{SHIPPED_BIN}`"
    );
    assert!(
        doc["features"]
            .as_table()
            .is_some_and(|f| f.contains_key(FEATURE)),
        "the host defines `{FEATURE}`"
    );
    assert!(
        host.contains(&format!("target/release/{SHIPPED_BIN}")),
        "the package asset names the shipped binary"
    );
}

/// Red before / green after, over inline manifest TEXT: a non-dev edge, `default`, a forwarding feature, a build table, a target table and a
/// required bin are refused; `[dev-dependencies]`, a target dev table and the own `test-support` entry are accepted.
#[test]
fn refused_places_are_red_and_allowed_places_are_green() {
    let dep = "fs-starter-host = { version = \"1\", features = [\"test-support\"] }";
    let refused = [
        format!("[dependencies]\n{dep}"),
        format!("[build-dependencies]\n{dep}"),
        format!("[target.'cfg(unix)'.dependencies]\n{dep}"),
        format!("[workspace.dependencies]\n{dep}"),
        "[dependencies]\nh = { package = \"fs-starter-host\", version = \"1\", features = [\"test-support\"] }".to_owned(),
        "[features]\ndefault = [\"test-support\"]\ntest-support = []".to_owned(),
        "[features]\ndefault = [\"x\"]\nx = [\"fs-starter-host/test-support\"]".to_owned(),
        "[[bin]]\nname = \"fs-starter\"\nrequired-features = [\"test-support\"]".to_owned(),
        "[weird-dependencies]\nfs-starter-host = \"1\"".to_owned(),
        "[workspace]\nresolver = \"1\"".to_owned(),
        "[workspace]\nresolver = \"9\"".to_owned(),
        "[workspace]\nmembers = []".to_owned(),
        "[workspace]\n[workspace.package]\nedition = \"2024\"".to_owned(),
    ];
    for manifest in &refused {
        assert!(
            !violations("m", manifest).is_empty(),
            "must be refused:\n{manifest}"
        );
    }
    let allowed = [
        format!("[dev-dependencies]\n{dep}"),
        format!("[target.'cfg(unix)'.dev-dependencies]\n{dep}"),
        "[features]\ndefault = [\"process\"]\nprocess = []\ntest-support = [\"fs-kernel-trusted-path/test-support\"]".to_owned(),
        "[dependencies]\nfs-starter-host = \"1\"\n[dev-dependencies]\nfs-starter-host = { version = \"1\", features = [\"test-support\"] }".to_owned(),
        "[workspace]\nresolver = \"2\"".to_owned(),
        "[workspace]\nresolver = \"3\"".to_owned(),
        "[package]\nedition = \"2024\"\n[workspace]".to_owned(),
    ];
    for manifest in &allowed {
        assert_eq!(
            violations("m", manifest),
            Vec::<String>::new(),
            "must be accepted:\n{manifest}"
        );
    }
}
