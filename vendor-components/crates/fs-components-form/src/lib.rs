//! `fs-components-form`: the neutral form contract of the components, free of any toolkit (no `blinc*`, not even transitively).
//!
//! What a component is given (`FormInput`, `DrawCtx`, `PlaceInfo`, `Clock`), what it may send back (`FormWrite`), what a command asks
//! first (`menu`, `ask`) and the port to the window's menus and dialogs (`overlays`), and the two
//! small neutral enums it shares with its toolkit part (`Key`, `Load`). `fs-components-core` re-exports every module under its
//! old path, so no caller changes. A second toolkit (an engine other than Blinc) builds on this crate alone.
//!
//! Pattern: Facade over a neutral contract – this file only declares modules; each module names its own pattern.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::must_use_candidate, clippy::module_name_repetitions)]

pub mod ask;
pub mod capability;
pub mod choice_source;
pub mod clock;
pub mod component;
pub mod form_read;
pub mod form_view;
pub mod form_write;
pub mod key;
pub mod load_state;
pub mod menu;
pub mod named_children;
pub mod overlays;
pub mod page_scope;
pub mod place_info;
pub mod referent;
pub mod roving;
pub mod state;
mod unit_view;
pub mod view_choice;
