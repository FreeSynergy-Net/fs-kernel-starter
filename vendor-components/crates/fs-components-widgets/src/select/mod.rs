//! `select`: a control that shows the chosen record of a source and lets the person choose another; the choice is the scope of the page.
//!
//! Pattern: State (`model.rs`, pure: the options, the choice, what is drawn) + Observer (`view.rs`: the choice goes to `PageScope`, the
//! listeners are told, `Live` draws the control again) + Adapter; Strategy for the inner part (`inner.rs`, the ONLY file that uses
//! Blinc for the control: a plain dropdown, Blinc's combobox for several choices, a text field with Blinc's inline suggestion).
//! Open UI `select`, WAI-ARIA APG (combobox, select-only). Properties of the contract (`contract/blocks/general.toml`): `multiple`
//! (several choices, the list narrows by typing), `suggest` (a text field), `filter` (state `unsupported` for one choice). The value is
//! the IRI of the record.
//! The choice without its drawing is `choice.rs`; the same choice shown as the names of a frame is [`RecordNames`].
//! `after-removal` and `at-start` are Strategies (`after_removal.rs`, `at_start.rs`).
//! One option is chosen at once; no option is the state `empty` with the offer to create (trigger `create`), or the reason when
//! nothing can be created. Limits: with `multiple` the choice is not written to the page scope (it is no single scope); the
//! keyboard is that of the dropdown and of Blinc's combobox.

mod after_removal;
mod at_start;
mod choice;
mod entry;
mod form_create;
pub mod form_view;
mod from_rows;
mod inner;
mod labels;
mod model;
mod option_lines;
mod props;
mod record_names;
mod slot;
mod step;
mod styles;
mod view;

pub use after_removal::{
    AfterRemoval, DEFAULT as AFTER_REMOVAL_DEFAULT, First, Nothing, after_removal_named,
};
pub use at_start::{AtStart, DEFAULT as AT_START_DEFAULT, FirstRecord, Unchosen, at_start_named};
pub use labels::{Labels, TEXTS};
pub use model::{Entry, Mode, Props, State, Wait};
pub use record_names::{ONE_CHILD, RecordNames};
pub use styles::STYLES;
pub use view::Select;
