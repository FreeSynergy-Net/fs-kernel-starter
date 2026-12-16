//! The two traits of a look and the registry of looks.
//!
//! Pattern: Strategy in a Registry — see the module.

use std::fmt::Debug;
use std::sync::Arc;

use blinc_layout::div::Div;
use fs_components_core::named_children::NamedChildren;
use fs_kernel_registry::{Keyed, Registry};

use super::{Edge, TabsLook};
use crate::keys::Key;

/// The word of the look that is used when the setting is not set (or not known).
pub const DEFAULT: &str = "tabs";

/// The code of the notice and of the finding for a `look` word no object is registered under.
pub const UNKNOWN_LOOK: &str = "frame-look-unknown";

/// Draws the child of a key into the given width and height.
pub type Panel<'a> = dyn Fn(&str, f32, f32) -> Div + 'a;

/// Pattern: Strategy in a Registry — how a set of named children is shown; [`Keyed::key`] is the word of the setting `look`.
pub trait NamedChildrenLook: Keyed + Send + Sync + Debug {
    /// The look over this set, with its names on `edge`.
    fn mount(&self, set: Arc<dyn NamedChildren>, edge: Edge) -> Box<dyn MountedLook>;
}

/// Pattern: Strategy — the mounted half of a look; it lives as long as the frame and keeps what only the look knows.
pub trait MountedLook: Send + Sync {
    /// The frame in `width` x `height`. `panel` draws the child of a key; the look decides where it stands and how large it is.
    /// `panel` is never called while nothing is chosen. The caller builds again when the choice or the names changed.
    fn build(&self, width: f32, height: f32, panel: &Panel<'_>) -> Div;

    /// A press of the keyboard on the names; false when it is not one of the look's keys.
    fn key(&self, key: Key) -> bool;
}

/// Every look there is: a new look is added here, nowhere else.
#[must_use]
pub fn looks() -> Registry<dyn NamedChildrenLook> {
    let mut all: Registry<dyn NamedChildrenLook> = Registry::new();
    // a refusal (a key taken twice) would be a mistake of this list; the tests see it
    let _ = all.register(Box::new(TabsLook));
    all
}

/// The look of a word, and whether the word was not known.
#[derive(Debug)]
pub struct Resolved<'a> {
    /// The look to draw with.
    pub look: &'a dyn NamedChildrenLook,
    /// The word that was set and is no look: the host SAYS it ([`UNKNOWN_LOOK`]), the frame is drawn as [`DEFAULT`].
    pub unknown: Option<String>,
}

/// The look for the setting `look` (`None` or empty: the default).
#[must_use]
pub fn resolve<'a>(looks: &'a Registry<dyn NamedChildrenLook>, word: Option<&str>) -> Resolved<'a> {
    let word = word.map(str::trim).filter(|w| !w.is_empty());
    match word.and_then(|w| looks.get(w)) {
        Some(look) => Resolved {
            look,
            unknown: None,
        },
        None => Resolved {
            look: looks.get(DEFAULT).unwrap_or(&TabsLook),
            unknown: word.map(str::to_owned),
        },
    }
}
