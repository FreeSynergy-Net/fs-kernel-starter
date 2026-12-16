//! One mounted time input.
//!
//! Pattern: Composite (instance) – the face, the draft and the states of one value.

use std::marker::PhantomData;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_core::flat::{FlatCtx, MountedFlat};
use fs_components_form::capability::{Capabilities, Done, Draft, DraftAt, Edits, Told};
use fs_components_form::component::{Content, Mounted, MountedValue, Room, ShownValue};
use fs_components_form::state::{Decided, HasState, Reason, States};
use fs_types::value_kind::{BasicKind, ValueKind, ValueKindName};

use super::kind::{LeafKind, NotOfTime};
use super::typing::Typing;
use crate::input::{WhenFace, WhenSetup};
use crate::kinds;
use crate::month::SmallMonth;

/// Pattern: Composite (instance) – one mounted time input: its face, its draft, its states.
pub(super) struct MountedWhen<M: SmallMonth> {
    setup: WhenSetup,
    shown: Mutex<Option<Arc<dyn WhenFace>>>,
    kind: ValueKindName,
    stored: Mutex<String>,
    draft: Arc<Draft>,
    states: Arc<States>,
    month: PhantomData<fn() -> M>,
}

impl<M: SmallMonth + 'static> MountedWhen<M> {
    /// Mount over `value`: the face of its kind, with every change typed into the draft.
    pub(super) fn mount(setup: WhenSetup, value: &ShownValue, ctx: &FlatCtx) -> Self {
        // The catalog chooses this component only for the leaf kinds of time it serves; any other kind is refused, never
        // checked as something else.
        let served = kinds::registry::<M>()
            .iter()
            .filter_map(kinds::WhenKind::name)
            .any(|kind| kind == value.kind);
        let leaf = value
            .kind
            .as_basic()
            .filter(|_| served)
            .and_then(BasicKind::of);
        let kind: Arc<dyn ValueKind> = match leaf {
            Some(leaf) => Arc::new(LeafKind(leaf)),
            None => Arc::new(NotOfTime(value.kind.clone())),
        };
        let mounted = Self {
            setup,
            shown: Mutex::new(None),
            kind: value.kind.clone(),
            stored: Mutex::new(String::new()),
            draft: Arc::new(Draft::new(kind, Arc::clone(&ctx.draw.write))),
            states: Arc::new(States::new()),
            month: PhantomData,
        };
        mounted.show(value);
        mounted
    }

    /// Make the face for `value` (the old path), typing every change into the draft before the host is told.
    fn show(&self, value: &ShownValue) {
        // a withheld value is told to the states here too, so it is never drawn as an empty input
        let _told = self.states.shown(value);
        *self.stored.lock().unwrap_or_else(PoisonError::into_inner) = text_of(value);
        let latest: Arc<OnceLock<Arc<dyn WhenFace>>> = Arc::new(OnceLock::new());
        let typing = Typing {
            draft: Arc::clone(&self.draft),
            states: Arc::clone(&self.states),
        };
        let (read, host) = (Arc::clone(&latest), Arc::clone(&self.setup.changed));
        let setup = self
            .setup
            .clone()
            .value(&text_of(value))
            .on_change(move || {
                if let Some(face) = read.get() {
                    typing.takes(&face.text());
                }
                host();
            });
        let face = crate::WhenInput::of::<M>(&value.kind, &setup);
        if let Some(face) = &face {
            let _set = latest.set(Arc::clone(face));
        }
        *self.shown.lock().unwrap_or_else(PoisonError::into_inner) = face;
    }
}

/// The stored text of a leaf value; nothing for a missing one (a withheld value is told to the states, not drawn).
fn text_of(value: &ShownValue) -> String {
    match &value.content {
        Content::Leaf(canonical) => canonical.as_str().to_owned(),
        _ => String::new(),
    }
}

impl<M: SmallMonth + 'static> Mounted for MountedWhen<M> {
    fn capabilities(&self) -> Capabilities<'_> {
        Capabilities {
            edits: Some(self),
            ..Capabilities::NONE
        }
    }
}

impl<M: SmallMonth + 'static> HasState for MountedWhen<M> {
    fn states(&self) -> &States {
        &self.states
    }
}

impl<M: SmallMonth + 'static> Edits for MountedWhen<M> {
    fn draft(&self) -> &Draft {
        &self.draft
    }
}

impl<M: SmallMonth + 'static> MountedWhen<M> {
    /// There is a value, not for this reader: why, and no input.
    fn withheld(&self, reason: &Reason) -> Div {
        let look = self.setup.look;
        let why = self.setup.say.say(reason.text().as_str());
        div().class("fs-when-withheld").child(look.text(
            why,
            look.style.text.caption,
            look.palette().text_weak,
        ))
    }

    /// The stored value to read.
    fn read_only(&self) -> Div {
        let stored = self.stored.lock().unwrap_or_else(PoisonError::into_inner);
        let shown = kinds::registry::<M>()
            .iter()
            .find(|kind| kind.name().as_ref() == Some(&self.kind))
            .map_or_else(div, |kind| kind.read_only(&stored, &self.setup));
        div()
            .class("fs-when-readonly")
            .attr("aria-readonly", "true")
            .child(shown)
    }
}

impl<M: SmallMonth + 'static> MountedFlat for MountedWhen<M> {
    fn build(&self, _room: Room) -> Div {
        let decided = self.states.decided();
        if decided.iter().any(|held| matches!(held, Decided::Hidden)) {
            return div();
        }
        let withheld = decided.iter().find_map(|held| match held {
            Decided::Withheld(reason) => Some(reason),
            _ => None,
        });
        if let Some(reason) = withheld {
            return self.withheld(reason);
        }
        if !matches!(self.states.writable(), Told::Yes(_)) {
            return self.read_only();
        }
        self.shown
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .map_or_else(div, |face| face.build())
    }
}

impl<M: SmallMonth + 'static> MountedValue for MountedWhen<M> {
    /// The value read again: the draft is dropped and a new face is made over the stored value.
    fn refresh(&self, value: ShownValue) -> Told {
        let _dropped = self.draft.discard(&DraftAt::default());
        self.show(&value);
        Told::Yes(Done::Changed)
    }
}
