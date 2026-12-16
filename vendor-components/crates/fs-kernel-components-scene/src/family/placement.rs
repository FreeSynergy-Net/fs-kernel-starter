//! Where a thing is: a value, not a component.
//!
//! Pattern: Value Object – wraps `scene.place` and `scene.body`, parsed once.

use fs_components_form::component::BodyWord;
use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;
use fs_types::value_kind::Written;

/// Pattern: Value Object – translation, rotation, scale (ten numbers, glTF) and the body word.
#[derive(Clone, Debug, PartialEq)]
pub struct Placement {
    place: [f32; 10],
    body: BodyWord,
}

impl Placement {
    /// Read the two scene fields.
    ///
    /// # Errors
    /// Not ten numbers, or not a body word.
    pub fn parse(place: &Written, body: &Written) -> Result<Self, TypeProblem> {
        let mut numbers = [0.0_f32; 10];
        let mut written = place.as_str().split_whitespace();
        for number in &mut numbers {
            let text = written.next().ok_or(TypeProblem::Empty)?;
            *number = text
                .parse()
                .ok()
                .filter(|n: &f32| n.is_finite())
                .ok_or(TypeProblem::Character)?;
        }
        if written.next().is_some() {
            return Err(TypeProblem::TooLong);
        }
        Ok(Self {
            place: numbers,
            body: BodyWord::parse(body.as_str())?,
        })
    }

    /// The numbers, for the stage (the outer edge).
    #[must_use]
    pub fn trs(&self) -> &[f32; 10] {
        &self.place
    }

    /// The body word, for the stage (the outer edge).
    #[must_use]
    pub fn body(&self) -> &BodyWord {
        &self.body
    }
}
