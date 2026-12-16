//! The mark `point`.
//!
//! Pattern: Strategy – one object of [`Mark`]; the geometry is in `layout::point`.

use fs_kernel_registry::Keyed;

use super::{Mark, Plot};
use crate::layout::axis::Axis;
use crate::layout::cats::Cats;
use crate::layout::ctx::{Ctx, shape_of};
use crate::layout::legend::SYMBOL;
use crate::scene::{Item, Paint, Scene};

#[derive(Debug)]
pub(super) struct Point;

impl Keyed for Point {
    fn key(&self) -> &'static str {
        "point"
    }
}

impl Mark for Point {
    fn rank(&self) -> u16 {
        40
    }
    fn allows_stack_off(&self) -> bool {
        true
    }
    fn plot(&self, _: &Ctx<'_>, _: &[Option<Cats>; 2]) -> Box<dyn Plot> {
        Box::new(Points)
    }
    fn swatch(&self, i: usize, x: f32, mid: f32, out: &mut Scene) {
        out.items.push(Item::Marker {
            at: [x + SYMBOL / 2.0, mid],
            shape: shape_of(i),
            radius: 3.5,
            paint: Paint::Series(i),
            filled: false,
            opacity: 1.0,
        });
    }
}

struct Points;

impl Plot for Points {
    fn draw(&self, c: &Ctx<'_>, x: &Axis, y: &Axis, plot: [f32; 4], out: &mut Scene) {
        crate::layout::point::draw(c, x, y, plot, out);
    }
}
