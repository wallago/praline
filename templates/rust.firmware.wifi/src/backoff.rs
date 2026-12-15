//! How long to wait before the next connection attempt.

use std::time::Duration;

/// First wait after a failed attempt.
pub const BASE: Duration = Duration::from_secs(1);
/// Longest wait between two attempts.
pub const MAX: Duration = Duration::from_secs(60);

/// The wait after `failures` failed attempts in a row: doubles from [`BASE`],
/// capped at [`MAX`].
#[must_use]
pub fn delay(failures: u32) -> Duration {
    BASE.saturating_mul(1 << failures.min(16)).min(MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles_from_the_base() {
        assert_eq!(delay(0), BASE);
        assert_eq!(delay(3), BASE * 8);
    }

    #[test]
    fn stops_at_the_cap() {
        assert_eq!(delay(10), MAX);
        assert_eq!(delay(u32::MAX), MAX);
    }
}
