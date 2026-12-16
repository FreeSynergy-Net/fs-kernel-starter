//! The sample data of the kit tests.
//!
//! Pattern: Object Mother – the items, heads and the two listings.

use std::collections::HashMap;

use fs_components_form::capability::{Edge, GroupKey, LinkKind, Listing};
use fs_components_form::component::ItemKey;
use fs_types::contract_name::CheckedName;
use fs_types::value_kind::{BasicKind, ValueKind, Written};
use fs_types::{BasicType, BasicValue, Reference, TimeSpan, TimeSpec};

pub fn item(name: &str) -> ItemKey {
    ItemKey::Record(Reference::parse(&format!("https://example.org/{name}")).expect("iri"))
}

pub fn head(text: &str) -> GroupKey {
    let kind = BasicKind::of(BasicType::Text).expect("text");
    GroupKey::new(Some(kind.check(&Written::new(text)).expect("text")))
}

pub fn day(text: &str) -> TimeSpan {
    let at = TimeSpec::parse(text).expect("day");
    TimeSpan::new(Some(at.clone()), Some(at), None).expect("span")
}

pub fn edge(from: &str, to: &str) -> Edge {
    Edge {
        from: item(from),
        to: item(to),
        kind: LinkKind::parse("depends-on").expect("word"),
    }
}

pub fn before() -> Listing {
    Listing::new(vec![item("a"), item("b"), item("c")])
        .grouped(
            vec![head("open"), head("done")],
            HashMap::from([(item("a"), head("open")), (item("b"), head("done"))]),
        )
        .timed(HashMap::from([(item("b"), day("2026-12-01"))]))
        .linked(vec![edge("a", "b")])
}

pub fn after() -> Listing {
    Listing::new(vec![item("b"), item("c")])
        .grouped(
            vec![head("done")],
            HashMap::from([(item("b"), head("done"))]),
        )
        .timed(HashMap::from([(item("b"), day("2026-12-02"))]))
        .linked(vec![edge("b", "c")])
}
