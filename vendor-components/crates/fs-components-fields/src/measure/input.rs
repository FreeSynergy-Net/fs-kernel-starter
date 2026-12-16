//! Input of a measure: the amount (the number input) and the unit chooser (the choice input) side by side.
//!
//! Pattern: Adapter + Composite over [`FieldInput`] (number) and [`ChoiceInput`] (unit); the value handed out is a
//! [`Measure`], parsed once at this edge (parse, don't validate). The units come from a [`UnitSource`]; a preferred unit only
//! starts a NEW value, it never changes a given one.

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::div;
use fs_types::{Measure, UnitRef};

use super::show::unit_label;
use super::units::UnitSource;
use crate::Problem;
use crate::number_format::NumberFormat;
use crate::view::{ChoiceInput, FieldInput, Look, Say};

/// Called with the measure after every change: `None` while no amount is typed or the parts are not (yet) a measure.
pub type OnMeasure = Arc<dyn Fn(Option<&Measure>) + Send + Sync>;

/// The caption of the inner inputs is the measure's own, drawn once above both.
struct NoCaption(Arc<dyn Say>);

impl Say for NoCaption {
    fn say(&self, key: &str) -> String {
        if key.starts_with("field.") {
            String::new()
        } else {
            self.0.say(key)
        }
    }

    fn number_format(&self) -> NumberFormat {
        self.0.number_format()
    }
}

/// The input of a `Measure` field. Make it once per field and keep it; call [`MeasureInput::build`] each time the form is drawn.
#[derive(Clone)]
pub struct MeasureInput {
    look: Look,
    say: Arc<dyn Say>,
    units: Arc<dyn UnitSource>,
    /// How the amount is typed and read: the number format of the `Say` (the reader's language).
    format: NumberFormat,
    number: FieldInput,
    unit: ChoiceInput,
    on_change: Arc<Mutex<Option<OnMeasure>>>,
}

impl MeasureInput {
    /// An empty input offering the units of `units`; a preferred unit of the source is chosen at the start.
    pub fn new(look: Look, say: Arc<dyn Say>, units: Arc<dyn UnitSource>) -> Self {
        let listener: Arc<Mutex<Option<OnMeasure>>> = Arc::new(Mutex::new(None));
        let quiet: Arc<dyn Say> = Arc::new(NoCaption(Arc::clone(&say)));
        let keys: Vec<String> = units.units().iter().map(UnitRef::canonical).collect();
        let shared = Arc::new(Mutex::new((String::new(), String::new())));
        let format = say.number_format();
        let (n_shared, n_listener, n_units) = (
            Arc::clone(&shared),
            Arc::clone(&listener),
            Arc::clone(&units),
        );
        let number = FieldInput::number(look, Arc::clone(&quiet))
            .name("measure-value")
            .on_change(move |text| {
                text.clone_into(&mut n_shared.lock().unwrap_or_else(PoisonError::into_inner).0);
                tell(&n_shared, &n_listener, n_units.as_ref(), format);
            });
        let (u_shared, u_listener, u_units) = (
            Arc::clone(&shared),
            Arc::clone(&listener),
            Arc::clone(&units),
        );
        let mut unit = ChoiceInput::new(look, quiet, "unit", keys)
            .name("measure-unit")
            .on_change(move |key| {
                key.clone_into(&mut u_shared.lock().unwrap_or_else(PoisonError::into_inner).1);
                tell(&u_shared, &u_listener, u_units.as_ref(), format);
            });
        if let Some(start) = units.preferred() {
            unit = unit.value(&start.canonical());
        }
        Self {
            look,
            say,
            units,
            format,
            number,
            unit,
            on_change: listener,
        }
    }

    /// Start with this measure (its unit replaces the preferred one, even when the source does not offer it: the problem is shown,
    /// the value is not changed).
    #[must_use]
    pub fn value(mut self, measure: &Measure) -> Self {
        self.number = self.number.value(&measure.value.to_string());
        self.unit = self.unit.value(&measure.unit.canonical());
        self
    }

    /// Start with this amount exactly as a person typed it (in the number format of the `Say`) and this unit: nothing is read or
    /// converted, so a text the format refuses comes back as a problem of [`MeasureInput::measure`].
    #[must_use]
    pub fn typed(mut self, amount: &str, unit: &UnitRef) -> Self {
        self.number = self.number.typed(vec![amount.to_owned()]);
        self.unit = self.unit.value(&unit.canonical());
        self
    }

    /// Call this with the measure after every change.
    #[must_use]
    pub fn on_change(self, f: impl Fn(Option<&Measure>) + Send + Sync + 'static) -> Self {
        *self
            .on_change
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(Arc::new(f));
        self
    }

    /// The measure now: `Ok(None)` while no amount is typed.
    ///
    /// # Errors
    /// [`Problem::NotANumber`] for an amount that is no decimal, [`Problem::Incomplete`] for an amount without a unit,
    /// [`Problem::NotInList`] for a unit the source does not offer.
    pub fn measure(&self) -> Result<Option<Measure>, Problem> {
        read(
            &self.number.text(),
            &self.unit.text(),
            self.units.as_ref(),
            self.format,
        )
    }

    /// What is wrong with the parts now.
    pub fn problem(&self) -> Option<Problem> {
        self.measure().err()
    }

    /// The word of a unit as the chooser shows it.
    pub fn label_of(&self, unit: &UnitRef) -> String {
        unit_label(unit, self.say.as_ref())
    }

    /// The element to place in a layout.
    pub fn build(&self) -> impl fs_components_widgets::Element + use<> {
        let (s, pal) = (self.look.style, self.look.palette());
        let caption = self.say.say("field.measure");
        let mut root = div()
            .class("fs-field-input")
            .flex_col()
            .gap_px(s.spacing.xs)
            .w_full();
        if !caption.is_empty() {
            root = root.child(self.look.text(caption, s.text.caption, pal.text_weak));
        }
        root.child(
            div()
                .flex_row()
                .items_start()
                .gap_px(s.spacing.xs)
                .w_full()
                .child(
                    div()
                        .flex_grow_value(1.0)
                        .min_w(0.0)
                        .child(self.number.build()),
                )
                .child(self.unit.build()),
        )
    }
}

/// The two typed parts as a measure (parse once, here).
fn read(
    amount: &str,
    unit: &str,
    units: &dyn UnitSource,
    format: NumberFormat,
) -> Result<Option<Measure>, Problem> {
    let Some(value) = format.parse(amount)? else {
        return Ok(None);
    };
    if unit.trim().is_empty() {
        return Err(Problem::Incomplete);
    }
    let unit = UnitRef::parse(unit).map_err(|_| Problem::NotInList)?;
    if !units.offers(&unit) {
        return Err(Problem::NotInList);
    }
    Ok(Some(Measure::new(value, unit)))
}

fn tell(
    parts: &Mutex<(String, String)>,
    listener: &Mutex<Option<OnMeasure>>,
    units: &dyn UnitSource,
    format: NumberFormat,
) {
    let (amount, unit) = parts.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let measure = read(&amount, &unit, units, format).ok().flatten();
    if let Some(f) = listener
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
    {
        f(measure.as_ref());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::measure::UnitList;

    const CANONICAL: NumberFormat = NumberFormat::canonical_form();

    #[test]
    fn the_parts_are_read_once_and_each_wrong_part_has_its_problem() {
        let eur = UnitRef::currency("EUR").unwrap();
        let units = UnitList::new(vec![eur.clone()]);
        assert_eq!(read("", "iso4217:EUR", &units, CANONICAL), Ok(None));
        assert_eq!(
            read("1,5", "iso4217:EUR", &units, CANONICAL),
            Err(Problem::AmbiguousNumber)
        );
        assert_eq!(read("1.5", "", &units, CANONICAL), Err(Problem::Incomplete));
        assert_eq!(
            read("1.5", "iso4217:USD", &units, CANONICAL),
            Err(Problem::NotInList)
        );
        assert_eq!(
            read("1.5", "nonsense", &units, CANONICAL),
            Err(Problem::NotInList)
        );
        let got = read(" 1.50 ", "iso4217:EUR", &units, CANONICAL)
            .unwrap()
            .unwrap();
        assert_eq!(
            got.to_parts(),
            ("1.50".to_owned(), "iso4217:EUR".to_owned())
        );
    }
}
