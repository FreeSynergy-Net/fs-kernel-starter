//! Windows twin of `xdg_trust.rs` (WIN-HOST slice 1, advisors' joint YES 16.12.): a system frontend is `Trust::Packaged` only if it
//! passes the SAME `SystemPlaces::check` as a module, here on the folder the frontend MSI fills: `<anchor>\frontends\<program>\<id>.metainfo.xml`.
//! A closed test folder (only Administrators may touch it) plays the anchor; a folder Users or Everyone may write is NOT packaged.
//!
//! Needs a Windows runner (`for_test_as_user`, `icacls`); it is run by the `windows` job, never by a Linux box. Mutants (each must turn a
//! test red): the check left out for the system level (`Place::System` alone gives `Packaged`); the frontends folder left out of the walk.
#![cfg(windows)]

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use fs_starter::{ManifestSource, Place, ProgramName, SystemPlaces, Trust, XdgManifests};

const GOOD: &str = r#"<component type="addon"><id>x</id><extends>net.freesynergy.Demo</extends><custom>
<value key="fs:kind">frontend</value><value key="fs:frontend-id">simple</value><value key="fs:exec">fs-demo-simple</value></custom></component>"#;

/// The well known groups (the names are language independent): Users, Everyone.
const USERS: &str = "*S-1-5-32-545";
const EVERYONE: &str = "*S-1-1-0";

fn icacls(path: &Path, args: &[&str]) {
    let out = Command::new("icacls")
        .arg(path)
        .args(args)
        .output()
        .expect("icacls runs");
    assert!(out.status.success(), "icacls {args:?}: {out:?}");
}

/// `anchor\frontends\demo\simple.metainfo.xml`, the anchor closed to Administrators. Returns (guard, anchor, frontends folder).
fn world() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let tmp = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    icacls(
        tmp.path(),
        &["/inheritance:r", "/grant:r", "*S-1-5-32-544:(OI)(CI)F"],
    );
    let front = tmp.path().join("frontends");
    let dir = front.join("demo");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("simple.metainfo.xml"), GOOD).unwrap();
    let anchor = tmp.path().to_path_buf();
    (tmp, anchor, front)
}

fn trust(front: &Path, places: SystemPlaces) -> Option<(Place, Trust)> {
    let src = XdgManifests {
        user: None,
        system: vec![front.to_owned()],
        max_bytes: 64 * 1024,
        places,
    };
    let l = src.frontends(&ProgramName::parse("demo").unwrap());
    l.found.first().map(|f| (f.place, f.trust))
}

fn at(anchor: &Path) -> SystemPlaces {
    SystemPlaces::for_test_as_user(vec![anchor.to_owned()])
}

#[test]
fn a_closed_system_frontend_is_packaged() {
    let (_t, anchor, front) = world();
    assert_eq!(
        trust(&front, at(&anchor)),
        Some((Place::System, Trust::Packaged))
    );
}

#[test]
fn a_frontends_folder_users_can_write_is_never_packaged() {
    for group in [USERS, EVERYONE] {
        let (_t, anchor, front) = world();
        icacls(&front, &["/grant", &format!("{group}:(OI)(CI)W")]);
        assert_eq!(
            trust(&front, at(&anchor)),
            Some((Place::System, Trust::LocalUnchecked)),
            "{group} may write the frontends folder"
        );
    }
}

#[test]
fn a_program_folder_or_a_manifest_users_can_write_is_never_packaged() {
    let (_t, anchor, front) = world();
    icacls(
        &front.join("demo"),
        &["/grant", &format!("{USERS}:(OI)(CI)W")],
    );
    assert_eq!(
        trust(&front, at(&anchor)),
        Some((Place::System, Trust::LocalUnchecked)),
        "the program folder"
    );
    let (_t, anchor, front) = world();
    icacls(
        &front.join("demo").join("simple.metainfo.xml"),
        &["/grant", &format!("{USERS}:W")],
    );
    assert_eq!(
        trust(&front, at(&anchor)),
        Some((Place::System, Trust::LocalUnchecked)),
        "the manifest itself"
    );
}

#[test]
fn an_anchor_users_can_write_refuses_every_frontend_in_it() {
    let (_t, anchor, front) = world();
    icacls(&anchor, &["/grant", &format!("{USERS}:(OI)(CI)W")]);
    assert_eq!(
        trust(&front, at(&anchor)),
        Some((Place::System, Trust::LocalUnchecked))
    );
}

#[test]
fn a_junction_as_the_program_folder_is_never_packaged() {
    let (t, anchor, front) = world();
    let real = t.path().join("elsewhere");
    std::fs::create_dir(&real).unwrap();
    std::fs::write(real.join("simple.metainfo.xml"), GOOD).unwrap();
    std::fs::remove_dir_all(front.join("demo")).unwrap();
    let made = Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(front.join("demo"))
        .arg(&real)
        .output()
        .expect("cmd runs");
    assert!(made.status.success(), "{made:?}");
    assert_eq!(
        trust(&front, at(&anchor)),
        Some((Place::System, Trust::LocalUnchecked))
    );
}

/// The real places: a frontends folder anywhere but below `<ProgramFiles>\FreeSynergy` (the user sets `XDG_DATA_DIRS`, here a test
/// folder) is found but never packaged, whatever its rights.
#[test]
fn a_folder_outside_the_anchor_is_never_packaged_by_the_real_places() {
    let (t, ..) = world();
    let src = XdgManifests::from_vars(None, None, Some(OsString::from(t.path().to_path_buf())));
    // `from_vars` appends `freesynergy\frontends`; the world has `frontends` at the top, so build the level by hand
    let l = XdgManifests {
        system: vec![t.path().join("frontends")],
        ..src
    }
    .frontends(&ProgramName::parse("demo").unwrap());
    assert_eq!(l.found.len(), 1, "found, but...");
    assert_eq!(l.found[0].trust, Trust::LocalUnchecked);
}

/// With no `XDG_DATA_DIRS` (the Windows case) the one system level is the installer's folder, from the known folder and not from
/// the environment: `<ProgramFiles>\FreeSynergy\frontends`, where the frontend MSI puts the files.
#[test]
fn the_default_system_level_is_the_frontends_folder_of_the_anchor() {
    let src = XdgManifests::from_vars(None, None, None);
    assert_eq!(src.system.len(), 1, "{:?}", src.system);
    let level = &src.system[0];
    assert!(level.is_absolute(), "{level:?}");
    assert!(level.ends_with(r"FreeSynergy\frontends"), "{level:?}");
    let modules =
        fs_kernel_trusted_path::system_modules_dir().expect("the shell knows Program Files");
    assert_eq!(
        level.parent(),
        modules.parent(),
        "frontends and modules lie side by side below the one anchor"
    );
}
