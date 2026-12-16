//! The kit of the decision standard on every write rule of this crate.
//!
//! Pattern: Strategy – one [`Fixture`] that holds a rule and its samples.

use std::collections::BTreeMap;
use std::sync::Arc;

use fs_interfaces::object::{ProfileRef, ProfileSubject, Registry};
use fs_kernel_decision::kit::{
    Case, DecisionSuite, FAIL_CLOSED, Fixture, NOT_YET, Options, ReadySuite, run,
};
use fs_kernel_decision::{Decide, DecideAsync, Ready, Ruling, Why};
use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;
use fs_types::value_kind::Written;

use crate::codes::SettingCode;
use crate::declare::{Catalog, Declaration};
use crate::declared_kind::DeclaredKind;
use crate::known_rules::KnownRules;
use crate::lock::Lock;
use crate::names::{GroupId, SettingKey};
use crate::preset_rule::{PresetAsk, Shipped, ShippedReadOnly, SubjectKey};
use crate::profiles::{MemoryRecords, ProfileStore, SettingsSubject, ShippedProfiles};
use crate::program_rules::{ProgramRule, ProgramRules};
use crate::store::Instance;
use crate::value::{Kind, Raw, Value};
use crate::writable::Settled;
use crate::write_ask::{NewValue, WriteAsk, WriteScope};
use crate::write_rules::{Fit, FitsKind, LockHolds, ProgramMayOverride};

struct Bench<R, G, Y, N> {
    rule: R,
    cases: Vec<Case<G, Y, N>>,
    unreadable: Option<G>,
}

impl<R, G, Y, N> Fixture for Bench<R, G, Y, N>
where
    R: DecideAsync<G, Yes = Y, No = N>,
    Y: Clone + std::fmt::Debug + PartialEq + Send + Sync,
    N: Why + Clone + PartialEq,
{
    type Given = G;
    type Yes = Y;
    type No = N;
    type Rule = R;

    fn rule(&self) -> &R {
        &self.rule
    }

    fn cases(&self) -> &[Case<G, Y, N>] {
        &self.cases
    }

    fn unreadable(&self) -> Option<&G> {
        self.unreadable.as_ref()
    }

    fn writes(&self) -> usize {
        0
    }
}

fn leak<T>(value: T) -> &'static T {
    Box::leak(Box::new(value))
}

fn key(text: &str) -> &'static SettingKey {
    leak(SettingKey::parse(text).unwrap())
}

fn own() -> &'static WriteScope {
    leak(WriteScope::Program(
        crate::names::ProgramName::new("demo").unwrap(),
    ))
}

fn declared(key: &SettingKey) -> &'static Declaration {
    leak(Declaration::new(
        key.clone(),
        Kind::Whole { min: 1, max: 7 },
        Value::Whole(1),
        GroupId::new("calendar").unwrap(),
    ))
}

fn set(key: &'static SettingKey, text: &str) -> WriteAsk<'static> {
    WriteAsk::change(key, own(), NewValue::Set(leak(Written::new(text))))
}

fn case<G, Y, N>(given: G, promised: Ruling<Y, N>) -> Case<G, Y, N> {
    Case { given, promised }
}

/// What `rule` says: for a reason whose object only the rule can make.
fn answered<'a, R: Decide<WriteAsk<'a>>>(
    rule: &R,
    given: WriteAsk<'a>,
) -> Case<WriteAsk<'a>, R::Yes, R::No> {
    let promised = rule.decide(&given);
    Case { given, promised }
}

#[tokio::test]
async fn lock_holds() {
    let style = key("fs.shell.style");
    let free = key("fs.shell.scheme");
    let mut locks = BTreeMap::new();
    locks.insert(
        style.clone(),
        Lock {
            reason: "house".to_owned(),
            locked_by: "admin".to_owned(),
            locked_at: crate::system_clock(),
        },
    );
    let instance = leak(Instance {
        locks,
        ..Instance::default()
    });
    let rule = LockHolds::new(instance);
    let cases = vec![
        case(WriteAsk::state(free, own()), Ruling::Yes(())),
        answered(&rule, WriteAsk::state(style, own())),
    ];
    assert!(matches!(cases[1].promised, Ruling::No(_)));
    let mut bench = Bench {
        rule: Ready(rule),
        cases,
        unreadable: None,
    };
    let options = Options {
        skip: vec![FAIL_CLOSED, NOT_YET],
        ..Options::default()
    };
    let report = run(&ReadySuite, &mut bench, &options).await;
    assert!(report.is_conformant(), "{:?}", report.failures);
}

#[tokio::test]
async fn program_may_override() {
    let week = key("program.demo.week-start");
    let rules = leak(KnownRules::Known(
        ProgramRules::default().with(week.clone(), ProgramRule::GlobalOnly),
    ));
    let rule = ProgramMayOverride::new(rules, declared(week));
    let cases = vec![
        case(
            WriteAsk::state(week, leak(WriteScope::Global)),
            Ruling::Yes(()),
        ),
        answered(&rule, WriteAsk::state(week, own())),
    ];
    assert!(matches!(cases[1].promised, Ruling::No(_)));
    let mut bench = Bench {
        rule: Ready(rule),
        cases,
        unreadable: Some(WriteAsk::state(key("program.demo.other"), own())),
    };
    let options = Options {
        skip: vec![NOT_YET],
        ..Options::default()
    };
    let report = run(&ReadySuite, &mut bench, &options).await;
    assert!(report.is_conformant(), "{:?}", report.failures);
}

/// Rules that are not known: global yes, the program change no, with its own code.
#[tokio::test]
async fn program_may_override_not_known() {
    let week = key("program.demo.week-start");
    let rule = ProgramMayOverride::new(leak(KnownRules::NotKnown), declared(week));
    let cases = vec![
        case(
            WriteAsk::state(week, leak(WriteScope::Global)),
            Ruling::Yes(()),
        ),
        answered(&rule, WriteAsk::state(week, own())),
    ];
    let Ruling::No(no) = &cases[1].promised else {
        panic!("not knowing is never a yes");
    };
    assert_eq!(no.code().as_str(), "settings.rules-not-known");
    let mut bench = Bench {
        rule: Ready(rule),
        cases,
        unreadable: Some(WriteAsk::state(key("program.demo.other"), own())),
    };
    let options = Options {
        skip: vec![NOT_YET],
        ..Options::default()
    };
    let report = run(&ReadySuite, &mut bench, &options).await;
    assert!(report.is_conformant(), "{:?}", report.failures);
}

/// A floor is known without the store: it is named as what it is, also while the rules are not known.
#[test]
fn the_floor_holds_while_rules_are_not_known() {
    let week = key("program.demo.week-start");
    let floored = leak(declared(week).clone().global_by_nature());
    let rule = ProgramMayOverride::new(leak(KnownRules::NotKnown), floored);
    let Ruling::No(no) = rule.decide(&WriteAsk::state(week, own())) else {
        panic!("a floor is a no");
    };
    assert_eq!(no.code().as_str(), "settings.global-only");
}

#[tokio::test]
async fn fits_kind() {
    let week = key("program.demo.week-start");
    let kind: &'static DeclaredKind = &declared(week).kind;
    let rule = FitsKind::new(kind);
    let fit = |s: Settled| Fit::from(()).and(Fit::of(s));
    let cases = vec![
        case(set(week, "3"), Ruling::Yes(fit(Settled::Set(Raw::Int(3))))),
        case(
            WriteAsk::change(week, own(), NewValue::Reset),
            Ruling::Yes(fit(Settled::Reset)),
        ),
        case(WriteAsk::state(week, own()), Ruling::Yes(Fit::from(()))),
        answered(&rule, set(week, "9")),
    ];
    let Ruling::No(no) = &cases[3].promised else {
        panic!("9 is out of range");
    };
    assert_eq!(
        (no.problem(), no.code),
        (TypeProblem::OutOfRange, SettingCode::OutOfRange)
    );
    let mut bench = Bench {
        rule: Ready(rule),
        cases,
        unreadable: None,
    };
    let options = Options {
        skip: vec![FAIL_CLOSED, NOT_YET],
        ..Options::default()
    };
    let report = run(&ReadySuite, &mut bench, &options).await;
    assert!(report.is_conformant(), "{:?}", report.failures);
}

struct Ships;

impl ShippedProfiles for Ships {
    fn read(&self) -> Result<Vec<fs_interfaces::object::Node>, fs_interfaces::module::Refusal> {
        let mut node = fs_interfaces::object::Node::default();
        node.id = "work".to_owned();
        Ok(vec![node])
    }
}

#[tokio::test]
async fn shipped_read_only() {
    let mut subjects: Registry<dyn ProfileSubject> = Registry::default();
    subjects
        .register(Box::new(SettingsSubject::new(
            Catalog::new(),
            Arc::new(Ships),
        )))
        .unwrap();
    let store = leak(ProfileStore::new(
        subjects,
        Arc::new(MemoryRecords::default()),
    ));
    let subject = leak(SubjectKey::parse("settings").unwrap());
    let work = leak(ProfileRef::named("work").unwrap());
    let mine = leak(ProfileRef::named("mine").unwrap());
    let rule = ShippedReadOnly::new(store);
    let asked = PresetAsk::new(subject, work);
    let no: Ruling<(), Shipped> = rule.decide_async(&asked).await;
    assert!(matches!(no, Ruling::No(_)));
    let bench = Bench {
        rule,
        cases: vec![
            case(PresetAsk::new(subject, mine), Ruling::Yes(())),
            case(asked, no),
        ],
        unreadable: Some(PresetAsk::new(
            leak(SubjectKey::parse("nobody").unwrap()),
            mine,
        )),
    };
    let mut bench = bench;
    let options = Options {
        skip: vec![NOT_YET],
        ..Options::default()
    };
    let report = run(&DecisionSuite, &mut bench, &options).await;
    assert!(report.is_conformant(), "{:?}", report.failures);
}
