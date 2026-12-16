//! Grouping rows and reducing a group to one number.
//!
//! Pattern: none (pure functions; each operation is an object of `spec::Aggregate`) — the grouping key is every channel that is
//! *not* aggregated, as in Vega-Lite.

use std::collections::HashMap;
use std::fmt::Write;

use super::cell::{Cell, Invalid};
use super::prepare::Datum;
use crate::spec::{Aggregate, Channel, ChannelDef, Encoding};

/// Group `rows` by the plain channels and reduce the aggregated ones; order of first appearance.
pub(super) fn group(enc: &Encoding, rows: Vec<Datum>) -> Vec<Datum> {
    let defs: Vec<Option<&ChannelDef>> = Channel::all().iter().map(|&c| enc.get(c)).collect();
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut groups: Vec<Vec<Datum>> = Vec::new();
    for row in rows {
        let mut key = String::new();
        for (cell, def) in row.cells.iter().zip(&defs) {
            if def.is_some_and(|d| d.aggregate.is_none()) {
                let _ = write!(key, "{cell:?}\u{1}");
            }
        }
        let slot = *index.entry(key).or_insert_with(|| {
            groups.push(Vec::new());
            groups.len() - 1
        });
        groups[slot].push(row);
    }
    groups
        .into_iter()
        .map(|g| {
            let mut out = g[0].clone();
            for (c, def) in defs.iter().enumerate() {
                if let Some(a) = def.and_then(|d| d.aggregate) {
                    out.cells[c] = reduce(a, g.iter().map(|d| &d.cells[c]), g.len());
                }
            }
            out
        })
        .collect()
}

/// One group's value: the operation reduces the valid numbers; a result that is no finite number is an overflow.
fn reduce<'a>(a: Aggregate, cells: impl Iterator<Item = &'a Cell>, n: usize) -> Cell {
    let v: Vec<f64> = cells.filter_map(Cell::num).collect();
    match a.object().reduce(&v, n) {
        Some(x) if x.is_finite() => Cell::Num(x),
        Some(_) => Cell::Invalid(Invalid::Overflow),
        None => Cell::Null,
    }
}
