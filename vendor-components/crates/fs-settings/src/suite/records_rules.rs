//! Rules 1 to 7 of the suite `profile-records`: plain keeping, as [`crate::MemoryRecords`] does it.
//!
//! Pattern: Command (one object per rule, made by the macro `records_rule!`).

use fs_interfaces::module::{HiddenField, HiddenReason};

use super::codes::SuiteCode;
use super::records_check::{flat, is, records_rule, refused_with, tree, went};

const S: &str = "settings";

records_rule!(
    /// A tree of depth 2 comes back equal: ids, kinds, roles, order of children and values. A node with `hidden` or
    /// `more` is either kept as it is or refused, and then nothing changed.
    TreeComesBack,
    "records-tree",
    |r, _who| {
        went(r.put(S, tree("Arbeit")), 1)?;
        is(r.list(S), &vec![tree("Arbeit")], SuiteCode::WrongValue, 2)?;
        let mut part = tree("Arbeit");
        part.hidden = vec![HiddenField::new("a", HiddenReason::NoRight)];
        "next".clone_into(&mut part.more);
        let (now, before) = match r.put(S, part.clone()) {
            Ok(()) => (part, Some(tree("Arbeit"))),
            Err(_) => (tree("Arbeit"), None),
        };
        is(r.list(S), &vec![now], SuiteCode::WrongValue, 3)?;
        is(r.earlier(S, "Arbeit"), &before, SuiteCode::WrongValue, 4)?;
        is(r.lock_of(S, "Arbeit"), &None, SuiteCode::LockWrong, 5)
    }
);

records_rule!(
    /// A record, its earlier content and its lock of one subject are nothing under another.
    SubjectsApart,
    "records-subjects",
    |r, _who| {
        went(r.put(S, flat("A", "1")), 1)?;
        went(r.put(S, flat("A", "2")), 2)?;
        went(r.set_lock(S, "A", Some("why")), 3)?;
        is(r.list("run"), &Vec::new(), SuiteCode::WrongValue, 4)?;
        is(r.earlier("run", "A"), &None, SuiteCode::WrongValue, 5)?;
        is(r.lock_of("run", "A"), &None, SuiteCode::LockWrong, 6)?;
        went(r.put("run", flat("A", "other")), 7)?;
        is(r.list(S), &vec![flat("A", "2")], SuiteCode::WrongValue, 8)
    }
);

records_rule!(
    /// Names are keyed exactly: `Arbeit` and `arbeit` are two records, each with its own earlier content and lock.
    NamesExact,
    "records-names-exact",
    |r, _who| {
        went(r.put(S, flat("Arbeit", "big")), 1)?;
        went(r.put(S, flat("arbeit", "small")), 2)?;
        let mut all = went(r.list(S), 3)?;
        all.sort_by(|a, b| a.id.cmp(&b.id));
        let both = vec![flat("Arbeit", "big"), flat("arbeit", "small")];
        is(Ok(all), &both, SuiteCode::WrongValue, 4)?;
        is(r.earlier(S, "arbeit"), &None, SuiteCode::WrongValue, 5)?;
        went(r.set_lock(S, "Arbeit", Some("why")), 6)?;
        is(r.lock_of(S, "arbeit"), &None, SuiteCode::LockWrong, 7)?;
        went(r.remove(S, "arbeit"), 8)?;
        is(
            r.list(S),
            &vec![flat("Arbeit", "big")],
            SuiteCode::WrongValue,
            9,
        )
    }
);

records_rule!(
    /// No earlier content after the first `put`; after a second `put` it is the first content.
    EarlierAfterTwo,
    "records-earlier",
    |r, _who| {
        went(r.put(S, flat("A", "1")), 1)?;
        is(r.earlier(S, "A"), &None, SuiteCode::WrongValue, 2)?;
        went(r.put(S, flat("A", "2")), 3)?;
        is(
            r.earlier(S, "A"),
            &Some(flat("A", "1")),
            SuiteCode::WrongValue,
            4,
        )?;
        is(r.list(S), &vec![flat("A", "2")], SuiteCode::WrongValue, 5)
    }
);

records_rule!(
    /// One step only: after three `put`s the earlier content is the second one.
    EarlierOneStep,
    "records-earlier-one-step",
    |r, _who| {
        went(r.put(S, flat("A", "1")), 1)?;
        went(r.put(S, flat("A", "2")), 2)?;
        went(r.put(S, flat("A", "3")), 3)?;
        is(
            r.earlier(S, "A"),
            &Some(flat("A", "2")),
            SuiteCode::WrongValue,
            4,
        )
    }
);

records_rule!(
    /// A removed record is gone and readable as earlier content; removing an absent name changes nothing, and a `put`
    /// of a removed name keeps the removed content as earlier.
    RemoveKept,
    "records-remove",
    |r, _who| {
        went(r.put(S, flat("A", "1")), 1)?;
        went(r.put(S, flat("A", "2")), 2)?;
        went(r.put(S, flat("B", "b")), 3)?;
        went(r.remove(S, "A"), 4)?;
        is(r.list(S), &vec![flat("B", "b")], SuiteCode::WrongValue, 5)?;
        is(
            r.earlier(S, "A"),
            &Some(flat("A", "2")),
            SuiteCode::WrongValue,
            6,
        )?;
        went(r.remove(S, "A"), 7)?;
        went(r.remove(S, "never"), 8)?;
        is(r.list(S), &vec![flat("B", "b")], SuiteCode::WrongValue, 9)?;
        is(
            r.earlier(S, "A"),
            &Some(flat("A", "2")),
            SuiteCode::WrongValue,
            10,
        )?;
        is(r.earlier(S, "never"), &None, SuiteCode::WrongValue, 11)?;
        went(r.put(S, flat("A", "3")), 12)?;
        is(
            r.earlier(S, "A"),
            &Some(flat("A", "2")),
            SuiteCode::WrongValue,
            13,
        )
    }
);

records_rule!(
    /// A lock keeps its reason as written, outlives `remove` and is lifted by `None`; a blank reason is refused.
    LockKept,
    "records-lock",
    |r, _who| {
        let why = "  Prüfung läuft:\n \"Q4\"  ";
        went(r.put(S, flat("A", "1")), 1)?;
        is(r.lock_of(S, "A"), &None, SuiteCode::LockWrong, 2)?;
        went(r.set_lock(S, "A", Some("first")), 3)?;
        went(r.set_lock(S, "A", Some(why)), 4)?;
        is(
            r.lock_of(S, "A"),
            &Some(why.to_owned()),
            SuiteCode::LockWrong,
            5,
        )?;
        for blank in ["", "   ", "\n", "\t", " \r\n\t "] {
            refused_with(r.set_lock(S, "A", Some(blank)), &[400], 10)?;
            is(
                r.lock_of(S, "A"),
                &Some(why.to_owned()),
                SuiteCode::LockWrong,
                11,
            )?;
        }
        went(r.remove(S, "A"), 6)?;
        is(
            r.lock_of(S, "A"),
            &Some(why.to_owned()),
            SuiteCode::LockWrong,
            7,
        )?;
        went(r.set_lock(S, "A", None), 8)?;
        is(r.lock_of(S, "A"), &None, SuiteCode::LockWrong, 9)
    }
);
