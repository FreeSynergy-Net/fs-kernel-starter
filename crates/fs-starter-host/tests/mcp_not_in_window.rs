//! The window build holds no MCP library: `cargo tree` of this crate with the DEFAULT features names neither `rmcp` nor `schemars`
//! (order M1b, packaging option C). With the feature `mcp` the bridge is there (so the check cannot pass by looking at nothing).
//!
//! Pattern: Gate test (the dependency tree is read by the same cargo that runs the tests).

use std::process::Command;

fn tree(extra: &[&str]) -> String {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(cargo)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "tree",
            "-p",
            "fs-starter-host",
            "--offline",
            "-e",
            "normal,build",
            "--prefix",
            "none",
        ])
        .args(extra)
        .output()
        .expect("cargo runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("utf-8")
}

fn names(tree: &str) -> Vec<&str> {
    tree.lines()
        .filter_map(|l| l.split_whitespace().next())
        .collect()
}

#[test]
fn the_default_window_tree_has_no_rmcp_and_no_schemars() {
    let t = tree(&[]);
    let all = names(&t);
    for banned in ["rmcp", "schemars", "fs-connection-mcp"] {
        assert!(!all.contains(&banned), "{banned} is in the window build");
    }
}

/// The feature `mcp` turns the bridge on: read from the manifest and the lock, never from a `cargo tree` that would need the registry
/// (a sandbox without network cannot download `fs-connection-mcp`; the test must not need it).
#[test]
fn the_feature_mcp_brings_the_bridge_and_its_sdk() {
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .expect("manifest");
    assert!(
        manifest.contains("mcp = [\"dep:fs-connection-mcp\"]"),
        "the feature mcp must bring fs-connection-mcp"
    );
    let lock = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock"))
        .expect("lock");
    for wanted in ["rmcp", "fs-connection-mcp"] {
        assert!(
            lock.contains(&format!("name = \"{wanted}\"")),
            "{wanted} missing from the lock"
        );
    }
}
