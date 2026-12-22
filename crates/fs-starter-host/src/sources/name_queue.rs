//! One worker that reads names in turn, so a list of many records is one read at a time and not one thread per name. A name whose
//! read failed goes to the back of the queue and is asked again, a bounded number of times; only then it is unreachable.
//!
//! Pattern: Active Object (the queue is the only way to the worker) + Retry with a bound (the numbers are data, [`Limits`]).

use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use fs_forms_run::{Coded, Referred};
use fs_kernel_interfaces::module::{Named, RecordId, TargetType};

use super::answer::Limits;
use super::starter::line;

/// The record a name is wanted of.
pub(super) type Wanted = (TargetType, RecordId);

/// How often a failed name is asked and how long the worker waits before it asks it again.
#[derive(Clone, Copy, Debug)]
pub(super) struct NamePatience {
    tries: u32,
    pause: Duration,
}

impl NamePatience {
    pub(super) fn of(limits: &Limits) -> Self {
        Self {
            tries: limits.name_tries,
            pause: limits.name_pause,
        }
    }
}

/// The queue of one worker. The worker ends when the queue is dropped and what was asked is answered.
pub(super) struct NameQueue {
    asked: Sender<Wanted>,
}

impl NameQueue {
    /// Start the worker: `read` answers one name, `answered` gets what stands for it at the end.
    pub(super) fn start(
        patience: NamePatience,
        read: impl Fn(&Wanted) -> Result<Named, Coded> + Send + 'static,
        answered: impl Fn(Wanted, Referred) + Send + 'static,
    ) -> Self {
        let (asked, jobs) = channel();
        std::thread::spawn(move || work(&jobs, patience, &read, &answered));
        Self { asked }
    }

    /// Read this name when its turn comes.
    pub(super) fn ask(&self, name: Wanted) {
        // the worker lives as long as this sender; a send that fails leaves the name pending, never a second thread
        let _ = self.asked.send(name);
    }
}

fn work(
    jobs: &Receiver<Wanted>,
    patience: NamePatience,
    read: &dyn Fn(&Wanted) -> Result<Named, Coded>,
    answered: &dyn Fn(Wanted, Referred),
) {
    // (the name, how often it was asked already)
    let mut waiting: VecDeque<(Wanted, u32)> = VecDeque::new();
    loop {
        if waiting.is_empty() {
            let Ok(first) = jobs.recv() else { return };
            waiting.push_back((first, 0));
        }
        // what was asked meanwhile joins at the back, so a retry never holds up the names that waited before it
        waiting.extend(jobs.try_iter().map(|name| (name, 0)));
        let Some((name, tried)) = waiting.pop_front() else {
            continue;
        };
        if tried > 0 {
            std::thread::sleep(patience.pause);
        }
        match read(&name) {
            Ok(named) => answered(name, Referred::Answer(named)),
            Err(code) => {
                eprintln!("fs-starter: {}", line(&code));
                if tried + 1 < patience.tries {
                    waiting.push_back((name, tried + 1));
                } else {
                    answered(name, Referred::Unreachable);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "name_queue_tests.rs"]
mod tests;
