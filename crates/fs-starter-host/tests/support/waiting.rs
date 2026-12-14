//! A module that waits for its owner, for the tests of `ready_refresh`: the fake module in the mode a test file asks for, and the sources over
//! it with a quick patience. One mode per test binary (the environment is set once, before the first service starts).
//!
//! Pattern: Fixture (the fake behind the waiting door of fs-rpc) + Test Data Builder (`patience`).

use std::time::{Duration, Instant};

use fs_forms_run::Records;
use fs_starter_host::sources::{HeldRecords, Patience, StarterSources};

use super::inproc::{InProc, commands_of, setup};

/// The module and its one form (`cards-in-columns`, the three cards of the strict fake). The name carries the test binary (`cards-ready-refresh-never`):
/// where the service socket is global (the Windows pipe), a service of the binary before, still idling, must not answer for this one.
pub fn module_name() -> String {
    let exe = std::env::current_exe().expect("the test binary");
    let stem = exe
        .file_stem()
        .expect("a name")
        .to_string_lossy()
        .into_owned();
    let stem = stem
        .rsplit_once('-')
        .map_or(stem.as_str(), |(name, _hash)| name);
    format!("cards-{}", stem.replace('_', "-"))
}

/// The version range a window of the module asks for.
pub fn range() -> String {
    format!("{}@>=0.1.0, <0.2.0", module_name())
}
const FORMS: &str = r#"[{"name":"cards-in-columns","version":"1.0","type":"Card","map":{"label":"title"},"fields":{"title":"text"}}]"#;

/// Quick asking: the first pause 20 ms, the longest 50 ms, and `deadline_ms` until the host stops asking.
pub fn patience(deadline_ms: u64) -> Patience {
    Patience {
        first: Duration::from_millis(20),
        longest: Duration::from_millis(50),
        deadline: Duration::from_millis(deadline_ms),
    }
}

/// The module as `mode` (`FAKE_MODE`) says; `extra` are more variables of the fake (`FAKE_LATE_MS`, `FAKE_REFUSE`).
pub fn module(mode: &str, extra: &[(&str, &str)], deadline_ms: u64) -> (InProc, StarterSources) {
    let s = setup(
        &module_name(),
        FORMS,
        &commands_of(&module_name(), "card.move"),
        5000,
    );
    // SAFETY: before the first service of this binary starts (`setup` only wrote the folder and the sources); one mode per test binary.
    unsafe {
        std::env::set_var("FAKE_MODE", mode);
        for (k, v) in extra {
            std::env::set_var(k, v);
        }
    }
    let sources = s.sources.clone().patient(patience(deadline_ms));
    (s, sources)
}

/// The rows the window shows now.
pub fn rows_of(w: &HeldRecords) -> usize {
    w.forms().iter().map(|f| f.rows.len()).sum()
}

/// Wait until `ok`, at most `limit`.
pub fn waits_within(what: &str, limit: Duration, ok: impl Fn() -> bool) {
    let began = Instant::now();
    while !ok() {
        assert!(began.elapsed() < limit, "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}
