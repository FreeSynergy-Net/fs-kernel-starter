//! The mark `area`.
//!
//! Pattern: Strategy – one object of [`Mark`]; the geometry is in `layout::line`.

use fs_kernel_registry::Keyed;

use super::{Mark, Plot};
use crate::layout::cats::Cats;
use crate::layout::ctx::Ctx;
use crate::layout::line::Lines;
use crate::spec::{ChannelDef, SpecError};

#[derive(Debug)]
pub(super) struct Area;

impl Keyed for Area {
    fn key(&self) -> &'static str {
        "area"
    }
}

impl Mark for Area {
    fn rank(&self) -> u16 {
        30
    }
    fn is_path(&self) -> bool {
        true
    }
    fn check_position(&self, x: &ChannelDef, y: &ChannelDef) -> Result<(), SpecError> {
        super::line::check_path(x, y)
    }
    fn value_axis(&self, name: &str, _: &ChannelDef) -> bool {
        name == "y"
    }
    fn stacks(&self) -> bool {
        true
    }
    fn plot(&self, c: &Ctx<'_>, _: &[Option<Cats>; 2]) -> Box<dyn Plot> {
        Box::new(Lines::new(c, true, false))
    }
}
