//! Rows of the beat-name facet (`beat_facet.rs`): one name per installed family, live answers only, owner-only files, a visible conflict.
//!
//! Pattern: Specification tests with real heartbeat servers of fs-rpc in a private folder.

use std::os::unix::fs::PermissionsExt as _;

use super::*;

fn v(major: u64, minor: u64, patch: u64) -> Version {
    Version::new(major, minor, patch)
}

fn folder() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    let socket = dir.path().join("person.sock");
    (dir, socket)
}

/// A live beat server of the family (the OLD one on `<module>.beat`, the NEW one on `<module>.sock.beat`).
fn channel(socket: &Path, family: Family) -> fs_rpc::Heartbeat {
    fs_rpc::Heartbeat::start(&ask_path(socket, family)).unwrap()
}

fn run(module: &str, version: &Version, socket: &Path) -> Result<fs_rpc::Pulse, Coded> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(beat_of(module, version, socket))
}

fn why(result: Result<fs_rpc::Pulse, Coded>) -> String {
    format!("{:?}", result.unwrap_err())
}

#[test]
fn the_family_is_the_installed_version_against_the_counted_list() {
    assert_eq!(family_of("person", &v(0, 8, 0)), Family::Old);
    assert_eq!(family_of("person", &v(0, 9, 0)), Family::New);
    #[cfg(not(feature = "test-support"))]
    assert_eq!(family_of("packages", &v(0, 6, 0)), Family::New);
    assert_eq!(family_of("catalog", &v(0, 11, 2)), Family::Old);
    // settings 0.12.1 (tag v0.12.1, on the channel) still runs on fs-rpc 0.14.4 and beats on `settings.beat`; 0.12.2 is the new family
    assert_eq!(family_of("settings", &v(0, 12, 1)), Family::Old);
    assert_eq!(family_of("settings", &v(0, 12, 2)), Family::New);
    // catalog 0.12.1 is on the channel and answers on the new name
    #[cfg(not(feature = "test-support"))]
    assert_eq!(family_of("catalog", &v(0, 12, 1)), Family::New);
}

/// Row (the user's machine, C3's proof c120/phase12): a settings 0.12.1 service alive on the OLD beat name counts as up.
#[test]
fn a_settings_service_of_0_12_1_alive_on_the_old_name_counts() {
    let (_dir, socket) = folder();
    let _beat = channel(&socket, Family::Old);
    assert!(run("settings", &v(0, 12, 1), &socket).is_ok());
}

/// Row: the carrier derives exactly `<module>.sock.beat`, the old name `<module>.beat`, and the carrier file is never made.
#[test]
fn the_two_names_are_exactly_the_two_families_and_the_carrier_is_never_a_file() {
    let (dir, socket) = folder();
    assert_eq!(
        file_of(&socket, Family::New),
        dir.path().join("person.sock.beat")
    );
    assert_eq!(
        file_of(&socket, Family::Old),
        dir.path().join("person.beat")
    );
    let _hold = channel(&socket, Family::New);
    assert!(!new_name_carrier(&socket).exists());
    assert!(file_of(&socket, Family::New).exists());
}

#[test]
fn a_new_family_module_alive_on_its_new_name_counts() {
    let (_dir, socket) = folder();
    let _hold = channel(&socket, Family::New);
    assert!(run("person", &v(0, 9, 0), &socket).is_ok());
}

#[test]
fn an_old_family_module_alive_on_its_old_name_counts() {
    let (_dir, socket) = folder();
    let _hold = channel(&socket, Family::Old);
    assert!(run("person", &v(0, 8, 0), &socket).is_ok());
}

/// Row (pair 2): a new-family module with only a live OLD-name answer is NOT alive; and the reverse.
#[test]
fn the_other_names_answer_alone_is_not_alive() {
    let (_dir, socket) = folder();
    let old = channel(&socket, Family::Old);
    assert!(why(run("person", &v(0, 9, 0), &socket)).contains("heartbeat"));
    drop(old);
    let new = channel(&socket, Family::New);
    assert!(run("person", &v(0, 8, 0), &socket).is_err());
    drop(new);
}

/// Row: a stale file alone is no answer, and nothing there is not alive.
#[test]
fn a_stale_file_alone_and_nothing_there_are_not_alive() {
    let (dir, socket) = folder();
    assert!(run("person", &v(0, 9, 0), &socket).is_err());
    let stale =
        std::os::unix::net::UnixListener::bind(dir.path().join("person.sock.beat")).unwrap();
    drop(stale);
    assert!(dir.path().join("person.sock.beat").exists());
    assert!(run("person", &v(0, 9, 0), &socket).is_err());
}

/// Row (Advisor2): both names live for one module is a visible conflict, never a silent pick.
#[test]
fn both_names_alive_is_a_named_conflict() {
    let (_dir, socket) = folder();
    let _old = channel(&socket, Family::Old);
    let _new = channel(&socket, Family::New);
    assert!(why(run("person", &v(0, 9, 0), &socket)).contains("heartbeat-both-names"));
    assert!(why(run("person", &v(0, 8, 0), &socket)).contains("heartbeat-both-names"));
}

/// Row (pair 2): a linked or group-readable beat is refused although it answers.
#[test]
fn a_linked_or_open_beat_file_is_refused() {
    let (dir, socket) = folder();
    let real = channel(&socket, Family::Old);
    let link = dir.path().join("person.sock.beat");
    std::os::unix::fs::symlink(dir.path().join("person.beat"), &link).unwrap();
    assert!(run("person", &v(0, 9, 0), &socket).is_err(), "a link");
    std::fs::remove_file(&link).unwrap();
    std::fs::set_permissions(
        dir.path().join("person.beat"),
        std::fs::Permissions::from_mode(0o660),
    )
    .unwrap();
    assert!(run("person", &v(0, 8, 0), &socket).is_err(), "group bits");
    drop(real);
}

/// Row: the name for the save before an end is the ONE name that answers, either family; both is a named refusal; none is no heartbeat.
#[test]
fn the_save_is_asked_on_the_one_name_that_answers() {
    let rt = || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
    };
    let (_dir, socket) = folder();
    assert_eq!(rt().block_on(save_path(&socket)), Ok(None));
    let new = channel(&socket, Family::New);
    assert_eq!(
        rt().block_on(save_path(&socket)),
        Ok(Some(new_name_carrier(&socket)))
    );
    let _old = channel(&socket, Family::Old);
    assert_eq!(
        rt().block_on(save_path(&socket)),
        Err("heartbeat-both-names")
    );
    drop(new);
}

/// Rows (A3 + A4, M2): "no heartbeat" holds only when nobody beats on BOTH names. A beat that listens and never answers, and a beat file with
/// a group bit, are unclear: nothing is saved and nothing is ended. A leftover socket file of a dead process is plainly absent. Mutants: a
/// timeout taken as absent; a non-owner-only file taken as absent (both red).
#[test]
fn only_a_plainly_absent_beat_is_no_heartbeat() {
    use std::os::unix::fs::PermissionsExt;
    let rt = || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
    };
    // a listener that never answers: unclear
    let (_dir, socket) = folder();
    let silent = std::os::unix::net::UnixListener::bind(file_of(&socket, Family::New)).unwrap();
    std::fs::set_permissions(
        file_of(&socket, Family::New),
        std::fs::Permissions::from_mode(0o600),
    )
    .unwrap();
    assert_eq!(rt().block_on(save_path(&socket)), Err("heartbeat-unclear"));
    // a leftover file of a dead process (nobody listens): absent
    drop(silent);
    assert_eq!(rt().block_on(save_path(&socket)), Ok(None));
    // a live beat file with a group bit: unclear
    let (_dir, socket) = folder();
    let _live = channel(&socket, Family::Old);
    let file = file_of(&socket, Family::New);
    let other = std::os::unix::net::UnixListener::bind(&file).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o660)).unwrap();
    assert_eq!(
        rt().block_on(save_path(&socket)),
        Ok(Some(ask_path(&socket, Family::Old)))
    );
    drop(other);
    let (_dir, socket) = folder();
    let held = std::os::unix::net::UnixListener::bind(file_of(&socket, Family::Old)).unwrap();
    std::fs::set_permissions(
        file_of(&socket, Family::Old),
        std::fs::Permissions::from_mode(0o660),
    )
    .unwrap();
    assert_eq!(rt().block_on(save_path(&socket)), Err("heartbeat-unclear"));
    drop(held);
}
