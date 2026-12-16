//! The mark `line`, and what it shares with the area: both are paths over an independent x.
//!
//! Pattern: Strategy – one object of [`Mark`]; the geometry is in `layout::line`.

use fs_kernel_registry::Keyed;

use super::{Mark, Plot};
use crate::layout::axis::Axis;
use crate::layout::cats::Cats;
use crate::layout::ctx::{Ctx, dash_of};
use crate::layout::dash;
use crate::layout::legend::LINE_SAMPLE;
use crate::layout::line::Lines;
use crate::scene::{Item, Paint, Scene};
use crate::spec::{ChannelDef, FieldType, SpecError};

#[derive(Debug)]
pub(super) struct Line;

impl Keyed for Line {
    fn key(&self) -> &'static str {
        "line"
    }
}

/// The two positions of a path: a quantitative y, no aggregated number on x.
pub(super) fn check_path(x: &ChannelDef, y: &ChannelDef) -> Result<(), SpecError> {
    if y.ftype != FieldType::Quantitative {
        return Err(SpecError::outside(
            "/encoding/y/type",
            "line and area need a quantitative y (swapped axes are not supported)",
        ));
    }
    if x.ftype == FieldType::Quantitative && x.aggregate.is_some() {
        return Err(SpecError::outside(
            "/encoding/x/aggregate",
            "an aggregated x on a line is not supported",
        ));
    }
    Ok(())
}

impl Mark for Line {
    fn rank(&self) -> u16 {
        20
    }
    fn is_path(&self) -> bool {
        true
    }
    fn check_position(&self, x: &ChannelDef, y: &ChannelDef) -> Result<(), SpecError> {
        check_path(x, y)
    }
    fn allows_stack_off(&self) -> bool {
        true
    }
    fn plot(&self, c: &Ctx<'_>, _: &[Option<Cats>; 2]) -> Box<dyn Plot> {
        // a series of one point alone is drawn as a symbol so it does not vanish
        Box::new(Lines::new(c, false, true))
    }
    fn legend_width(&self) -> f32 {
        LINE_SAMPLE
    }
    fn swatch(&self, i: usize, x: f32, mid: f32, out: &mut Scene) {
        for points in dash::pieces(&[[x, mid], [x + LINE_SAMPLE, mid]], dash_of(i)) {
            out.items.push(Item::Path {
                points,
                paint: Paint::Series(i),
                width: 2.0,
            });
        }
    }
}

impl Plot for Lines {
    fn range(&self, axis: usize, plain: Option<(f64, f64)>) -> Option<(f64, f64)> {
        // the y axis is the one of the paths, also when there is nothing on it
        if axis == 1 { self.range() } else { plain }
    }
    fn draw(&self, c: &Ctx<'_>, x: &Axis, y: &Axis, plot: [f32; 4], out: &mut Scene) {
        self.draw(c, x, y, plot, out);
    }
}
