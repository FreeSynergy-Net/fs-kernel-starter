//! The cell state machine, the typed values and the two events.
//!
//! Pattern: none — tests only.

use std::sync::{Arc, Mutex};

use fs_types::{
    CheckedName, Decimal, Measure, ObjectId, PartName, RecordIssue, RecordProblem, Revision,
    UnitRef,
};

use super::*;
use crate::Kind;
use crate::measure::UnitList;
use crate::view::{KeysAsText, Look, Say};
use fs_components_styles::StyleId;

#[derive(Default)]
struct Log(Mutex<(Vec<CellEdited>, usize)>);

impl TableEvents for Log {
    fn cell_edited(&self, event: CellEdited) {
        self.0.lock().unwrap().0.push(event);
    }
    fn row_add_requested(&self, _: RowAddRequested) {
        self.0.lock().unwrap().1 += 1;
    }
}

fn name(s: &str) -> PartName {
    PartName::parse(s).unwrap()
}

fn row(n: u8) -> RowRef {
    RowRef::of(ObjectId([n; 16]))
}

fn at(revision: u64) -> CellAt {
    CellAt {
        row: row(1),
        field: name("title"),
        revision: Revision(revision),
    }
}

fn text(s: &str) -> CellValue {
    CellValue::Kind(KindValue::new(Kind::Multiline, s.to_owned()))
}

#[test]
fn display_edit_commit_says_one_event_with_the_revision() {
    let mut cell = CellState::new(true);
    assert_eq!(cell.phase(), Phase::Display);
    assert!(
        cell.commit(&at(3), text("x")).is_none(),
        "nothing to commit in display"
    );
    assert!(cell.begin_edit());
    assert_eq!(cell.phase(), Phase::Edit);
    let event = cell.commit(&at(3), text("Dune")).unwrap();
    assert_eq!(
        (event.row, event.field.to_string(), event.expect),
        (row(1), "title".into(), Revision(3))
    );
    assert_eq!(event.value, text("Dune"));
    assert_eq!(cell.phase(), Phase::Display);
    assert!(
        cell.commit(&at(3), text("again")).is_none(),
        "one commit, one event"
    );
}

#[test]
fn cancel_says_nothing_and_a_read_only_cell_never_edits() {
    let mut cell = CellState::new(true);
    cell.begin_edit();
    cell.cancel();
    assert_eq!(cell.phase(), Phase::Display);
    assert!(cell.commit(&at(1), text("x")).is_none());
    let mut fixed = CellState::new(false);
    assert!(!fixed.begin_edit());
    assert_eq!(fixed.phase(), Phase::Display);
}

#[test]
fn a_refusal_shows_until_the_next_edit_and_only_for_its_field() {
    let mut cell = CellState::new(true);
    let issue = RecordIssue::new("title", 0, RecordProblem::Missing);
    assert!(!cell.refuse(&name("author"), issue.clone()));
    assert!(cell.refuse(&name("title"), issue));
    assert_eq!(cell.refusal().unwrap().key(), "table.refusal.missing");
    assert!(cell.begin_edit());
    assert!(cell.refusal().is_none());
}

#[test]
fn the_row_reference_is_the_record_and_nothing_else() {
    assert_eq!(row(7).record(), ObjectId([7; 16]));
    assert_ne!(row(1), row(2));
}

fn eur_units() -> Arc<UnitList> {
    Arc::new(UnitList::new(vec![UnitRef::currency("EUR").unwrap()]))
}

fn table(log: &Arc<Log>) -> EditableTable {
    let columns = vec![
        EditColumn {
            field: name("title"),
            label: "col.title".into(),
            kind: Arc::new(TextCell(Kind::Multiline)),
        },
        EditColumn {
            field: name("price"),
            label: "col.price".into(),
            kind: Arc::new(MeasureCell(eur_units())),
        },
        EditColumn {
            field: name("id"),
            label: "col.id".into(),
            kind: Arc::new(ReadOnlyCell(Arc::new(TextCell(Kind::Multiline)))),
        },
    ];
    let price = Measure::new(
        Decimal::parse("12.50").unwrap(),
        UnitRef::currency("EUR").unwrap(),
    );
    let rows = vec![EditRow {
        row: row(1),
        revision: Revision(4),
        cells: vec![
            Some(text("Dune")),
            Some(CellValue::Measure(price)),
            Some(text("b-1")),
        ],
    }];
    let events: Arc<dyn TableEvents> = Arc::clone(log) as Arc<dyn TableEvents>;
    let say: Arc<dyn Say> = Arc::new(KeysAsText);
    EditableTable::new(columns, rows, events, Look::new(StyleId::Admin, false), say)
}

#[test]
fn text_and_measure_round_trip_through_the_input() {
    let log = Arc::new(Log::default());
    let t = table(&log);
    assert!(t.begin_edit(row(1), 0));
    assert!(t.commit(row(1), 0));
    assert!(t.begin_edit(row(1), 1));
    assert!(t.commit(row(1), 1));
    let sent = log.0.lock().unwrap().0.clone();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].value, text("Dune"));
    assert_eq!(sent[0].expect, Revision(4));
    let CellValue::Measure(m) = &sent[1].value else {
        panic!("a measure column says a measure")
    };
    assert_eq!(m.to_parts(), ("12.50".to_owned(), "iso4217:EUR".to_owned()));
    assert_eq!(sent[1].field.to_string(), "price");
}

#[test]
fn the_read_only_column_stays_display_and_a_refusal_comes_back_per_cell() {
    let log = Arc::new(Log::default());
    let t = table(&log);
    assert!(!t.begin_edit(row(1), 2));
    assert_eq!(t.phase(row(1), 2), Phase::Display);
    assert!(t.refuse(
        row(1),
        &RecordIssue::new("price", 0, RecordProblem::ReadOnly)
    ));
    assert_eq!(
        t.refusal_key(row(1), 1).as_deref(),
        Some("table.refusal.read-only")
    );
    assert!(t.begin_edit(row(1), 1));
    assert_eq!(t.refusal_key(row(1), 1), None);
    t.cancel(row(1), 1);
    assert_eq!(log.0.lock().unwrap().0.len(), 0);
}

#[test]
fn the_add_row_row_says_row_add_requested_without_values() {
    let log = Arc::new(Log::default());
    table(&log).add_row();
    assert_eq!(log.0.lock().unwrap().1, 1);
}

/// A `Say` of a language that writes `12,50`.
struct German;

impl Say for German {
    fn say(&self, key: &str) -> String {
        key.to_owned()
    }
    fn number_format(&self) -> crate::NumberFormat {
        crate::NumberFormat::new(',', Some('.'))
    }
}

#[test]
fn the_measure_cell_sends_the_same_decimal_in_every_language() {
    let mut sent = Vec::new();
    for say in [
        Arc::new(KeysAsText) as Arc<dyn Say>,
        Arc::new(German) as Arc<dyn Say>,
    ] {
        let log = Arc::new(Log::default());
        let events: Arc<dyn TableEvents> = Arc::clone(&log) as Arc<dyn TableEvents>;
        let units = Arc::new(UnitList::new(vec![UnitRef::currency("EUR").unwrap()]));
        let columns = vec![EditColumn {
            field: name("price"),
            label: "col.price".into(),
            kind: Arc::new(MeasureCell(units)),
        }];
        let rows = vec![EditRow {
            row: row(1),
            revision: Revision(1),
            cells: vec![Some(CellValue::Measure(Measure::new(
                Decimal::parse("12.50").unwrap(),
                UnitRef::currency("EUR").unwrap(),
            )))],
        }];
        let t = EditableTable::new(columns, rows, events, Look::new(StyleId::Admin, false), say);
        assert!(t.begin_edit(row(1), 0));
        assert!(t.commit(row(1), 0));
        sent.push(log.0.lock().unwrap().0[0].value.clone());
    }
    assert_eq!(sent[0], sent[1]);
}
