//! The suite `profile-records` on `MemoryRecords`: 10 rules conformant; every bench mutant is caught by its rule.
//!
//! Pattern: Conformance test (the reference run of the suite and its proof).
#![cfg(feature = "conformance")]

use fs_conformance::{Options, prove, run};
use fs_settings::suite::{ProfileRecordsSuite, RecordsBench, records_bench_mutants};

#[allow(dead_code)] // the fixtures of the store tests; only `person` is used here
#[path = "support/profiles.rs"]
mod support;
use support::person;

#[tokio::test]
async fn memory_records_are_conformant() {
    let mut bench = RecordsBench::new(person());
    let report = run(&ProfileRecordsSuite, &mut bench, &Options::default()).await;
    assert!(report.is_conformant(), "{:?}", report.failures);
    assert_eq!((report.checked, report.skipped.len()), (10, 0));
}

#[tokio::test]
async fn prove_catches_every_mutant() {
    let fresh = || Box::new(RecordsBench::new(person()));
    let mutants = records_bench_mutants();
    let report = prove(&ProfileRecordsSuite, &fresh, &mutants, &Options::default()).await;
    assert!(report.is_proven(), "{:?}", report.failures);
    assert_eq!(report.caught.len(), 17);
}

/// Evidence per mutant: each one turns red the rule it names (printed with `--nocapture`).
#[tokio::test]
async fn each_mutant_is_red() {
    for mutant in records_bench_mutants() {
        let mut bench = RecordsBench::new(person());
        mutant.apply(&mut bench);
        let report = run(&ProfileRecordsSuite, &mut bench, &Options::default()).await;
        let red: Vec<&str> = report.failures.iter().map(|f| f.rule.as_str()).collect();
        println!(
            "RECORDS-MUTANT {} -> red: {}",
            mutant.id().as_str(),
            red.join(", ")
        );
        for need in mutant.must_fail() {
            assert!(red.contains(&need.as_str()), "{}", mutant.id().as_str());
        }
    }
}
