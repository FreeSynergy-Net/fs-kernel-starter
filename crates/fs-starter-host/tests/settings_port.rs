//! Program > Settings: the port `SettingsPort` of fs-forms-run answered by the host, asked through `SettingsOpener::page` (what the
//! window shows), and the packages that install the description where the port looks for it.
//!
//! Pattern: Contract test – host port and package layout against the reader of fs-forms-run; nothing is opened or drawn.

#![cfg(unix)]

mod support;
use support::install::no_system_sources;

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use fs_components_styles::theme_registry::{MemoryRegistry, Origin};
use fs_components_words::Locale;
use fs_forms_run::{BlincSurfaces, SettingsOpener, SettingsPort, Sources};
use fs_settings::OwnerKind;
use fs_starter::{SHARE_DIR, SystemPlaces};
use fs_starter_host::app_settings::AppSettings;
use fs_starter_host::settings_port::{Gather, InstalledSettings, SETTINGS_DESCRIPTION, bind};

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

/// The scaffold's file and the program files below `<top>/programs`.
fn gather(top: &Path) -> Gather {
    let top = top.to_path_buf();
    Arc::new(move || {
        let programs = top.join("programs");
        AppSettings::gather(
            &MemoryRegistry::new(Origin::System),
            &places(&top),
            &[(OwnerKind::Program, programs.as_path())],
        )
    })
}

fn declare(top: &Path, program: &str) {
    let dir = top.join("programs").join(program).join("catalog");
    fs::create_dir_all(&dir).unwrap();
    let owner = format!("program.{program}");
    let text = format!(
        "version = \"0.1\"\n[[setting]]\nowner = \"{owner}\"\nkey = \"{owner}.show\"\ngroup = \"look\"\n[setting.schema]\ntype = \"boolean\"\ndefault = true\n"
    );
    fs::write(dir.join("settings.toml"), text).unwrap();
}

fn keys(opener: &SettingsOpener) -> Vec<String> {
    let (_, records) = opener.page().expect("the settings page");
    records
        .forms()
        .iter()
        .flat_map(|f| f.rows.iter().map(|r| r.key.clone()))
        .collect()
}

fn opener(port: InstalledSettings) -> SettingsOpener {
    SettingsOpener::new(
        "net.freesynergy.Tasks",
        Locale::parse("en").unwrap(),
        Arc::new(port),
        // `page` opens no window: the surfaces are never asked
        Arc::new(BlincSurfaces::default()),
    )
}

/// The window of `tasks` shows its own settings only, and what is installed after the first open is there at the next.
#[test]
fn the_page_has_the_settings_of_the_calling_program_asked_at_every_open() {
    let (top, file) = installed();
    declare(top.path(), "calendars");
    let port = InstalledSettings::new("tasks", &file, places(top.path()), gather(top.path()));
    let parts = port.settings().expect("parts");
    assert_eq!(parts.program, "tasks");
    assert_eq!(parts.description, file);
    assert_eq!(parts.frontend_places, Vec::<PathBuf>::new());
    let opener = opener(port);
    assert_eq!(keys(&opener), Vec::<String>::new());
    declare(top.path(), "tasks");
    assert_eq!(keys(&opener), ["program.tasks.show"]);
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
        let port =
            InstalledSettings::new("tasks", description, places(trusted), gather(top.path()));
        let why = port.settings().err().expect("refused");
        assert_eq!(why.code, "host-notice-frontend-missing");
    }
}

/// What the host binds for a window, with or without a program name, offers no settings port: the line stays locked.
#[test]
fn the_host_offers_no_settings_port() {
    for program in [None, Some("tasks")] {
        let sources = bind(no_system_sources(), program);
        assert!(sources.settings_port().is_none(), "{program:?}");
    }
}

/// The port itself still plugs into the sources and points below the shared system folder.
#[test]
fn the_port_plugs_in_and_points_below_the_shared_folder() {
    let port = InstalledSettings::standard("tasks").unwrap();
    let sources = no_system_sources().with_settings_port(port);
    assert!(sources.settings_port().is_some());
    let port = InstalledSettings::standard("tasks").unwrap();
    assert_eq!(
        port.description(),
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
