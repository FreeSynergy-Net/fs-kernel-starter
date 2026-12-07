//! The walk over the places, over made-up holders.
//!
//! Pattern: Table test (one row per line-up of holders).

use super::{FULL, Found, Step, walk};

/// One made-up place: `f` free, `r` a window of a replaced file, `h` any other window (current, foreign user, stranger).
fn run(places: &str) -> Result<Step<()>, String> {
    walk(|k| {
        Ok(match places.chars().nth(usize::from(k) - 1) {
            Some('r') => Found::Replaced,
            Some('h') => Found::Held,
            _ => Found::Free(()),
        })
    })
}

#[test]
fn a_replaced_window_is_passed_by_and_everything_else_is_as_before() {
    for (places, end) in [
        ("f", Ok(Step::Take(1, ()))),
        ("h", Ok(Step::HandOver(1))),
        ("rf", Ok(Step::Take(2, ()))),
        ("rh", Ok(Step::HandOver(2))),
        ("rrh", Ok(Step::HandOver(3))),
        ("hr", Ok(Step::HandOver(1))),
        ("rrrrrrrrr", Err(FULL.to_owned())),
    ] {
        assert_eq!(run(places), end, "{places}");
    }
}

#[test]
fn an_error_at_a_place_ends_the_walk() {
    let end: Result<Step<()>, String> = walk(|_| Err("no".to_owned()));
    assert_eq!(end, Err("no".to_owned()));
}
