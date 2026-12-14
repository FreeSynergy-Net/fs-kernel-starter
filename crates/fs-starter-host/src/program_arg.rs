//! The words of the host that name an installed program (`--program NAME`, or the bare word `NAME`): its data package, found only in
//! the system place.
//!
//! Pattern: Adapter (words in, words out; the place check is `SystemPlaces`).

use crate::sources::outdated_words::unknown_program;

/// Both ways of naming an installed program, one after the other: [`with_bare_word`], then [`with_program`].
///
/// # Errors
/// The line for the person: the sentence for an unknown bare word, else the code of [`with_program`].
pub(crate) fn with_installed(
    args: &[String],
    places: &fs_starter::SystemPlaces,
) -> Result<Vec<String>, String> {
    let args = crate::frontend_word::normalized(args)?;
    let args = with_bare_word(&args, places)
        .map_err(|word| unknown_program(&word, &fs_forms_run::session_locale()))?;
    with_program(&args, places)
}

/// `--program NAME`: the data package of an installed program, found in the system folder of the packages
/// (`/usr/share/freesynergy/programs/<name>`) ONLY if the place passes the system check (`SystemPlaces::program_dir`: root's, no
/// symlink, not writable by others). The pair becomes `--description <folder>`; every other word stays. A name that is not a plain
/// folder name, a place that does not pass, or a second description is refused, never opened from somewhere else.
pub(crate) fn with_program(
    args: &[String],
    places: &fs_starter::SystemPlaces,
) -> Result<Vec<String>, String> {
    let Some(at) = args.iter().position(|a| a == "--program") else {
        return Ok(args.to_vec());
    };
    let name = args
        .get(at + 1)
        .ok_or_else(|| "program-package-name-missing".to_owned())?;
    if args.iter().any(|a| a == "--description") {
        return Err("program-package-and-description".to_owned());
    }
    let dir = places
        .program_dir(name)
        .map_err(|why| format!("program-package-refused: {name} ({why})"))?;
    let mut out = args.to_vec();
    out.splice(
        at..=at + 1,
        [
            "--description".to_owned(),
            dir.to_string_lossy().into_owned(),
        ],
    );
    Ok(out)
}

/// A bare word where the window host takes a PATH is the name of an installed program (`tasks` is `--program tasks`); a path is
/// written with a separator (`./tasks`) or after `--description`. So nothing is ever opened from the current folder by a name alone.
/// Which word is the PATH is asked of the one reader of the words (`fs_forms_run::parse`), there is no second table of options.
/// The pair goes to [`with_program`], which checks the place.
///
/// # Errors
/// The word itself, when no program of that name is in the system place.
pub(crate) fn with_bare_word(
    args: &[String],
    places: &fs_starter::SystemPlaces,
) -> Result<Vec<String>, String> {
    let mut out = args.to_vec();
    if args.iter().any(|a| a == "--description") {
        return Ok(out);
    }
    let Some(word) = path_of(args).filter(|w| !w.contains(std::path::is_separator)) else {
        return Ok(out);
    };
    // the same text may also be the value of an option: the PATH is the one whose change the reader sees
    let probe = std::path::MAIN_SEPARATOR_STR;
    let at = (0..args.len()).find(|&i| {
        let mut changed = args.to_vec();
        probe.clone_into(&mut changed[i]);
        args[i] == word && path_of(&changed).as_deref() == Some(probe)
    });
    let Some(at) = at else {
        return Ok(out);
    };
    if !places.has_program(&word) {
        return Err(word);
    }
    out.splice(at..=at, ["--program".to_owned(), word]);
    Ok(out)
}

/// The PATH the window host would open with these words.
fn path_of(args: &[String]) -> Option<String> {
    use fs_forms_run::Command;
    match fs_forms_run::parse(args) {
        Ok(Command::Window(c) | Command::Check(c)) => c
            .description
            .and_then(|p| p.into_os_string().into_string().ok()),
        _ => None,
    }
}

#[cfg(all(test, unix))]
mod program_tests {
    use super::*;
    use fs_starter::SystemPlaces;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    fn words(w: &[&str]) -> Vec<String> {
        w.iter().map(|s| (*s).to_owned()).collect()
    }

    fn places() -> (tempfile::TempDir, SystemPlaces) {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("programs/groups")).unwrap();
        let owner = std::fs::metadata(dir.path()).unwrap().uid();
        let p = SystemPlaces::for_test(vec![dir.path().to_path_buf()], owner);
        (dir, p)
    }

    #[test]
    fn a_program_name_becomes_the_description_of_its_package_folder() {
        let (dir, p) = places();
        let got = with_program(&words(&["--program", "groups", "--sample-data"]), &p).unwrap();
        let folder = dir.path().join("programs/groups");
        assert_eq!(
            got,
            ["--description", folder.to_str().unwrap(), "--sample-data"]
        );
        assert_eq!(
            with_program(&words(&["--sample-data"]), &p).unwrap(),
            ["--sample-data"]
        );
    }

    #[test]
    fn a_bare_word_is_the_program_name_and_only_the_path_word_is_taken() {
        let (_dir, p) = places();
        for (given, taken) in [
            (&["groups"][..], &["--program", "groups"][..]),
            (
                &["--sample-data", "groups", "--check"],
                &["--sample-data", "--program", "groups", "--check"],
            ),
            (
                &["--frontend", "groups", "groups"],
                &["--frontend", "groups", "--program", "groups"],
            ),
        ] {
            assert_eq!(with_bare_word(&words(given), &p).unwrap(), words(taken));
        }
    }

    #[test]
    fn a_path_a_description_and_words_that_are_no_start_stay_as_they_are() {
        let (_dir, p) = places();
        for given in [
            &["./groups"][..],
            &["/usr/share/x"],
            &["groups/"],
            &["--description", "groups"],
            &["--program", "groups"],
            &["--frontend", "groups", "--extends", "x"],
            &["--version"],
            &["groups", "--no-such-option"],
            &[],
        ] {
            assert_eq!(with_bare_word(&words(given), &p).unwrap(), words(given));
        }
    }

    #[test]
    fn a_bare_word_without_a_package_is_given_back_and_a_bad_package_is_refused_as_before() {
        let (dir, p) = places();
        for word in ["nope", "scaffold.toml", "Groups", "..", ""] {
            assert_eq!(with_bare_word(&words(&[word]), &p).unwrap_err(), word);
        }
        let folder = dir.path().join("programs/groups");
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o777)).unwrap();
        let named = with_bare_word(&words(&["groups"]), &p).unwrap();
        let e = with_program(&named, &p).unwrap_err();
        assert!(e.contains("writable"), "{e}");
    }

    #[test]
    fn a_name_a_place_or_a_second_description_that_does_not_fit_is_refused() {
        let (dir, p) = places();
        for bad in ["../x", "a/b", "", "Groups", "nope"] {
            assert!(
                with_program(&words(&["--program", bad]), &p).is_err(),
                "{bad}"
            );
        }
        assert!(with_program(&words(&["--program"]), &p).is_err());
        assert!(with_program(&words(&["--program", "groups", "--description", "x"]), &p).is_err());
        // writable by others: not a system place
        let folder = dir.path().join("programs/groups");
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o777)).unwrap();
        let e = with_program(&words(&["--program", "groups"]), &p).unwrap_err();
        assert!(e.contains("writable"), "{e}");
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
        // a link in its place
        std::fs::remove_dir(&folder).unwrap();
        std::os::unix::fs::symlink("/tmp", &folder).unwrap();
        assert!(
            with_program(&words(&["--program", "groups"]), &p)
                .unwrap_err()
                .contains("symlink")
        );
    }
}
