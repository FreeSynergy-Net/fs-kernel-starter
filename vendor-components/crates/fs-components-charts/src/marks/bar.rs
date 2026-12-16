//! The mark `bar`.
//!
//! Pattern: Strategy – one object of [`Mark`]; the geometry is in `layout::bar`.

use fs_kernel_registry::Keyed;

use super::{Mark, Plot};
use crate::layout::axis::Axis;
use crate::layout::bar::Bars;
use crate::layout::cats::Cats;
use crate::layout::ctx::Ctx;
use crate::scene::Scene;
use crate::spec::{ChannelDef, FieldType, SpecError};

#[derive(Debug)]
pub(super) struct Bar;

impl Keyed for Bar {
    fn key(&self) -> &'static str {
        "bar"
    }
}

impl Mark for Bar {
    fn rank(&self) -> u16 {
        10
    }
    fn check_position(&self, x: &ChannelDef, y: &ChannelDef) -> Result<(), SpecError> {
        let (disc, quant, qname) = if x.ftype.is_discrete() {
            (x, y, "y")
        } else {
            (y, x, "x")
        };
        if !disc.ftype.is_discrete() || quant.ftype != FieldType::Quantitative {
            return Err(SpecError::outside(
                "/encoding",
                "a bar needs one nominal or ordinal axis and one quantitative axis (bars over time or two number axes are not supported)",
            ));
        }
        if quant.scale.zero == Some(false) {
            return Err(SpecError::outside(
                &format!("/encoding/{qname}/scale/zero"),
                "bars without a zero baseline are not supported",
            ));
        }
        Ok(())
    }
    fn value_axis(&self, _: &str, def: &ChannelDef) -> bool {
        def.ftype == FieldType::Quantitative
    }
    fn stacks(&self) -> bool {
        true
    }
    fn forces_zero(&self) -> bool {
        true
    }
    fn band_scale(&self) -> bool {
        true
    }
    fn plot(&self, c: &Ctx<'_>, cats: &[Option<Cats>; 2]) -> Box<dyn Plot> {
        let of_the_discrete_axis = cats[0].as_ref().or(cats[1].as_ref());
        Box::new(Bars::new(
            c,
            of_the_discrete_axis.unwrap_or(&Cats::default()),
        ))
    }
}

impl Plot for Bars {
    fn range(&self, _: usize, _: Option<(f64, f64)>) -> Option<(f64, f64)> {
        Some(self.range())
    }
    fn draw(&self, c: &Ctx<'_>, x: &Axis, y: &Axis, plot: [f32; 4], out: &mut Scene) {
        self.draw(c, x, y, plot, out);
    }
}
