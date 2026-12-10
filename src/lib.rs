//! Springs, entrances and stagger for GPUI.
//!
//! The motion half of a UI: a [`Spring`] described the way Framer Motion
//! describes one (stiffness, damping, mass), an [`Enter`] that fades and
//! travels an element into place, [`stagger_delay`] to space a group of
//! entrances, [`count_up`] for a figure that counts from zero, and [`glide`]
//! for the progress of an eased move. One global speed factor
//! ([`speed::set`]) stretches all of them, so a capture can catch an
//! animation half way.
//!
//! Nothing here knows about a zoom or a theme. Offsets are [`gpui::Pixels`]
//! that the caller has already scaled, and the durations a caller picks are
//! its own.
//!
//! ```
//! use std::time::Duration;
//!
//! use gpui::{div, px, prelude::*};
//! use gpui_kinetic::{Enter, EnterExt as _, SNAPPY, stagger_delay};
//!
//! // Row `index` slides in from the left, a little after the row above.
//! fn row(index: usize) -> impl IntoElement {
//!     let wait = stagger_delay(index, Duration::from_millis(30), 12);
//!     div()
//!         .child("A row")
//!         .enter(("row", index), Enter::slide(px(20.0), SNAPPY).after(wait))
//! }
//! ```
//!
//! An unofficial port of Motion's spring semantics, not affiliated with Motion.

#![forbid(unsafe_code)]

pub mod count;
pub mod enter;
pub mod glide;
pub mod speed;
pub mod spring;
pub mod stagger;

pub use count::count_up;
pub use enter::{Enter, EnterExt};
pub use glide::glide;
// `speed::set` stays under its module: a bare `set` says nothing at the root.
pub use speed::{parse_scale, scale, scaled};
pub use spring::{BOUNCY, GENTLE, SNAPPY, Spring};
pub use stagger::stagger_delay;
