//! The list as the binding of the form `rows` (H-1 W3): `forms()` equals the block's, a form of 3 rows mounts, a row that names
//! no item is refused, and "more, please" is answered on a worker, not on the draw thread.
//!
//! Pattern: Test Spy (see `common`).

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use fs_components_core::flat::{FlatCtx, FormBinding};
use fs_components_form::capability::PageSource;
use fs_components_form::component::{ItemKey, Room};
use fs_components_form::form_read::{ChannelInfo, FieldInfo, FormInput, FormRow};
use fs_components_form::load_state::Load;
use fs_components_lists::list::ListBinding;
use fs_types::contract_name::CheckedName;
use fs_types::{Page, PageCursor};

use common::{block, ctx_reading, key};

fn channel(name: &str, fields: &[&str]) -> ChannelInfo {
    ChannelInfo {
        name: name.to_owned(),
        fields: fields
            .iter()
            .map(|f| FieldInfo::new(*f, "field-text"))
            .collect(),
        choices: Vec::new(),
    }
}

/// A form of rows `keys`; the first has two lines in a cell, the second none.
fn form(keys: &[&str]) -> FormInput {
    FormInput {
        form: "rows@1.0.0".to_owned(),
        rows: keys
            .iter()
            .map(|k| {
                FormRow::of(k, &[("label", "Row")])
                    .with_values("columns", &[("owner", "Ann"), ("owner", "Bob")])
            })
            .collect(),
        channels: vec![channel("columns", &["owner"])],
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

const ROOM: Room = Room {
    width: 300.0,
    height: 96.0,
};

fn reading(input: impl Fn() -> FormInput + Send + Sync + 'static) -> FlatCtx {
    ctx_reading(Arc::new(input))
}

#[test]
fn the_binding_takes_the_forms_of_its_block_and_mounts_three_rows() {
    let block = block();
    let binding = ListBinding::of(&block).expect("the binding");
    assert_eq!(binding.forms(), block.forms.as_slice());
    assert_eq!(binding.component().as_str(), "list");
    let mounted = binding
        .mount(form(&["a", "b", "c"]), reading(|| form(&["a", "b", "c"])))
        .expect("three rows mount");
    let many = mounted.capabilities().shows_many.expect("shows many");
    assert_eq!(many.many().items(), [key("a"), key("b"), key("c")]);
    let _ = mounted.build(ROOM);
}

#[test]
fn a_form_changed_tells_the_new_keys_and_an_empty_key_is_refused() {
    let binding = ListBinding::of(&block()).expect("the binding");
    let mounted = binding
        .mount(form(&["a", "b"]), reading(|| form(&["a"])))
        .expect("mounts");
    assert!(mounted.refresh_form(form(&["b", "c"])).is_ok());
    let many = mounted.capabilities().shows_many.expect("shows many");
    assert_eq!(many.many().items(), [key("b"), key("c")]);
    assert!(mounted.refresh_form(form(&[""])).is_err());
    assert!(
        mounted.refresh_form(form(&["a", "a"])).is_err(),
        "one key on two rows"
    );
    assert_eq!(
        many.many().items(),
        [key("b"), key("c")],
        "a refused form changes nothing"
    );
}

static READ: AtomicUsize = AtomicUsize::new(0);

/// A source whose pages are read on the thread that asks; it remembers whether that was the test's thread.
struct Remember(std::thread::ThreadId, AtomicUsize, AtomicUsize);

impl PageSource for Remember {
    fn page(&self, _from: Option<&PageCursor>) -> Page<ItemKey> {
        self.1.fetch_add(1, Ordering::SeqCst);
        if std::thread::current().id() == self.0 {
            self.2.fetch_add(1, Ordering::SeqCst);
        }
        Page {
            items: vec![key("d")],
            next: None,
        }
    }
}

#[test]
fn more_asked_loads_on_a_worker_and_tells_the_new_listing() {
    let source = Arc::new(Remember(
        std::thread::current().id(),
        AtomicUsize::new(0),
        AtomicUsize::new(0),
    ));
    let binding = ListBinding::of(&block())
        .expect("the binding")
        .reading(source.clone());
    let reread = || {
        READ.fetch_add(1, Ordering::SeqCst);
        form(&["a", "b", "c", "d"])
    };
    let mounted = binding
        .mount(form(&["a", "b", "c"]), reading(reread))
        .expect("mounts");
    // the window shows all three rows of 96 px: the end is in view, so the list asks
    let _ = mounted.build(ROOM);
    let many = mounted.capabilities().shows_many.expect("shows many");
    let until = Instant::now() + Duration::from_secs(5);
    while many.many().items().len() < 4 && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(many.many().items().len(), 4, "the new listing was told");
    assert_eq!(source.1.load(Ordering::SeqCst), 1, "the page was read once");
    assert_eq!(
        source.2.load(Ordering::SeqCst),
        0,
        "never on the thread that draws"
    );
    assert_eq!(
        READ.load(Ordering::SeqCst),
        1,
        "the form was read again once"
    );
}
