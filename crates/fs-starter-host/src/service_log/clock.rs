//! The clock of the service log: the ONE place of the starter that asks the system for "now" for a log header.
//!
//! Pattern: Strategy (a clock behind a trait, so a test fixes the time) + Value object (`Stamp`, RFC 3339 in UTC).

use std::time::{SystemTime, UNIX_EPOCH};

/// What the time of a header comes from.
pub trait Clock: Send + Sync {
    /// The moment as an RFC 3339 text in UTC, e.g. `2026-12-14T09:30:05Z`.
    fn stamp(&self) -> String;
}

/// The system clock.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn stamp(&self) -> String {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        rfc3339(secs)
    }
}

/// Seconds since 1970 as `YYYY-MM-DDThh:mm:ssZ` (the civil-from-days rule of the proleptic Gregorian calendar).
#[must_use]
pub fn rfc3339(secs: u64) -> String {
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
    let rest = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3_600,
        rest % 3_600 / 60,
        rest % 60
    )
}

#[cfg(test)]
mod tests {
    use super::rfc3339;

    #[test]
    fn known_moments() {
        assert_eq!(rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339(951_782_400 + 86_399), "2000-02-29T23:59:59Z");
        assert_eq!(rfc3339(1_797_240_605), "2026-12-14T09:30:05Z");
    }
}
