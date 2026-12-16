//! Shared helpers of the list tests: one sample list, a source that waits, and a port that counts the "more, please" it is told.
//!
//! Pattern: Object Mother + Test Spy.
//!
//! Each test crate uses a part of it, so unused items are expected here.
#![allow(dead_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use fs_components_catalog::{BLOCK_FILES, BlockCatalog, BlockSpec, CONTRACT};
use fs_components_commands::TextKey;
use fs_components_core::flat::{FlatCtx, ValueOnFlat};
use fs_components_form::capability::PageSource;
use fs_components_form::component::{
    ChooseComponent, ComponentChoice, ComponentRole, Content, ItemKey, ShownValue,
};
use fs_components_form::form_read::FormInput;
use fs_components_form::form_write::NoWrite;
use fs_components_form::load_state::Load;
use fs_components_form::place_info::PlaceInfo;
use fs_components_form::state::Reason;
use fs_components_lists::list::{ListComponent, ListItem, ListModel, MoreAsked, PartSpec};
use fs_components_styles::StyleId;
use fs_components_words::Locale;
use fs_types::contract_name::CheckedName;
use fs_types::value_kind::{PartName, ValueKindName};
use fs_types::{Choice, Page, PageCursor};

use fs_components_form::form_view::DrawCtx;

pub struct NoPrimitives;

impl ChooseComponent<dyn ValueOnFlat> for NoPrimitives {
    fn choose(&self, _k: &ValueKindName, _r: &ComponentRole) -> ComponentChoice<dyn ValueOnFlat> {
        ComponentChoice::Unrendered(Reason::no_say())
    }
}

pub fn ctx() -> FlatCtx {
    ctx_reading(Arc::new(|| FormInput {
        form: "rows@1.0.0".to_owned(),
        rows: Vec::new(),
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }))
}

/// The same host, with the form it reads again.
pub fn ctx_reading(reread: Arc<dyn Fn() -> FormInput + Send + Sync>) -> FlatCtx {
    FlatCtx {
        draw: DrawCtx::new(
            PlaceInfo::default(),
            (StyleId::Admin, false),
            Arc::new(str::to_owned),
            Locale::english(),
            Arc::new(NoWrite),
            reread,
        ),
        components: Arc::new(NoPrimitives),
    }
}

pub fn key(word: &str) -> ItemKey {
    ItemKey::Choice(Choice::pick(word, &[word.to_owned()]).expect("a word"))
}

pub fn model(words: &[&str]) -> ListModel {
    let part = PartSpec::new(
        PartName::parse("title").expect("a part"),
        ValueKindName::parse("text").expect("a kind"),
        TextKey::new("list.title"),
    );
    let items = words
        .iter()
        .map(|w| {
            let value = ShownValue {
                kind: ValueKindName::parse("text").expect("a kind"),
                content: Content::Missing,
            };
            ListItem::new(key(w), value)
        })
        .collect();
    ListModel::new(vec![part], items).expect("distinct keys")
}

pub fn block() -> BlockSpec {
    let catalog = BlockCatalog::read(CONTRACT, BLOCK_FILES).expect("the contract reads");
    catalog.block("list").expect("the block list").clone()
}

/// Counts what it is told; the first page of the source has a next one, the second is the last.
#[derive(Default)]
pub struct Asked(pub AtomicUsize);

impl MoreAsked for Asked {
    fn asked(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

pub struct Pair {
    pub wait: Duration,
    pub entered: AtomicBool,
    /// What the list had asked when the read ended (set by the source itself, so no race with the next frame).
    pub asked_at_end: AtomicUsize,
    pub asked: Arc<Asked>,
}

impl PageSource for Pair {
    fn page(&self, from: Option<&PageCursor>) -> Page<ItemKey> {
        self.entered.store(true, Ordering::SeqCst);
        std::thread::sleep(self.wait);
        self.asked_at_end
            .store(self.asked.0.load(Ordering::SeqCst), Ordering::SeqCst);
        Page {
            items: vec![key("p")],
            next: from.is_none().then(|| PageCursor("two".to_owned())),
        }
    }
}

pub fn pair(wait: u64) -> Arc<Pair> {
    pair_of(wait, &Arc::default())
}

pub fn pair_of(wait: u64, asked: &Arc<Asked>) -> Arc<Pair> {
    Arc::new(Pair {
        asked_at_end: AtomicUsize::new(usize::MAX),
        asked: Arc::clone(asked),
        wait: Duration::from_millis(wait),
        entered: AtomicBool::new(false),
    })
}

pub fn list(asked: &Arc<Asked>, pages: Arc<Pair>) -> ListComponent {
    ListComponent::of(&block())
        .expect("the entry")
        .asking(asked.clone())
        .reading(pages)
}
