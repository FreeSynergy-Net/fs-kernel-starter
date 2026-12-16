//! Helpers of the `profile-records` rules: the rule macro, the checks of one step and the nodes the rules keep.
//!
//! Pattern: Specification (small predicates) + a macro that makes a rule of an async body.

// `Refusal` is the one refusal type of the contract
#![allow(clippy::result_large_err)]

use fs_conformance::Coded;
use fs_interfaces::module::{Refusal, Value};
use fs_interfaces::object::{Keyed, Node};

use super::check::Checked;
use super::codes::{SuiteCode, keys};
use crate::profiles::KIND;

/// A rule: `records_rule!(Type, "id", |keeper, who| { ...; Ok(()) })`: a fresh keeper and the person of the fixture.
macro_rules! records_rule {
    ($(#[$doc:meta])* $t:ident, $id:literal, |$r:ident, $who:ident| $body:block) => {
        $(#[$doc])*
        pub(crate) struct $t;

        #[async_trait::async_trait(?Send)]
        impl<F: $crate::suite::ProfileRecordsFixture + ?Sized> fs_conformance::Rule<F> for $t {
            fn id(&self) -> fs_conformance::RuleId {
                fs_conformance::RuleId::new($id)
            }

            async fn check(&self, f: &mut F, _cx: &fs_conformance::Cx) -> fs_conformance::Verdict {
                async fn body(
                    $r: std::sync::Arc<dyn $crate::profiles::ProfileRecords>,
                    $who: &fs_interfaces::module::Context,
                ) -> $crate::suite::check::Checked $body
                let who = f.person();
                match body(f.fresh(), &who).await {
                    Ok(()) => fs_conformance::Verdict::Pass,
                    Err(code) => fs_conformance::Verdict::Fail(code.erase()),
                }
            }
        }
    };
}
pub(crate) use records_rule;

/// A failure at `step`.
pub(crate) fn fail(code: SuiteCode, step: u64) -> Coded<SuiteCode> {
    Coded::new(code).with_number(keys::STEP, step)
}

/// A step that must go through.
pub(crate) fn went<T>(r: Result<T, Refusal>, step: u64) -> Result<T, Coded<SuiteCode>> {
    r.map_err(|e| fail(SuiteCode::Refused, step).with_text(keys::CODE, e.kind().key()))
}

/// What was read must be what is expected.
pub(crate) fn is<T: PartialEq>(
    got: Result<T, Refusal>,
    want: &T,
    code: SuiteCode,
    step: u64,
) -> Checked {
    if &went(got, step)? == want {
        Ok(())
    } else {
        Err(fail(code, step))
    }
}

/// A step that must be refused with one of these statuses.
pub(crate) fn refused_with(r: Result<(), Refusal>, statuses: &[u16], step: u64) -> Checked {
    match r {
        Err(e) if statuses.contains(&e.status().code()) => Ok(()),
        Err(e) => Err(fail(SuiteCode::Refused, step).with_text(keys::CODE, e.kind().key())),
        Ok(()) => Err(fail(SuiteCode::NotRefused, step)),
    }
}

/// A flat profile `name` whose one value is `text`.
pub(crate) fn flat(name: &str, text: &str) -> Node {
    let mut node = Node::new(KIND, name);
    node.values = vec![Value::new("note", text)];
    node
}

/// A tree of depth 2 with two children and two grandchildren; nothing in it is in sorted order.
pub(crate) fn tree(name: &str) -> Node {
    let part = |kind: &str, id: &str, role: &str, children| {
        let mut node = Node::new(kind, id);
        role.clone_into(&mut node.role);
        node.values = vec![
            Value::new("z", id),
            Value::new("a", "Zürich\n\"2\""),
            Value::new("z", "3"),
        ];
        node.children = children;
        node
    };
    let low = vec![
        part("Leaf", "y", "member", Vec::new()),
        part("Leaf", "b", "part", Vec::new()),
    ];
    let mid = vec![
        part("Group", "x", "child", low),
        part("Group", "a", "member", Vec::new()),
    ];
    part(KIND, name, "", mid)
}
