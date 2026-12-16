//! The table of §3.1, row by row, on an element that holds only its `States`.
//!
//! Pattern: Test Double (Stub) – the element is only its states, the reasons are only their codes.

use fs_components_form::component::Mounted;
use fs_components_form::state::{Holding, StateName, States};
use fs_kernel_decision::{ProblemKind, ReasonCode, Reasons, Ruling, Status, Why};
use fs_kernel_registry::Keyed;
use fs_settings::{EntryRuling, REASON_CODES, SettingWhy};
use fs_types::contract_name::CheckedName;

use super::{ASPECTS, HasState, TellStates};

struct Element(States);

impl Mounted for Element {}

impl HasState for Element {
    fn states(&self) -> &States {
        &self.0
    }
}

struct Forbidden;

impl Keyed for Forbidden {
    fn key(&self) -> &'static str {
        "forbidden"
    }
}

impl ProblemKind for Forbidden {
    fn status(&self) -> Status {
        Status::fixed(403)
    }
}

struct Code(&'static str);

impl std::fmt::Debug for Code {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

impl Why for Code {
    fn kind(&self) -> &'static dyn ProblemKind {
        &Forbidden
    }

    fn code(&self) -> ReasonCode {
        ReasonCode::fixed(self.0)
    }
}

fn held(ruling: Ruling<(), Reasons<SettingWhy>>) -> Vec<&'static str> {
    let element = Element(States::new());
    let _ = EntryRuling::new(ruling).tell_states(&element);
    [
        "hidden", "locked", "disabled", "readonly", "invalid", "busy",
    ]
    .into_iter()
    .filter(|word| {
        let name = StateName::parse(word).expect("a word of the contract");
        !matches!(element.holds(&name), Holding::No)
    })
    .collect()
}

fn no(code: &'static str) -> Ruling<(), Reasons<SettingWhy>> {
    Ruling::No(Reasons::one(SettingWhy::new(Code(code))))
}

#[test]
fn every_row_of_the_table() {
    assert_eq!(held(Ruling::Yes(())), Vec::<&str>::new());
    assert_eq!(held(no("settings.locked")), ["locked"]);
    assert_eq!(held(no("settings.global-only")), ["readonly"]);
    assert_eq!(held(no("settings.rules-not-known")), ["readonly"]);
    assert_eq!(held(no("settings.shipped")), ["readonly"]);
    assert_eq!(held(no("settings.does-not-fit")), ["invalid"]);
    assert_eq!(held(no("settings.some-new-rule")), ["readonly"]);
    // `hidden` is there; a hidden element is never `disabled`
    let nobody = held(Ruling::Nothing);
    assert!(nobody.contains(&"hidden") && !nobody.contains(&"disabled"));
}

#[test]
fn the_table_lists_exactly_the_codes_of_fs_settings() {
    let mut listed: Vec<ReasonCode> = ASPECTS.iter().map(|(code, _)| code.clone()).collect();
    let mut known = REASON_CODES.to_vec();
    listed.sort();
    known.sort();
    assert_eq!(listed, known, "a code is missing in the table or unknown");
}
