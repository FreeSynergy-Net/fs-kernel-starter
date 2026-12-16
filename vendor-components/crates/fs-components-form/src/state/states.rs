//! The state object every mounted component holds.
//!
//! Pattern: State – the one object that keeps what holds and why; the component only draws it.

use std::sync::Mutex;

use fs_kernel_decision::{Pending, Ruling};
use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

use super::{Allowed, Aspect, Decided, Reason};
use crate::capability::{Told, done, lock};
use crate::component::{Content, ShownValue, ViewState, word_name};

word_name!(
    /// A word of the contract's state vocabulary (data).
    StateName
);

/// Pattern: Value Object – a state nobody decides: the toolkit's input or the shown value reports it. A closed set of the
/// WAI-ARIA and contract words that need no reason, so `disabled` or `readonly` cannot come in this way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Interaction {
    /// `hover`.
    Hover,
    /// `focus`.
    Focus,
    /// `cursor`.
    Cursor,
    /// `pressed`.
    Pressed,
    /// `editing`.
    Editing,
    /// `selected`.
    Selected,
    /// `current`.
    Current,
    /// `checked`.
    Checked,
    /// `expanded` (off = `collapsed`).
    Expanded,
    /// `open`.
    Open,
    /// `required` (from the type).
    Required,
    /// `invisible` (layout: keeps its room).
    Invisible,
}

impl Interaction {
    /// The word of the contract.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Hover => "hover",
            Self::Focus => "focus",
            Self::Cursor => "cursor",
            Self::Pressed => "pressed",
            Self::Editing => "editing",
            Self::Selected => "selected",
            Self::Current => "current",
            Self::Checked => "checked",
            Self::Expanded => "expanded",
            Self::Open => "open",
            Self::Required => "required",
            Self::Invisible => "invisible",
        }
    }
}

/// Pattern: Value Object – on or off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    /// It holds.
    On,
    /// It does not.
    Off,
}

/// Pattern: Value Object – whether a state holds and why.
#[derive(Clone, Debug)]
pub enum Holding {
    /// It does not hold.
    No,
    /// It holds and needs no reason.
    Plain,
    /// It holds because of this.
    Decided(Decided),
}

/// What [`States`] keeps: the own states and what the parent passed down, side by side (both reasons stay).
struct Layers {
    own: Vec<(Aspect, Decided)>,
    inherited: Vec<Decided>,
    /// What the input, a capability or the layout last reported, each word once.
    sensed: Vec<(Interaction, Presence)>,
    /// The reason the last shown value was withheld (A6.3): content of this value, never inherited.
    withheld: Option<Reason>,
}

/// Pattern: State – keeps the states of one element, written once for every component; the component only draws them.
pub struct States {
    layers: Mutex<Layers>,
}

impl States {
    /// Nobody had a say yet, which is never a yes (A3.3/A5.4): `Show`, `Use` and `Write` start as `Nothing`, so the element
    /// holds `hidden` and `readonly` until the host tells `Yes` per aspect.
    #[must_use]
    pub fn new() -> Self {
        let own = [Aspect::Show, Aspect::Use, Aspect::Write]
            .into_iter()
            .filter_map(|aspect| {
                Decided::of(aspect, Ruling::Nothing).map(|decided| (aspect, decided))
            })
            .collect();
        Self {
            layers: Mutex::new(Layers {
                own,
                inherited: Vec::new(),
                sensed: Vec::new(),
                withheld: None,
            }),
        }
    }

    /// A decider's answer about one aspect.
    pub fn tell(&self, aspect: Aspect, ruling: Ruling<Allowed, Reason>) -> Told {
        let told = Decided::of(aspect, ruling);
        let mut layers = lock(&self.layers);
        let old = layers.own.iter().position(|(at, _)| *at == aspect);
        let unchanged = match (old.map(|at| &layers.own[at].1), &told) {
            (Some(a), Some(b)) => a.same(b),
            (None, None) => true,
            _ => false,
        };
        if let Some(at) = old {
            layers.own.remove(at);
        }
        layers.own.extend(told.map(|decided| (aspect, decided)));
        done(!unchanged)
    }

    /// The value now shown: keeps `Some(reason)` iff its top-level content is `Content::Withheld(reason)`, else none
    /// (A6.3). A withheld PART is mounted as its own child and tells its own states.
    pub fn shown(&self, value: &ShownValue) -> Told {
        let withheld = match &value.content {
            Content::Withheld(reason) => Some(reason.clone()),
            _ => None,
        };
        let mut layers = lock(&self.layers);
        let changed = layers.withheld != withheld;
        layers.withheld = withheld;
        done(changed)
    }

    /// The input or the value reports a state that needs no reason.
    pub fn sense(&self, state: Interaction, presence: Presence) -> Told {
        let mut layers = lock(&self.layers);
        if let Some(entry) = layers.sensed.iter_mut().find(|(word, _)| *word == state) {
            let changed = entry.1 != presence;
            entry.1 = presence;
            done(changed)
        } else {
            layers.sensed.push((state, presence));
            done(presence == Presence::On)
        }
    }

    /// Whether `state` holds: the own one if it does, else the inherited one.
    pub fn holds(&self, state: &StateName) -> Holding {
        let word = state.as_str();
        if let Some(decided) = self.decided().into_iter().find(|d| d.word().1 == word) {
            return Holding::Decided(decided);
        }
        let layers = lock(&self.layers);
        let sensed = |wanted: &str, presence: Presence| {
            layers
                .sensed
                .iter()
                .any(|(at, is)| at.word() == wanted && *is == presence)
        };
        let plain = match word {
            "collapsed" => sensed("expanded", Presence::Off),
            "default" => {
                layers.own.is_empty()
                    && layers.inherited.is_empty()
                    && layers.withheld.is_none()
                    && layers.sensed.iter().all(|(_, is)| *is == Presence::Off)
            }
            word => sensed(word, Presence::On),
        };
        if plain { Holding::Plain } else { Holding::No }
    }

    /// Every decided state, the own ones first, then the inherited ones.
    pub fn decided(&self) -> Vec<Decided> {
        let layers = lock(&self.layers);
        let mut all: Vec<Decided> = layers.own.iter().map(|(_, d)| d.clone()).collect();
        all.extend(layers.withheld.clone().map(Decided::Withheld));
        all.sort_by_key(Decided::word);
        let mut inherited = layers.inherited.clone();
        inherited.sort_by_key(Decided::word);
        all.extend(inherited);
        all
    }

    /// May the shown value be written? Asking changes nothing. `hidden`, `withheld`, `locked`, `unsupported`, `disabled`
    /// and `readonly` answer `No` with the held reason (`hidden` holds none: no say), `busy` alone `NotYet`; `invalid`
    /// forbids nothing, a wrong value is put right by writing. The door still checks every write itself.
    pub fn writable(&self) -> Told {
        let decided = self.decided();
        let reason = decided
            .iter()
            .filter(|held| !matches!(held, Decided::Invalid(_)))
            .find_map(Decided::reason);
        if let Some(reason) = reason {
            return Told::No(reason.clone());
        }
        if decided.iter().any(|held| matches!(held, Decided::Hidden)) {
            return Told::No(Reason::no_say());
        }
        self.waiting().map_or_else(|| done(false), Told::NotYet)
    }

    /// What a wait is about, if busy.
    pub fn waiting(&self) -> Option<Pending> {
        self.decided()
            .into_iter()
            .filter_map(|decided| match decided {
                Decided::Busy(pending) => Some(pending),
                _ => None,
            })
            .reduce(Pending::and)
    }

    /// Replace the inherited layer by what `parent` passes down: hidden, disabled, unsupported, locked, readonly and busy;
    /// never invalid, never an [`Interaction`] word. The host calls it after every `tell` on a container.
    pub fn inherit(&self, parent: &States) -> Told {
        // read the parent before locking: `parent` may be this object
        let passed: Vec<Decided> = parent
            .decided()
            .into_iter()
            .filter(Decided::passes_down)
            .collect();
        let mut layers = lock(&self.layers);
        let same = layers.inherited.len() == passed.len()
            && layers.inherited.iter().zip(&passed).all(|(a, b)| a.same(b));
        layers.inherited = passed;
        done(!same)
    }

    /// The view state, to be handed to another component.
    pub fn keep(&self) -> ViewState {
        // a state is told from outside, it is not view state
        ViewState::EMPTY
    }

    /// Take over the view state another component kept.
    pub fn take_over(&self, _view: &ViewState) -> Told {
        Told::Nothing
    }
}

impl Default for States {
    fn default() -> Self {
        Self::new()
    }
}
