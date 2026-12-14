//! A module that waits for its owner ("me" is not made yet) answers every read with an empty page that carries the notice `not-set-up-yet`
//! and says level 1, so nothing ever tells the window "now it is ready". The host does it: when a read says the module waits ([`Standing`]),
//! ONE bounded task per module asks again with a backoff ([`Patience`], data) and, when the module answers without the notice, counts a
//! change on the counter of every window that read it (the counter forms already compares: the window then reads again by its own road) and
//! wakes the repaint. At the deadline the task stops and says `source-still-waiting` once; the window is never held back by it, and what a
//! read returns to the window is not changed (still the empty page).
//!
//! Pattern: Observer (the windows of the module are the subscribers of ONE task, told once when it is ready) + Retry with Backoff (the
//! pauses are data) + Registry (one live task per module).

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use fs_forms_run::{BlincRepaint, ChangeCounter, Repaint};
use fs_rpc::Backoff;

use super::entries::Wire;
use super::known::Known;
use super::patience::Patience;
use super::starter::StarterSources;

/// A window that wants to be told: its change counter, and the wake of its repaint (always counted first, then woken).
pub(super) struct Subscriber {
    counter: ChangeCounter,
    repaint: Arc<dyn Repaint>,
    /// Reads the forms of the module again into the window's records (nothing in the window does it when the counter grows).
    refresh: Arc<dyn Fn() + Send + Sync>,
}

impl Subscriber {
    /// A window with this counter, woken the way a window of the program is (`BlincRepaint`).
    pub(super) fn of(counter: &ChangeCounter, refresh: Arc<dyn Fn() + Send + Sync>) -> Self {
        Self::with(counter, Arc::new(BlincRepaint)).refreshing(refresh)
    }

    /// The same window, its records read again by `refresh` when it is told (before the count).
    pub(super) fn refreshing(mut self, refresh: Arc<dyn Fn() + Send + Sync>) -> Self {
        self.refresh = refresh;
        self
    }

    /// A window with this counter and this wake.
    pub(super) fn with(counter: &ChangeCounter, repaint: Arc<dyn Repaint>) -> Self {
        Self {
            counter: counter.clone(),
            repaint,
            refresh: Arc::new(|| {}),
        }
    }

    /// Read again, then count, then wake: the window draws what the module says now. The forms of fs-forms-run 0.9 read the counter
    /// nowhere in a window (no `ChangeWatch::read_if_grew` outside its tests), so the records are read here, not by the window.
    fn tell(&self) {
        (self.refresh)();
        self.counter.bump();
        self.repaint.wake();
    }
}

/// What `join` decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Task {
    /// No task of the module was live: the caller starts it.
    Begin,
    /// A task is live: the window only joined its subscribers.
    Join,
}

#[derive(Default)]
struct Table {
    live: HashMap<String, Vec<Subscriber>>,
    started: usize,
}

/// The live tasks of the host, one per module (a clone is the same table).
#[derive(Clone, Default)]
pub struct Waiters(Arc<Mutex<Table>>);

impl fmt::Debug for Waiters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let table = self.table();
        f.debug_struct("Waiters")
            .field("live", &table.live.keys().collect::<Vec<_>>())
            .field("started", &table.started)
            .finish()
    }
}

impl Waiters {
    fn table(&self) -> std::sync::MutexGuard<'_, Table> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A window (or none, for a probe) asks to be told when `module` is ready.
    pub(super) fn join(&self, module: &str, who: Option<Subscriber>) -> Task {
        let mut table = self.table();
        let task = if table.live.contains_key(module) {
            Task::Join
        } else {
            table.started += 1;
            Task::Begin
        };
        table.live.entry(module.to_owned()).or_default().extend(who);
        task
    }

    /// The task of `module` is over: it is no longer live; the windows that joined are handed back.
    pub(super) fn finish(&self, module: &str) -> Vec<Subscriber> {
        self.table().live.remove(module).unwrap_or_default()
    }

    /// How many tasks were started so far.
    #[must_use]
    pub fn started(&self) -> usize {
        self.table().started
    }

    /// Whether a task of `module` is live now.
    #[must_use]
    pub fn is_live(&self, module: &str) -> bool {
        self.table().live.contains_key(module)
    }
}

/// How the waiting ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    /// `ready` said yes.
    Ready,
    /// The deadline passed (the line `source-still-waiting` was said).
    GaveUp,
}

/// The yellow line of a task that stopped at its deadline.
#[must_use]
pub(super) fn give_up_line(module: &str, after: Duration) -> String {
    format!(
        "fs-starter: source-still-waiting module={module} after={}s",
        after.as_secs()
    )
}

/// Ask `ready` after each pause of `patience` until it says yes or the deadline passes; says the give-up line ONCE.
pub(super) fn wait(
    patience: &Patience,
    say: &dyn Fn(String),
    module: &str,
    mut ready: impl FnMut() -> bool,
) -> Outcome {
    let began = Instant::now();
    let mut pauses = Backoff::new(&patience.steps());
    loop {
        let left = patience.deadline.saturating_sub(began.elapsed());
        if left.is_zero() {
            say(give_up_line(module, began.elapsed()));
            return Outcome::GaveUp;
        }
        std::thread::sleep(pauses.next_pause().min(left));
        if ready() {
            return Outcome::Ready;
        }
    }
}

impl StarterSources {
    /// How patient the host is with a module that waits for its owner (the shipped default is `Patience::default()`).
    #[must_use]
    pub fn patient(mut self, patience: Patience) -> Self {
        self.patience = patience;
        self
    }

    /// The tasks that ask a waiting module again (how many were started, which are live).
    #[must_use]
    pub fn waiters(&self) -> &Waiters {
        &self.waiters
    }

    /// A read of `known` said the module waits for its owner: make sure ONE task asks again. `who` is the window to tell (none for a probe).
    /// A one-time run has no window to tell and ends with the process: it starts nothing.
    pub(super) fn until_ready(&self, known: &Known, wires: &[Wire], who: Option<Subscriber>) {
        if self.end_started {
            return;
        }
        let module = known.name.clone();
        if self.waiters.join(&module, who) == Task::Join {
            return;
        }
        let (me, wires, name) = (self.clone(), wires.to_vec(), module.clone());
        let spawned = std::thread::Builder::new()
            .name(format!("fs-starter-ready-{module}"))
            .spawn(move || me.retry(&name, &wires));
        if let Err(why) = spawned {
            drop(self.waiters.finish(&module));
            eprintln!("fs-starter: source-still-waiting module={module} task={why}");
        }
    }

    fn retry(&self, module: &str, wires: &[Wire]) {
        let began = Instant::now();
        let outcome = wait(&self.patience, &|line| eprintln!("{line}"), module, || {
            self.answers_ready(module, wires)
        });
        let windows = self.waiters.finish(module);
        if outcome == Outcome::Ready {
            eprintln!(
                "fs-starter: source-ready module={module} after={}ms windows={}",
                began.elapsed().as_millis(),
                windows.len()
            );
            windows.iter().for_each(Subscriber::tell);
        }
    }

    /// One new question over a handle of its own: does the module answer without the notice now?
    fn answers_ready(&self, module: &str, wires: &[Wire]) -> bool {
        let Some(known) = self.modules.find(module) else {
            return false;
        };
        let part = self.part_later(module);
        self.read_level(&part, known, wires)
            .is_ok_and(|read| !read.standing.is_waiting())
    }
}

#[cfg(test)]
#[path = "ready_refresh_tests.rs"]
mod tests;
