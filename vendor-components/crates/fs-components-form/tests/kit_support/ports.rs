//! The ports the kit tests hand to the handle: they count and remember.
//!
//! Pattern: Test Spy – each port keeps what it was told.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use fs_components_form::capability::{Candidates, PageSource, SpanWatch};
use fs_components_form::component::ItemKey;
use fs_components_form::form_write::{FormWrite, Gesture, WriteArg, WriteDone, WriteRefused};
use fs_components_form::page_scope::{PageScope, ScopeListener, Subscription};
use fs_types::value_kind::Written;
use fs_types::{Page, PageCursor, TimeSpan};

use super::data::item;

#[derive(Debug, Default)]
pub struct Counted(pub AtomicUsize);

impl PageScope for Counted {
    fn chosen(&self, _scope: &str) -> Option<String> {
        None
    }
    fn choose(&self, _scope: &str, _iri: Option<&str>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
    fn listen(&self, _listener: ScopeListener) -> Subscription {
        Subscription::none()
    }
}

impl SpanWatch for Counted {
    fn shown(&self, _span: &TimeSpan) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

/// Takes everything and remembers it.
#[derive(Default)]
pub struct Taken(pub Mutex<Vec<(String, Vec<WriteArg>)>>);

impl FormWrite for Taken {
    fn can(&self, _channel: &str, _record: Option<&str>) -> bool {
        true
    }
    fn send(
        &self,
        channel: &str,
        _record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        let mut sent = self.0.lock().expect("lock");
        sent.push((channel.to_owned(), args.to_vec()));
        Ok(WriteDone::default())
    }
    fn may_fire(&self, _gesture: Gesture<'_>, _record: Option<&str>) -> Result<(), WriteRefused> {
        Ok(())
    }
    fn fire(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        self.send(gesture.trigger, record, args)
    }
}

pub struct Two;

impl PageSource for Two {
    fn page(&self, from: Option<&PageCursor>) -> Page<ItemKey> {
        Page {
            items: vec![item("p")],
            next: from.is_none().then(|| PageCursor("two words ".to_owned())),
        }
    }
}

impl Candidates for Two {
    fn find(&self, _typed: &Written, _from: Option<&PageCursor>) -> Page<ItemKey> {
        Page {
            items: Vec::new(),
            next: None,
        }
    }
}

/// Refuses the column `done`, and remembers what it was asked and told.
#[derive(Default)]
pub struct NotDone(pub Mutex<Vec<Vec<WriteArg>>>);

impl FormWrite for NotDone {
    fn can(&self, _channel: &str, _record: Option<&str>) -> bool {
        true
    }
    fn send(
        &self,
        _channel: &str,
        _record: Option<&str>,
        _args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        Ok(WriteDone::default())
    }
    fn may_fire_with(
        &self,
        _gesture: Gesture<'_>,
        _record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<(), WriteRefused> {
        self.0.lock().expect("lock").push(args.to_vec());
        if args.contains(&WriteArg::text("column", "done")) {
            return Err(WriteRefused::new("column-full"));
        }
        Ok(())
    }
    fn fire(
        &self,
        _gesture: Gesture<'_>,
        _record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        self.0.lock().expect("lock").push(args.to_vec());
        Ok(WriteDone::default())
    }
}
