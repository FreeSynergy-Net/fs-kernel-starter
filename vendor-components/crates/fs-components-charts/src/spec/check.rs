//! Which marks accept which channels: the combination rules of the subset.
//!
//! Pattern: Specification (each rule is a pure predicate over the finished `Spec` that refuses with its name; no trait, `check` calls them in a fixed order) — a spec that passes each
//! rule means what Vega-Lite says it means; one that does not is refused with the rule's name.

use super::error::{Result, SpecError};
use super::model::{ChannelDef, Encoding, FieldType, Spec, StackMode};
use crate::marks::Mark;

/// Check the whole spec.
pub(super) fn check(spec: &Spec) -> Result<()> {
    let e = &spec.encoding;
    if let Some(c) = &e.color {
        if c.ftype != FieldType::Nominal {
            return Err(SpecError::outside(
                "/encoding/color/type",
                format!(
                    "colour by a {:?} field is a sequential ramp; only nominal colour is supported",
                    c.ftype
                ),
            ));
        }
        if c.aggregate.is_some() {
            return Err(SpecError::invalid(
                "/encoding/color/aggregate",
                "a colour field is not aggregated",
            ));
        }
    }
    spec.mark.kind.object().check(e)
}

/// The rules of a mark on two axes; `mark` is asked for what differs between them.
pub(crate) fn cartesian<M: Mark + ?Sized>(e: &Encoding, mark: &M) -> Result<()> {
    let word = mark.key();
    if e.theta.is_some() {
        return Err(SpecError::invalid(
            "/encoding/theta",
            "theta belongs to arc marks",
        ));
    }
    let (x, y) = (
        need(e.x.as_ref(), "x", word)?,
        need(e.y.as_ref(), "y", word)?,
    );
    mark.check_position(x, y)?;
    for (name, c) in [("x", x), ("y", y)] {
        // an explicit stack means what Vega-Lite says only on the value axis of a bar or an area
        if let Some(mode) = c.stack
            && !mark.value_axis(name, c)
            && !(mode == StackMode::Off && mark.allows_stack_off())
        {
            return Err(SpecError::outside(
                &format!("/encoding/{name}/stack"),
                format!(
                    "stack on {name} of a {word} is not supported (only the quantitative axis of a bar, the y of an area; stack: null is fine on a line or point)"
                ),
            ));
        }
        if c.scale.zero == Some(true) && c.ftype == FieldType::Temporal {
            return Err(SpecError::invalid(
                &format!("/encoding/{name}/scale/zero"),
                "a time scale has no zero",
            ));
        }
    }
    Ok(())
}

pub(crate) fn need<'a>(
    c: Option<&'a ChannelDef>,
    name: &str,
    word: &str,
) -> Result<&'a ChannelDef> {
    c.ok_or_else(|| {
        SpecError::invalid(
            &format!("/encoding/{name}"),
            format!("a {word} mark needs the \"{name}\" channel"),
        )
    })
}
