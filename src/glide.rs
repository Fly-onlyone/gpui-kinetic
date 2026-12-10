//! The progress of an eased move.

use std::time::Duration;

use crate::speed::scaled;

/// How far a glide, such as a scroll to a heading, has gone after `elapsed`:
/// from 0 to exactly 1 over `total` (stretched by the speed factor), shaped
/// by `easing`. The result stays within 0 and 1 whatever `easing` returns.
pub fn glide(elapsed: Duration, total: Duration, easing: impl Fn(f32) -> f32) -> f32 {
    let total = scaled(total).as_secs_f32();
    if total <= 0.0 {
        return 1.0;
    }
    let progress = elapsed.as_secs_f32() / total;
    if progress >= 1.0 {
        return 1.0;
    }
    easing(progress.max(0.0)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOTAL: Duration = Duration::from_millis(300);

    fn smoothstep(t: f32) -> f32 {
        t * t * (3.0 - 2.0 * t)
    }

    fn at(ms: u64) -> f32 {
        glide(Duration::from_millis(ms), TOTAL, smoothstep)
    }

    #[test]
    fn a_glide_starts_at_zero_and_lands_on_one() {
        assert_eq!(at(0), 0.0);
        assert_eq!(at(300), 1.0);
        assert_eq!(at(1_000), 1.0);
    }

    #[test]
    fn a_glide_follows_its_easing_and_never_goes_back() {
        assert!((at(150) - 0.5).abs() < 1e-6);
        let samples: Vec<f32> = (0..=30).map(|step| at(step * 10)).collect();
        assert!(samples.windows(2).all(|pair| pair[0] <= pair[1]));
        // It leaves rest slowly: the first tenth of the time covers less
        // than a tenth of the way.
        assert!(at(30) < 0.1);
    }

    #[test]
    fn a_glide_is_clamped_whatever_the_easing_does() {
        let overshoot = |t: f32| t * 2.0 - 0.5;
        assert_eq!(glide(Duration::ZERO, TOTAL, overshoot), 0.0);
        assert_eq!(glide(Duration::from_millis(240), TOTAL, overshoot), 1.0);
    }

    #[test]
    fn a_glide_of_no_time_has_arrived() {
        assert_eq!(glide(Duration::ZERO, Duration::ZERO, smoothstep), 1.0);
    }
}
