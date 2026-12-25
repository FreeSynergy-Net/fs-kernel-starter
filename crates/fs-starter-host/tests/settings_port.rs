//! Program > Settings: the port `SettingsPort` of fs-forms-run answered by the host (what the page covers, which description, who
//! connects the contract), and the packages that install the description where the port looks for it.
//!
//! Pattern: Contract test - host port and package layout against fs-forms-run; nothing is opened or drawn.

#![cfg(unix)]

mod support;
use support::install::no_system_sources;

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use fs_forms_run::{SettingsPort, Sources};
use fs_kernel_trusted_path::SHARE_DIR;
use fs_settings::{ProgramName, WriteScope};
use fs_starter::SystemPlaces;
use fs_starter_host::settings_port::{InstalledSettings, SETTINGS_DESCRIPTION, bind};

const PACKAGED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../packaging/forms/settings/S-F1-liste.toml"
);

/// A temp folder as the one system place, with the packaged description installed in it.
fn installed() -> (tempfile::TempDir, PathBuf) {
    let top = tempfile::tempdir().unwrap();
    let file = top.path().join(SETTINGS_DESCRIPTION);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::copy(PACKAGED, &file).unwrap();
    (top, file)
}

fn places(top: &Path) -> SystemPlaces {
    let owner = fs::metadata(top).unwrap().uid();
    SystemPlaces::for_test(vec![top.to_path_buf()], owner)
}

fn tasks() -> ProgramName {
    ProgramName::new("tasks").unwrap()
}

fn port(description: &Path, trusted: &Path) -> InstalledSettings {
    InstalledSettings::new(
        tasks(),
        Vec::new(),
        description,
        places(trusted),
        Arc::new(no_system_sources()),
    )
}

/// Inside a program the page covers that program only: a change would be the program's, never the global one.
#[test]
fn the_page_of_a_program_is_told_the_program_reach() {
    let (top, file) = installed();
    let parts = port(&file, top.path()).settings().expect("parts");
    assert_eq!(parts.reach.scope(), &WriteScope::Program(tasks()));
    assert_eq!(parts.description, file);
    assert_eq!(parts.frontend_places, Vec::<PathBuf>::new());
}

/// A description that is not installed, or lies outside the system places, is a coded answer, never read.
#[test]
fn a_description_that_does_not_pass_is_refused() {
    let (top, file) = installed();
    let other = tempfile::tempdir().unwrap();
    for (description, trusted) in [
        (top.path().join("starter/none.toml"), top.path()),
        (file, other.path()),
    ] {
        let why = port(&description, trusted)
            .settings()
            .err()
            .expect("refused");
        assert_eq!(why.code, "host-notice-frontend-missing");
    }
}

/// A window with a program name gets the settings port (Program > Settings is on); without a name the line stays locked.
#[test]
fn the_host_offers_the_settings_port_to_a_program() {
    let none = bind(no_system_sources(), None, Vec::new());
    assert!(none.settings_port().is_none());
    let some = bind(no_system_sources(), Some("tasks"), Vec::new());
    assert!(some.settings_port().is_some());
}

/// The port itself still plugs into the sources and points below the shared system folder.
#[test]
fn the_port_plugs_in_and_points_below_the_shared_folder() {
    let make = || {
        InstalledSettings::in_places(
            tasks(),
            Vec::new(),
            &SystemPlaces::standard(),
            Arc::new(no_system_sources()),
        )
        .unwrap()
    };
    let sources = no_system_sources().with_settings_port(make());
    assert!(sources.settings_port().is_some());
    assert_eq!(
        make().description(),
        Path::new(SHARE_DIR).join(SETTINGS_DESCRIPTION)
    );
}

#[test]
fn the_packages_install_the_description_where_the_port_looks() {
    let text = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let manifest: toml::Table = text.parse().unwrap();
    let assets = |format: &str| {
        manifest["package"]["metadata"][format]["assets"]
            .as_array()
            .unwrap()
            .clone()
    };
    let full = format!("{SHARE_DIR}/{SETTINGS_DESCRIPTION}");
    let rpm = assets("generate-rpm");
    assert!(rpm.iter().any(|a| {
        a["source"].as_str() == Some("packaging/forms/settings/S-F1-liste.toml")
            && a["dest"].as_str() == Some(full.as_str())
    }));
    let folder = full.trim_start_matches('/').rsplit_once('/').unwrap().0;
    let deb = assets("deb");
    assert!(deb.iter().any(|a| {
        a[0].as_str() == Some("../../packaging/forms/settings/S-F1-liste.toml")
            && a[1].as_str() == Some(format!("{folder}/").as_str())
    }));
}

/// The packaged description is a copy: it stays byte for byte the file of the fs-forms source this build takes its window from.
#[test]
fn the_packaged_description_is_the_one_of_the_pinned_fs_forms() {
    // Only the crates of this platform: a clean machine has no others, and `--offline` cannot fetch them.
    let version = std::process::Command::new(env!("CARGO"))
        .arg("-vV")
        .output()
        .unwrap();
    let version = String::from_utf8(version.stdout).unwrap();
    let host = version
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .unwrap();
    let out = std::process::Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1", "--locked", "--offline"])
        .args(["--filter-platform", host])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let metadata: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let manifest = metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == "fs-forms-run")
        .and_then(|p| p["manifest_path"].as_str())
        .unwrap();
    // `<checkout>/crates/fs-forms-run/Cargo.toml`
    let checkout = Path::new(manifest).ancestors().nth(3).unwrap();
    let original = checkout.join("forms/settings/S-F1-liste.toml");
    assert_eq!(
        fs::read_to_string(PACKAGED).unwrap(),
        fs::read_to_string(&original).unwrap_or_else(|e| panic!("{}: {e}", original.display())),
        "copy {} again",
        original.display()
    );
}
