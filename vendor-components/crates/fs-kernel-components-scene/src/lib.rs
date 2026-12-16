//! `fs-kernel-components-scene`: the block `scene` (form `scene@1.0.0`), the picture of a 3D engine inside a Blinc interface.
//!
//! The program writes a description ([`SceneDescription`]); its host gives the engine ([`Engine`]: frame source and stage in
//! one object) and the link to the modules (`Dispatch`). [`SceneHost`] is the one place where the pieces meet, [`SceneMount`]
//! drives it from the paint of its view and takes the raw input, [`SceneView`] is what Blinc draws, [`BlincFrameSink`] takes
//! the pictures over. Menus and head-up display are ordinary components laid
//! over the view; this crate draws none and holds no rules, no storage and no engine.
//!
//! Not here yet: transports that share GPU memory, pinch and rotate gestures (the contract's raw input has none).
//!
//! Pattern: Bridge (host side) – this file only declares the modules and re-exports; each module names its own pattern.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::must_use_candidate, clippy::module_name_repetitions)]

mod asked;
mod board;
mod description;
mod engine;
pub mod family;
mod host;
mod import;
mod input;
mod mount;
mod objects;
mod picture;
mod sink;
mod source;
mod view;

pub use board::{Board, Label, State};
pub use description::{DescriptionError, SceneDescription, Subject};
pub use engine::Engine;
pub use host::SceneHost;
pub use mount::SceneMount;
pub use picture::Picture;
pub use sink::BlincFrameSink;
pub use view::{STYLES, SceneView, SceneWords};
