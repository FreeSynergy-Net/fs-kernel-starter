//! The mark `arc`: angle and colour instead of two axes.
//!
//! Pattern: Strategy – one object of [`Mark`]; the geometry is in `layout::arc`.

use fs_kernel_registry::Keyed;

use super::Mark;
use crate::layout::build::legend_at;
use crate::layout::ctx::Ctx;
use crate::layout::measure::{Measure, Metrics};
use crate::scene::Scene;
use crate::spec::{Encoding, FieldType, SpecError};

#[derive(Debug)]
pub(super) struct Arc;

impl Keyed for Arc {
    fn key(&self) -> &'static str {
        "arc"
    }
}

impl Mark for Arc {
    fn rank(&self) -> u16 {
        50
    }
    fn takes_inner_radius(&self) -> bool {
        true
    }
    fn check(&self, e: &Encoding) -> Result<(), SpecError> {
        let t = crate::spec::check::need(e.theta.as_ref(), "theta", self.key())?;
        if t.ftype != FieldType::Quantitative {
            return Err(SpecError::invalid(
                "/encoding/theta/type",
                "theta must be quantitative",
            ));
        }
        if e.x.is_some() || e.y.is_some() {
            return Err(SpecError::invalid(
                "/encoding",
                "an arc uses theta and color, not x or y",
            ));
        }
        Ok(())
    }
    fn lay_out(
        &self,
        c: &Ctx<'_>,
        m: &dyn Measure,
        k: &Metrics,
        frame: [f32; 4],
        scene: &mut Scene,
    ) {
        let [pad, top, bottom_room, legend_w] = frame;
        let (w, h) = (scene.width, scene.height);
        let plot = [
            pad,
            top,
            (w - 2.0 * pad - legend_w).max(1.0),
            (h - top - bottom_room).max(1.0),
        ];
        scene.plot = plot;
        legend_at(c, plot, w, m, k, scene);
        crate::layout::arc::draw(c, plot, scene);
    }
}
