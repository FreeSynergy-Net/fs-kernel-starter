//! The suite `profile-records`: its id and its ten rules in order.
//!
//! Pattern: Template Method - one fixed list of rules; the fixture fills in the implementation under test (as suite `store`).

use fs_conformance::{Rule, Suite, SuiteId};

/// The suite `profile-records`: what every [`crate::ProfileRecords`] keeps (rules 1 to 7), and that shipped profiles stay
/// untouchable through a [`crate::ProfileStore`] built over it (rules 8 to 10).
#[derive(Clone, Copy, Debug, Default)]
pub struct ProfileRecordsSuite;

impl<F: super::ProfileRecordsFixture + ?Sized> Suite<F> for ProfileRecordsSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("profile-records")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        use super::records_rules as r;
        use super::records_rules_shipped as s;
        vec![
            Box::new(r::TreeComesBack),
            Box::new(r::SubjectsApart),
            Box::new(r::NamesExact),
            Box::new(r::EarlierAfterTwo),
            Box::new(r::EarlierOneStep),
            Box::new(r::RemoveKept),
            Box::new(r::LockKept),
            Box::new(s::ShippedNotWritten),
            Box::new(s::ShippedShadows),
            Box::new(s::ShippedNotBroughtBack),
        ]
    }
}
