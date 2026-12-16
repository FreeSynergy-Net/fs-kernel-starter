//! The input of a time of day: the field and the list of the time picker.
//!
//! Pattern: Adapter — [`TimePicker`] as a [`WhenFace`]; whether the text is a time is asked of the date-time field's rule.

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use fs_components_fields::{Kind, Problem};

use crate::input::{WhenFace, WhenSetup};
use crate::timepicker::{TimePicker, TimeSink, parse_minute};

pub(super) struct Clock(TimePicker);

impl Clock {
    pub(super) fn make(setup: &WhenSetup) -> Arc<dyn WhenFace> {
        let text = setup.parts.first().unwrap_or(&setup.value).clone();
        let changed = Arc::clone(&setup.changed);
        let sink: Arc<dyn TimeSink> = Arc::new(move |_: &str| changed());
        let picker = TimePicker::new(
            &setup.id,
            parse_minute(&text),
            setup.look,
            Arc::clone(&setup.say),
            &setup.locale,
            Some(sink),
        )
        .seeded(&text);
        Arc::new(Self(picker))
    }
}

impl WhenFace for Clock {
    fn parts(&self) -> Vec<String> {
        vec![self.text()]
    }

    fn text(&self) -> String {
        self.0.raw()
    }

    fn problem(&self) -> Option<Problem> {
        let text = self.text();
        if text.trim().is_empty() {
            return None;
        }
        // one rule of what a clock time is: the one of the date-time field, asked with a day that exists
        let parts = ["2000-01-01".to_owned(), text.trim().to_owned()];
        Kind::DateTime.field().problem(&parts)
    }

    fn build(&self) -> Div {
        div().w_full().child(self.0.build())
    }
}
