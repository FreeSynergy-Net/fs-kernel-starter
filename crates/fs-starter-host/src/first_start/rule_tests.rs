//! Proves: the one rule asks only for a real window and `fs-starter me` of the person, and never for picture, steps, sample data, check-system or a bot seat.
//!
//! Pattern: Fake objects (test doubles for the ports, see `fakes.rs`).
use super::rule::{FirstStartRule, Move, Run, Seat};

const REAL: Run = Run::Window {
    picture: false,
    steps: false,
    sample_data: false,
};

#[test]
fn only_a_real_window_and_the_me_command_of_the_person_ask() {
    assert_eq!(FirstStartRule::decide(Seat::Person, REAL), Move::Ask);
    assert_eq!(
        FirstStartRule::decide(Seat::Person, Run::MeCommand),
        Move::Ask
    );
}

#[test]
fn picture_steps_and_sample_data_never_touch_the_person() {
    for (picture, steps, sample_data) in [
        (true, false, false),
        (false, true, false),
        (false, false, true),
        (true, true, false),
        (true, true, true),
    ] {
        let run = Run::Window {
            picture,
            steps,
            sample_data,
        };
        for seat in [Seat::Person, Seat::Bot, Seat::Run, Seat::Unnamed] {
            assert_eq!(FirstStartRule::decide(seat, run), Move::Nothing);
        }
    }
}

#[test]
fn check_system_only_reports_and_never_asks() {
    for seat in [Seat::Person, Seat::Bot, Seat::Run] {
        assert_eq!(FirstStartRule::decide(seat, Run::CheckSystem), Move::Report);
    }
}

#[test]
fn a_bot_or_run_seat_never_asks_it_only_reports() {
    for seat in [Seat::Bot, Seat::Run] {
        assert_eq!(FirstStartRule::decide(seat, REAL), Move::Report);
        assert_eq!(FirstStartRule::decide(seat, Run::MeCommand), Move::Report);
    }
}

#[test]
fn a_host_that_names_no_seat_does_nothing_anywhere() {
    for run in [REAL, Run::CheckSystem, Run::MeCommand] {
        assert_eq!(FirstStartRule::decide(Seat::Unnamed, run), Move::Nothing);
    }
}

#[test]
fn the_flags_come_from_the_words_of_the_window() {
    let config = fs_forms_run::Config {
        sample_data: true,
        ..fs_forms_run::Config::default()
    };
    assert_eq!(
        FirstStartRule::decide(Seat::Person, Run::window(&config)),
        Move::Nothing
    );
    assert_eq!(
        FirstStartRule::decide(Seat::Person, Run::window(&fs_forms_run::Config::default())),
        Move::Ask
    );
}
