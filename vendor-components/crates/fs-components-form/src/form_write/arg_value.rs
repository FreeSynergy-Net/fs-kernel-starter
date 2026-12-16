//! The arguments of a call: one value and its channel name.
//!
//! Pattern: Value Object – the value of an argument and the argument itself.

/// One value of an argument. The kinds are those of the form channels (`text`, `number`, `flag`, `time`, `reference`).
///
/// `Clear` is the one way to say "this field has no value any more" for EVERY kind (text, number, date, person, ...): the argument
/// carries the name of the field and `Clear` instead of a value (an empty text is not "clear" - it is an empty text). The host maps it to
/// the removal of the value in the module (JSON `null`, RFC 9553 removal of a property). The dialog sends it for a prefilled field the
/// reader emptied (`Gesture::answered` with the changed fields only).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum WriteValue {
    /// A text (also the id of a column or a reference).
    Text(String),
    /// A number.
    Number(f64),
    /// A flag.
    Flag(bool),
    /// A point in time, as the form writes it (RFC 3339).
    Time(String),
    /// No value any more (see the type): the field is cleared, whatever its kind.
    Clear,
}

/// One argument of a call: the name of the CHANNEL of the form (e.g. `order`), never the field of a module; the host maps it (fs-forms-run, `map`), and the value.
#[derive(Clone, Debug, PartialEq)]
pub struct WriteArg {
    /// The name of the parameter.
    pub name: String,
    /// The value.
    pub value: WriteValue,
}

impl WriteArg {
    /// A text argument.
    pub fn text(name: &str, value: &str) -> Self {
        Self {
            name: name.to_owned(),
            value: WriteValue::Text(value.to_owned()),
        }
    }

    /// A number argument.
    pub fn number(name: &str, value: f64) -> Self {
        Self {
            name: name.to_owned(),
            value: WriteValue::Number(value),
        }
    }
}
