//! What a mark decides, and the prepared marks of a chart on two axes.
//!
//! Pattern: Strategy – the traits [`Mark`] and [`Plot`]; the objects are one file each beside this one.

use std::fmt;

use fs_kernel_registry::Keyed;

use crate::layout::axis::Axis;
use crate::layout::cats::Cats;
use crate::layout::ctx::Ctx;
use crate::layout::legend::SYMBOL;
use crate::layout::measure::{Measure, Metrics};
use crate::scene::{Item, Paint, Scene};
use crate::spec::{ChannelDef, Encoding, SpecError};

/// Pattern: Strategy – everything one Vega-Lite mark decides. Order rule: messages list the marks by `rank`, the key breaks
/// a tie.
pub(crate) trait Mark: Keyed + fmt::Debug + Send + Sync {
    /// Place in the lists of supported marks.
    fn rank(&self) -> u16;
    /// The text key of its name.
    fn text_key(&self) -> String {
        format!("chart.mark.{}", self.key())
    }

    /// It connects its data: an invalid value breaks the path, points can be overlaid, x is the independent axis.
    fn is_path(&self) -> bool {
        false
    }
    /// It has an inner radius.
    fn takes_inner_radius(&self) -> bool {
        false
    }
    /// Which channels it accepts. The default is a mark on two axes.
    fn check(&self, e: &Encoding) -> Result<(), SpecError> {
        crate::spec::check::cartesian(e, self)
    }
    /// Its own rule for the two positions.
    fn check_position(&self, _x: &ChannelDef, _y: &ChannelDef) -> Result<(), SpecError> {
        Ok(())
    }
    /// An explicit stack means something on this axis.
    fn value_axis(&self, _name: &str, _def: &ChannelDef) -> bool {
        false
    }
    /// `stack: null` is accepted although the mark does not stack.
    fn allows_stack_off(&self) -> bool {
        false
    }

    /// Its values pile up.
    fn stacks(&self) -> bool {
        false
    }
    /// Zero must be in the domain of its values.
    fn forces_zero(&self) -> bool {
        false
    }
    /// Categories get bands, not points.
    fn band_scale(&self) -> bool {
        false
    }
    /// Lay out plot and legend; `frame` is `[pad, top, bottom room, legend width]`. The default is two axes.
    fn lay_out(
        &self,
        c: &Ctx<'_>,
        m: &dyn Measure,
        k: &Metrics,
        frame: [f32; 4],
        scene: &mut Scene,
    ) {
        crate::layout::cartesian::layout(c, m, k, frame, scene);
    }
    /// The prepared marks of a chart on two axes; `cats` are the categories of x and y.
    fn plot(&self, _c: &Ctx<'_>, _cats: &[Option<Cats>; 2]) -> Box<dyn Plot> {
        Box::new(NoPlot)
    }

    /// Width of its sample in the legend.
    fn legend_width(&self) -> f32 {
        SYMBOL
    }
    /// Draw the sample of series `i`, its left edge at `x`, centred on `mid`.
    fn swatch(&self, i: usize, x: f32, mid: f32, out: &mut Scene) {
        out.items.push(Item::Rect {
            x,
            y: mid - SYMBOL / 2.0,
            w: SYMBOL,
            h: SYMBOL,
            paint: Paint::Series(i),
            opacity: 1.0,
        });
    }
}

/// Pattern: Strategy – the prepared marks of one chart on two axes.
pub(crate) trait Plot {
    /// The range of axis `axis` (0 x, 1 y); `plain` is the range of the raw values.
    fn range(&self, _axis: usize, plain: Option<(f64, f64)>) -> Option<(f64, f64)> {
        plain
    }
    /// Draw into `out`; `plot` is `[x, y, w, h]`.
    fn draw(&self, c: &Ctx<'_>, x: &Axis, y: &Axis, plot: [f32; 4], out: &mut Scene);
}

/// A mark that is not drawn on two axes (Null Object).
struct NoPlot;

impl Plot for NoPlot {
    fn draw(&self, _: &Ctx<'_>, _: &Axis, _: &Axis, _: [f32; 4], _: &mut Scene) {}
}
