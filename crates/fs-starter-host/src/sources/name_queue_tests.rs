//! The worker of the names: in turn on one thread, a failed name asked again a bounded number of times.
//!
//! Pattern: Characterization test with a made-up read.

use std::collections::HashSet;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::thread::ThreadId;

use super::*;

fn wanted(name: &str) -> Wanted {
    (
        TargetType::parse("Package").unwrap(),
        RecordId::parse(name).unwrap(),
    )
}

fn patience(tries: u32) -> NamePatience {
    NamePatience {
        tries,
        pause: Duration::from_millis(1),
    }
}

/// Every read as (name, thread), and every final answer, of a queue whose read fails the first `fails` times for `bad`.
type Seen = Arc<Mutex<Vec<(String, ThreadId)>>>;

fn run(tries: u32, fails: usize, names: &[&str]) -> (Vec<(String, Referred)>, Seen) {
    let reads: Seen = Arc::default();
    let log = Arc::clone(&reads);
    let (send, got) = channel();
    let queue = NameQueue::start(
        patience(tries),
        move |(_, id)| {
            let mut log = log.lock().unwrap();
            log.push((id.as_str().to_owned(), std::thread::current().id()));
            let asked = log.iter().filter(|(n, _)| n == id.as_str()).count();
            if id.as_str() == "bad" && asked <= fails {
                Err(Coded::new("host-notice-data-unreachable"))
            } else {
                Ok(Named::shown(id.as_str()))
            }
        },
        move |(_, id), answer| send.send((id.as_str().to_owned(), answer)).unwrap(),
    );
    for name in names {
        queue.ask(wanted(name));
    }
    drop(queue);
    (got.iter().collect(), reads)
}

#[test]
fn many_names_are_read_by_one_worker() {
    let names: Vec<String> = (0..50).map(|n| format!("fs-{n}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let (answers, reads) = run(3, 0, &names);
    assert_eq!(answers.len(), 50);
    let threads: HashSet<ThreadId> = reads.lock().unwrap().iter().map(|(_, t)| *t).collect();
    assert_eq!(threads.len(), 1);
}

#[test]
fn a_failed_name_is_asked_again_and_then_answers() {
    let (answers, reads) = run(3, 2, &["bad", "good"]);
    assert_eq!(reads.lock().unwrap().len(), 4);
    assert!(answers.contains(&("bad".to_owned(), Referred::Answer(Named::shown("bad")))));
}

#[test]
fn a_name_that_keeps_failing_is_unreachable_after_the_bound() {
    let (answers, reads) = run(3, usize::MAX, &["bad"]);
    assert_eq!(reads.lock().unwrap().len(), 3);
    assert_eq!(answers, [("bad".to_owned(), Referred::Unreachable)]);
}
