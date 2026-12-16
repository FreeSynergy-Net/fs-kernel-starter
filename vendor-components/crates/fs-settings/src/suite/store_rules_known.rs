//! The rule `store-rules-known`: a store says whether it knows the person's program rules, and a "not known" from the
//! storage under it comes out as "not known".
//!
//! Pattern: Strategy (a rule written out, because its second half may be skipped: only a provider that can silence its
//! storage runs it).

use async_trait::async_trait;
use fs_conformance::{Coded, Cx, Need, Rule, RuleId, Verdict};

use super::StoreFixture;
use super::codes::{SuiteCode, keys};
use crate::known_rules::KnownRules;
use crate::program_rules::ProgramRules;

/// A store that keeps the rules answers `Known(program_rules())`; one that cannot know them answers `NotKnown` and the
/// empty set; a wrapper over a silent storage never claims to know.
pub(crate) struct RulesKnown;

#[async_trait(?Send)]
impl<F: StoreFixture + ?Sized> Rule<F> for RulesKnown {
    fn id(&self) -> RuleId {
        RuleId::new("store-rules-known")
    }

    async fn check(&self, f: &mut F, cx: &Cx) -> Verdict {
        let wrong = |step: u64| {
            Verdict::Fail(
                Coded::new(SuiteCode::RulesClaimed)
                    .with_number(keys::STEP, step)
                    .erase(),
            )
        };
        let s = f.fresh();
        if !f.knows_rules() {
            let silent = s.known_rules() == KnownRules::NotKnown
                && s.program_rules() == ProgramRules::default();
            return if silent { Verdict::Pass } else { wrong(1) };
        }
        if s.known_rules() != KnownRules::Known(s.program_rules()) {
            return wrong(2);
        }
        if !f.silence_rules(&*s) {
            return cx.missing(Need::new("fixture.silence-rules"));
        }
        if s.known_rules() != KnownRules::NotKnown {
            return wrong(3);
        }
        Verdict::Pass
    }
}
