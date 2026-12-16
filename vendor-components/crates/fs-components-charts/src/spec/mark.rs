//! Reading `mark`.
//!
//! Pattern: none (one pure function; the supported names are asked from the registry of marks first) — and a named refusal
//! for the Vega-Lite marks the subset does not have.

use serde_json::Value;

use super::error::{Result, SpecError};
use super::json::Obj;
use super::model::MarkDef;
use crate::marks::MarkKind;

const OTHER_MARKS: [&str; 14] = [
    "rect",
    "rule",
    "text",
    "tick",
    "circle",
    "square",
    "trail",
    "geoshape",
    "boxplot",
    "errorbar",
    "errorband",
    "image",
    "arc3d",
    "area3d",
];

/// Read a mark given as a string or as an object with `type`.
pub(super) fn mark(value: &Value, path: &str) -> Result<MarkDef> {
    let mut def = MarkDef {
        kind: MarkKind::Point,
        inner_radius: 0.0,
        point: false,
    };
    match value {
        Value::String(name) => def.kind = kind(name, path)?,
        Value::Object(_) => {
            let mut o = Obj::new(value, path)?;
            let name = o
                .string("type")?
                .ok_or_else(|| SpecError::invalid(path, "the mark needs a \"type\""))?;
            def.kind = kind(&name, &o.at("type"))?;
            if let Some(r) = o.number("innerRadius")? {
                if !def.kind.object().takes_inner_radius() || r < 0.0 {
                    return Err(SpecError::invalid(
                        &o.at("innerRadius"),
                        "innerRadius is for arc marks and not negative",
                    ));
                }
                def.inner_radius = r;
            }
            if let Some(p) = o.boolean("point")? {
                if !def.kind.is_path() {
                    return Err(SpecError::invalid(
                        &o.at("point"),
                        "point overlays belong to line and area",
                    ));
                }
                def.point = p;
            }
            if let Some(i) = o.string("interpolate")?
                && (i != "linear" || !def.kind.is_path())
            {
                return Err(SpecError::outside(
                    &o.at("interpolate"),
                    format!("interpolate \"{i}\" is not supported (only linear, on line and area)"),
                ));
            }
            o.finish()?;
        }
        other => {
            return Err(SpecError::invalid(
                path,
                format!("the mark must be a string or an object, found {other}"),
            ));
        }
    }
    Ok(def)
}

fn kind(name: &str, path: &str) -> Result<MarkKind> {
    if let Some(kind) = MarkKind::named(name) {
        return Ok(kind);
    }
    if OTHER_MARKS.contains(&name) {
        return Err(SpecError::outside(
            path,
            format!("mark \"{name}\" is not supported ({})", MarkKind::words()),
        ));
    }
    Err(SpecError::invalid(
        path,
        format!("\"{name}\" is not a Vega-Lite mark"),
    ))
}
