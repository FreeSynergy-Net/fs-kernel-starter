//! The same package from a directory and from bytes: the same words, and a broken file is the same error.
//! Pattern: none (test). The data is the output of `fs-release pack-texts` (see `tests/data/README.md`).

use std::path::{Path, PathBuf};

use fs_components_mf2::{DateDir, LoadError, Mf2Texts, PackedBytes};
use fs_components_words::{Args, Locale, Words};

fn packed() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/packed")
}

/// The files of the package, as a linked module would carry them.
fn files() -> Vec<(String, Vec<u8>)> {
    std::fs::read_dir(packed())
        .unwrap()
        .flatten()
        .filter(|e| e.path().is_file())
        .map(|e| {
            let name = e.file_name().into_string().unwrap();
            (name, std::fs::read(e.path()).unwrap())
        })
        .collect()
}

fn from_bytes(files: &[(String, Vec<u8>)], locale: &Locale) -> Result<Mf2Texts, LoadError> {
    let pairs: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(n, b)| (n.as_str(), b.as_slice()))
        .collect();
    Mf2Texts::from_files(&PackedBytes::new(&pairs), locale, &DateDir::new(packed()))
}

fn everything(texts: &Mf2Texts) -> Vec<String> {
    let then = 1_795_694_700;
    let args = Args::new()
        .text("name", "A")
        .count("n", 3)
        .date("when", then)
        .date("d", then)
        .time("t", then % 86_400);
    ["hello", "files", "at", "day", "clock", "nothing-here"]
        .iter()
        .map(|id| texts.say(&(*id).into(), &args).text().to_owned())
        .collect()
}

#[test]
fn a_directory_and_its_bytes_say_the_same() {
    for tag in ["de", "de-AT", "en", "fr", "sv"] {
        let locale = Locale::parse(tag).unwrap();
        let dir = Mf2Texts::from_packed(&packed(), &locale, &DateDir::new(packed())).unwrap();
        let bytes = from_bytes(&files(), &locale).unwrap();
        assert_eq!(everything(&dir), everything(&bytes), "{tag}");
    }
}

/// Writes `files` to a fresh directory, loads both ways and returns the two error texts, the directory prefix removed.
fn errors(name: &str, files: &[(String, Vec<u8>)]) -> (String, String) {
    let dir = std::env::temp_dir().join(format!("fs-mf2-bytes-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (n, b) in files {
        std::fs::write(dir.join(n), b).unwrap();
    }
    let de = Locale::parse("de").unwrap();
    let a = Mf2Texts::from_packed(&dir, &de, &DateDir::new(packed()))
        .err()
        .expect("directory fails");
    let b = from_bytes(files, &de).err().expect("bytes fail");
    assert_eq!(
        std::mem::discriminant(&a),
        std::mem::discriminant(&b),
        "{a} / {b}"
    );
    let prefix = format!("{}{}", dir.display(), std::path::MAIN_SEPARATOR);
    let _ = std::fs::remove_dir_all(&dir);
    (a.to_string().replace(&prefix, ""), b.to_string())
}

#[test]
fn a_broken_file_is_the_same_error_both_ways() {
    let mut cut = files();
    for (n, b) in &mut cut {
        if n == "manifest.mf2m" {
            b.truncate(b.len() - 3);
        }
    }
    let (a, b) = errors("manifest", &cut);
    assert_eq!(a, b);
    assert!(a.starts_with("damaged manifest: "), "{a}");

    let mut bad = files();
    for (n, b) in &mut bad {
        if n.starts_with("de.") {
            *b = b"not a catalog".to_vec();
        }
    }
    let (a, b) = errors("catalog", &bad);
    assert_eq!(a, b);
    assert!(a.starts_with("damaged catalog: de."), "{a}");

    let mut alone = files();
    alone.retain(|(n, _)| n == "manifest.mf2m");
    let (a, b) = errors("no-language", &alone);
    assert_eq!(a, b);

    // No manifest: both are `Read`; the reason after the file name is the system's on disk.
    let (a, b) = errors("no-manifest", &[]);
    assert!(a.starts_with("cannot read manifest.mf2m: "), "{a}");
    assert!(b.starts_with("cannot read manifest.mf2m: "), "{b}");
}
