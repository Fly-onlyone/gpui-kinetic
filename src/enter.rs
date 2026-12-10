//! Entrances: an element fades in and travels into place on a spring.
//!
//! GPUI cannot scale an element, so an entrance keeps Framer's fade and
//! travel and leaves out its scale.

use std::time::Duration;

use gpui::{
    Animation, AnimationElement, AnimationExt as _, ElementId, IntoElement, Pixels, Styled,
};

use crate::speed::scaled;
use crate::spring::Spring;

/// An entrance: where the element comes from, on which spring, after what
/// wait.
///
/// The offsets are [`Pixels`] exactly as given. A caller that zooms its UI
/// scales them before it builds the entrance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Enter {
    /// Offset the element starts at.
    pub from: (Pixels, Pixels),
    pub spring: Spring,
    pub delay: Duration,
}

impl Enter {
    /// Comes up from `distance` below. A negative distance drops in from
    /// above.
    pub const fn rise(distance: Pixels, spring: Spring) -> Self {
        Self {
            from: (Pixels::ZERO, distance),
            spring,
            delay: Duration::ZERO,
        }
    }

    /// Comes in from `distance` to the left. A negative distance comes in
    /// from the right.
    pub fn slide(distance: Pixels, spring: Spring) -> Self {
        Self {
            from: (-distance, Pixels::ZERO),
            spring,
            delay: Duration::ZERO,
        }
    }

    /// Waits `delay` before it starts.
    pub const fn after(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Where the element is and how visible, `progress` of the way in.
    /// `progress` may pass 1 while the spring overshoots; the offset follows
    /// it and the opacity does not.
    pub fn at(self, progress: f32) -> (Pixels, Pixels, f32) {
        let left = 1.0 - progress;
        (
            self.from.0 * left,
            self.from.1 * left,
            progress.clamp(0.0, 1.0),
        )
    }
}

/// Elements that can make an entrance.
pub trait EnterExt: Styled + IntoElement + Sized + 'static {
    /// Fade and travel into place when the element first appears, and again
    /// whenever `id` changes. Under reduced motion the element is simply
    /// there.
    fn enter(self, id: impl Into<ElementId>, enter: Enter) -> AnimationElement<Self> {
        // The wait is a first animation that holds the element at its start.
        let animations = vec![
            Animation::new(scaled(enter.delay)),
            enter.spring.animation(),
        ];
        self.with_animations(id, animations, move |element, stage, progress| {
            let progress = if stage == 0 { 0.0 } else { progress };
            let (x, y, opacity) = enter.at(progress);
            element.relative().left(x).top(y).opacity(opacity)
        })
    }
}

impl<E: Styled + IntoElement + 'static> EnterExt for E {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spring::{BOUNCY, SNAPPY};
    use gpui::px;

    #[test]
    fn offsets_are_kept_as_given() {
        let rise = Enter::rise(px(30.0), SNAPPY);
        assert_eq!(rise.from, (px(0.0), px(30.0)));
        assert_eq!(rise.spring, SNAPPY);
        assert_eq!(rise.delay, Duration::ZERO);
        let slide = Enter::slide(px(20.0), BOUNCY);
        assert_eq!(slide.from, (px(-20.0), px(0.0)));
        assert_eq!(slide.spring, BOUNCY);
        let drop = Enter::rise(px(-12.0), BOUNCY);
        assert_eq!(drop.from, (px(0.0), px(-12.0)));
    }

    #[test]
    fn a_wait_is_kept() {
        let wait = Duration::from_millis(160);
        assert_eq!(Enter::rise(px(8.0), SNAPPY).after(wait).delay, wait);
    }

    #[test]
    fn an_entrance_ends_in_place_and_fully_visible() {
        for enter in [
            Enter::rise(px(30.0), SNAPPY),
            Enter::rise(px(-8.0), SNAPPY),
            Enter::slide(px(20.0), SNAPPY).after(Duration::from_millis(60)),
        ] {
            let (x, y, opacity) = enter.at(0.0);
            assert_eq!((x, y), enter.from);
            assert_eq!(opacity, 0.0);
            assert_eq!(enter.at(1.0), (px(0.0), px(0.0), 1.0));
        }
    }

    #[test]
    fn an_overshoot_carries_the_element_past_its_place_still_opaque() {
        let (_, y, opacity) = Enter::rise(px(30.0), BOUNCY).at(1.1);
        assert!(y < px(0.0));
        assert_eq!(opacity, 1.0);
    }
}
