//! The tiles as a [`FormView`] of the form `tiles@^1.0.0`: every record is a tile. `label` names it, `order` numbers it (else its
//! place), `preview` is its picture, `state` is its foot, the facts are `facts` (1.1.0: each under the word of its field, found by PATH,
//! so a fact without a value shifts nothing and a fact with two values shows both under one label) and, as in 1.0.0, `kind` and `time`
//! as plain lines. An older Minor is read the same way (tolerant reader).
//!
//! The picture is drawn as a face only when the block of the type of `preview` says so (`person-face`, chosen by the catalog from the
//! contract) or says nothing; a preview of another block is not drawn here.
//!
//! A tile is a record: it reports the choice to the page scope and sends `activate` and `menu` ([`ChoosingRows`], the same as grid,
//! table and tree).
//!
//! Pattern: Abstract Factory (`View`) + Adapter (`FormInput` in, [`Tile`]s out); the heads and the section are those of the detail page.

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::Div;
use fs_components_core::actor_mark::Mark;
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::prelude::*;
use fs_components_core::keys::{Key, KeyEvent};
use fs_components_core::referent::ShownText;
use fs_components_lists::grid::Grid;

use super::{Tile, TileGrid};
use crate::detail_page::Field;
use crate::detail_page::form_view::{heads, section_said};
use crate::person_face::PersonFace;
use crate::row_commands::ChoosingRows;

/// The widget this view is (`widget` of the block `tile-grid`).
pub const WIDGET: &str = "TileGrid";

/// The channel of `tiles@1.1.0` that carries the facts.
pub const FACTS: &str = "facts";

/// The channel of the picture.
const PREVIEW: &str = "preview";

/// The tiles of `input`, one per record, in order.
pub fn tiles(input: &FormInput, say: &dyn Fn(&str) -> String) -> Vec<Tile> {
    let face = PersonFace::belongs_to(input);
    let heads = heads(input, FACTS, say);
    input
        .rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let mut facts = section_said(row, FACTS, &heads, say).fields;
            // tiles@1.0.0: a kind and a time stand as plain lines
            facts.extend(
                ["kind", "time"]
                    .iter()
                    .filter_map(|c| row.first_shown(c, say))
                    .map(|v| Field::new("", v.as_str())),
            );
            let number = row
                .first_shown("order", say)
                .map_or_else(|| format!("{:02}", i + 1), ShownText::into_string);
            let state = row.first_shown("state", say);
            let mut tile = Tile::new(&row.key, row.label_in("label", say))
                .numbered(number)
                .with_facts(facts)
                .with_state(state.as_ref().map_or("", |t| t.as_str()));
            if face {
                if let Some(image) = row.plain(PREVIEW) {
                    tile = tile.with_image(image);
                }
            } else {
                tile = tile.without_face();
            }
            tile
        })
        .collect()
}

unit_view! {
    /// The view of the block `tile-grid`.
    View => WIDGET
}

impl BlincFormView for View {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        let grid = make(&input, &ctx);
        Box::new(MountedTiles(Mutex::new(Held {
            grid,
            rows: input.rows,
            ctx,
            drawn: None,
        })))
    }
}

/// The grid of tiles over `input`.
fn make(input: &FormInput, ctx: &DrawCtx) -> TileGrid {
    // one tile per record, in the order of the records
    let tiles = tiles(input, &*ctx.say)
        .into_iter()
        .zip(&input.rows)
        .map(|(tile, row)| tile.with_mark(Mark::of(row, ctx)))
        .collect();
    TileGrid::new(tiles).rows(Arc::new(ChoosingRows::in_window(ctx)))
}

/// The tiles, the records they show, the context and the grid last drawn, so the cursor stays where it is: with the room it was drawn for (`None` = the
/// tiles changed since, draw again).
struct Held {
    grid: TileGrid,
    rows: Vec<FormRow>,
    ctx: DrawCtx,
    drawn: Option<(Option<f32>, Grid)>,
}

struct MountedTiles(Mutex<Held>);

impl BlincMounted for MountedTiles {
    fn build(&self, width: f32, _height: f32) -> Div {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let fresh = match &held.drawn {
            Some((Some(room), grid)) if (room - width).abs() < f32::EPSILON => grid.clone(),
            old => {
                let fresh = held.grid.grid(width);
                if let Some((row, col)) = old.as_ref().and_then(|(_, g)| g.cursor()) {
                    fresh.go_to(&row, &col);
                }
                fresh
            }
        };
        held.drawn = Some((Some(width), fresh.clone()));
        held.grid.frame(width, &fresh)
    }
}

impl Mounted for MountedTiles {
    fn refresh(&self, input: FormInput) {
        let (choosing, before) = {
            let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            held.grid = make(&input, &held.ctx);
            held.drawn = held.drawn.take().map(|(_, grid)| (None, grid));
            let before = std::mem::replace(&mut held.rows, input.rows.clone());
            (ChoosingRows::in_window(&held.ctx), before)
        };
        // told outside the lock: whoever hears the choice may draw these tiles at once
        choosing.drop_removed(&before, &input);
    }

    fn key(&self, key: Key) -> bool {
        let (tiles, grid) = {
            let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            let Some((_, grid)) = &held.drawn else {
                return false;
            };
            (held.grid.clone(), grid.clone())
        };
        tiles.press(&grid, KeyEvent::new(key))
    }
}
