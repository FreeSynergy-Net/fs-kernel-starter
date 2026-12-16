//! The bench mutants of the suite `profile-records`: a wrong keeper each, and the rule that must catch it
//! (`fs_conformance::prove`).
//!
//! Pattern: Strategy (`Mutant<RecordsBench>`; the fault object is put into the bench).

use std::sync::Arc;

use fs_conformance::{Applied, Mutant, MutantId, RuleId};

use super::records_bench::{RecordsBench, RecordsFault};
use super::records_faults as f;
use super::records_faults_edges as e;

struct RecordsMutant {
    id: &'static str,
    fault: Arc<dyn RecordsFault>,
    must_fail: &'static [&'static str],
}

impl Mutant<RecordsBench> for RecordsMutant {
    fn id(&self) -> MutantId {
        MutantId::new(self.id)
    }

    fn must_fail(&self) -> Vec<RuleId> {
        self.must_fail.iter().map(|r| RuleId::new(r)).collect()
    }

    fn apply(&self, bench: &mut RecordsBench) -> Applied {
        bench.set_fault(self.fault.clone());
        Applied::Yes
    }
}

fn mutant(
    id: &'static str,
    fault: impl RecordsFault + 'static,
    must_fail: &'static [&'static str],
) -> Box<dyn Mutant<RecordsBench>> {
    Box::new(RecordsMutant {
        id,
        fault: Arc::new(fault),
        must_fail,
    })
}

/// The mutants, at least one per rule (ids `records-bench.<name>`).
#[must_use]
pub fn records_bench_mutants() -> Vec<Box<dyn Mutant<RecordsBench>>> {
    const TREE: &[&str] = &["records-tree"];
    const REMOVE: &[&str] = &["records-remove"];
    const LOCK: &[&str] = &["records-lock"];
    vec![
        mutant("records-bench.tree-cut", f::TreeCut, TREE),
        mutant("records-bench.values-sorted", f::ValuesSorted, TREE),
        mutant(
            "records-bench.subjects-shared",
            f::SubjectsShared,
            &["records-subjects"],
        ),
        mutant(
            "records-bench.names-folded",
            f::NamesFolded,
            &["records-names-exact"],
        ),
        mutant(
            "records-bench.earlier-is-now",
            f::EarlierIsNow,
            &["records-earlier"],
        ),
        mutant(
            "records-bench.earlier-lost",
            f::EarlierLost,
            &["records-earlier", "records-shipped-not-brought-back"],
        ),
        mutant(
            "records-bench.earlier-sticks",
            f::EarlierSticks::default(),
            &["records-earlier-one-step"],
        ),
        mutant("records-bench.remove-ignored", f::RemoveIgnored, REMOVE),
        mutant(
            "records-bench.absent-remove-writes",
            f::AbsentRemoveWrites,
            REMOVE,
        ),
        mutant(
            "records-bench.lock-goes-with-record",
            f::LockGoesWithRecord,
            LOCK,
        ),
        mutant("records-bench.reason-trimmed", f::ReasonTrimmed, LOCK),
        mutant("records-bench.unlock-ignored", f::UnlockIgnored, LOCK),
        mutant(
            "records-bench.reads-change",
            f::ReadsChange::default(),
            &["records-shipped-not-written"],
        ),
        mutant(
            "records-bench.keeper-judges",
            f::KeeperJudges,
            &["records-shipped-shadows"],
        ),
        mutant(
            "records-bench.put-absent-clears-earlier",
            e::PutAbsentClearsEarlier::default(),
            REMOVE,
        ),
        mutant(
            "records-bench.blank-reason-accepted",
            e::BlankReasonAccepted,
            LOCK,
        ),
        mutant("records-bench.part-stripped", e::PartStripped, TREE),
    ]
}
