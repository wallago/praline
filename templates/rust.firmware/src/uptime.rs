//! How long the firmware has been running, as the heartbeat logs it.

use std::time::Duration;

/// `elapsed` as `1h 02m 03s`, dropping the hours below one.
#[must_use]
pub fn format(elapsed: Duration) -> String {
    let secs = elapsed.as_secs();
    let (hours, mins, secs) = (secs / 3600, secs / 60 % 60, secs % 60);
    if hours > 0 {
        format!("{hours}h {mins:02}m {secs:02}s")
    } else {
        format!("{mins}m {secs:02}s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn below_an_hour_shows_minutes_and_seconds() {
        assert_eq!(format(Duration::from_secs(63)), "1m 03s");
    }

    #[test]
    fn hours_pad_minutes_and_seconds() {
        assert_eq!(format(Duration::from_secs(3723)), "1h 02m 03s");
    }

    #[test]
    fn sub_second_parts_are_dropped() {
        assert_eq!(format(Duration::from_millis(999)), "0m 00s");
    }
}
