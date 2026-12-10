//! Springs, described the way Framer Motion describes them.
//!
//! Framer Motion describes a spring by stiffness, damping and mass, and so
//! does GPUI, so the values carry over as they are. Motion 15.0.1 still takes
//! them as physics, where stiffness, damping and mass override duration and
//! bounce (`motion-dom`, `animation/generators/spring.mjs`); all three presets
//! here are underdamped, which its rewritten overdamped path does not touch.

use std::time::Duration;

use gpui::{Animation, SpringConfig, sampled_easing};

use crate::speed::scale;

/// A spring as Framer Motion describes one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring {
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
}

/// `spring.snappy`: the default for things that enter or follow the pointer.
pub const SNAPPY: Spring = Spring::new(400.0, 30.0);
/// `spring.bouncy`: overshoots; for dialogs and small accents.
pub const BOUNCY: Spring = Spring::new(300.0, 20.0).mass(0.8);
/// `spring.gentle`: slow and soft; for single elements and counters.
pub const GENTLE: Spring = Spring::new(200.0, 25.0);

/// Springs settle to within this share of their travel.
const EPSILON: f32 = 0.001;

impl Spring {
    pub const fn new(stiffness: f32, damping: f32) -> Self {
        Self {
            stiffness,
            damping,
            mass: 1.0,
        }
    }

    pub const fn mass(mut self, mass: f32) -> Self {
        self.mass = mass;
        self
    }

    /// The time one swing would take with no damping: `2π / √(k/m)`.
    pub fn response(self) -> Duration {
        Duration::from_secs_f32(std::f32::consts::TAU / (self.stiffness / self.mass).sqrt())
    }

    /// The damping ratio `c / (2√(km))`. Below 1 the spring overshoots.
    pub fn damping_ratio(self) -> f32 {
        self.damping / (2.0 * (self.stiffness * self.mass).sqrt())
    }

    /// The same motion, `factor` times slower.
    fn slowed(self, factor: f32) -> Self {
        Self {
            stiffness: self.stiffness / (factor * factor),
            damping: self.damping / factor,
            mass: self.mass,
        }
    }

    /// For `with_spring` and [`sampled_easing`], slowed by the global speed
    /// factor.
    pub fn config(self) -> SpringConfig {
        let spring = self.slowed(scale());
        SpringConfig::new(spring.stiffness, spring.damping, spring.mass)
    }

    /// One run of the spring from rest at 0 to rest at 1, as an animation.
    pub fn animation(self) -> Animation {
        let (travel, easing) = sampled_easing(self.config(), EPSILON);
        Animation::new(travel).with_easing(easing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_presets_are_framer_motions_values() {
        assert_eq!(
            SNAPPY,
            Spring {
                stiffness: 400.0,
                damping: 30.0,
                mass: 1.0
            }
        );
        assert_eq!(
            BOUNCY,
            Spring {
                stiffness: 300.0,
                damping: 20.0,
                mass: 0.8
            }
        );
        assert_eq!(GENTLE, Spring::new(200.0, 25.0));
    }

    #[test]
    fn a_spring_converts_to_response_and_ratio() {
        // k = 400, m = 1: ω₀ = 20 rad/s, so one swing takes 2π/20 s.
        assert!((SNAPPY.response().as_secs_f32() - 0.314_16).abs() < 1e-4);
        // c / (2√(km)) = 30 / 40.
        assert!((SNAPPY.damping_ratio() - 0.75).abs() < 1e-6);
        // Only the bouncy spring is meant to overshoot visibly.
        assert!(BOUNCY.damping_ratio() < SNAPPY.damping_ratio());
        assert!(BOUNCY.damping_ratio() < 0.7);
        assert!(GENTLE.damping_ratio() > 0.85);
    }

    #[test]
    fn the_conversion_round_trips_through_gpui() {
        for spring in [SNAPPY, BOUNCY, GENTLE] {
            let config = SpringConfig::new(spring.stiffness, spring.damping, spring.mass);
            let (frequency, ratio) = config.canonical();
            let response = std::f32::consts::TAU / frequency;
            assert!((spring.response().as_secs_f32() - response).abs() < 1e-5);
            assert!((spring.damping_ratio() - ratio).abs() < 1e-5);
        }
    }

    #[test]
    fn a_slowed_spring_keeps_its_shape() {
        let slow = SNAPPY.slowed(10.0);
        assert!((slow.damping_ratio() - SNAPPY.damping_ratio()).abs() < 1e-5);
        let ratio = slow.response().as_secs_f32() / SNAPPY.response().as_secs_f32();
        assert!((ratio - 10.0).abs() < 1e-3, "{ratio}");
        assert_eq!(SNAPPY.slowed(1.0), SNAPPY);
    }

    #[test]
    fn a_spring_animation_runs_from_rest_to_rest() {
        let animation = SNAPPY.animation();
        assert!(animation.duration > Duration::ZERO);
        assert!((animation.easing)(0.0).abs() < 1e-3);
        assert!(((animation.easing)(1.0) - 1.0).abs() < 1e-3);
    }
}
