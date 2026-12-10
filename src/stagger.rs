//! Spacing a group of entrances.

use std::time::Duration;

/// How long item `index` of a staggered group waits before it enters: `step`
/// per item, and no more than `cap` steps in all. Items after the cap enter
/// together with the last staggered one; without it the last row of a long
/// table would arrive seconds late.
pub fn stagger_delay(index: usize, step: Duration, cap: usize) -> Duration {
    step * index.min(cap) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARD: Duration = Duration::from_millis(80);
    const ROW: Duration = Duration::from_millis(30);

    #[test]
    fn stagger_grows_then_stops() {
        assert_eq!(stagger_delay(0, CARD, 12), Duration::ZERO);
        assert_eq!(stagger_delay(3, CARD, 12), Duration::from_millis(240));
        assert_eq!(stagger_delay(3, ROW, 12), Duration::from_millis(90));
        let last = stagger_delay(12, ROW, 12);
        assert_eq!(last, Duration::from_millis(360));
        assert_eq!(stagger_delay(500, ROW, 12), last);
        assert_eq!(stagger_delay(500, CARD, 12), Duration::from_millis(960));
    }

    #[test]
    fn a_cap_of_zero_staggers_nothing() {
        assert_eq!(stagger_delay(7, CARD, 0), Duration::ZERO);
    }
}
