---
tags: [core, gpui-kinetic]
---

# Spring

> A spring as Framer Motion describes one.

## What it does

`Spring` is a spring as three numbers: stiffness, damping and mass. It is the one description of a motion that [[Enter]] and the presets of [[Spring Module]] share. It can turn itself into a GPUI `Animation` that runs from rest at 0 to rest at 1; the caller maps that progress onto an offset, an opacity or a figure.

## Source

- `src/spring.rs` — definition of `Spring`

## How it works

`Spring::new` takes stiffness and damping with a mass of 1, and `mass` sets another one. `response` is the time one swing would take with no damping, and `damping_ratio` is the damping measured against the amount that would just stop an overshoot.

`config` slows the spring by the global factor of [[Speed Module]] and returns a GPUI `SpringConfig`. The private `slowed` divides stiffness by the factor squared and damping by the factor, and keeps the mass. That keeps the damping ratio, so the motion has the same shape and takes the factor times longer.

`animation` samples that configuration with `sampled_easing` until the spring rests, and builds an `Animation` with the resulting length and easing.

## Items

Declared as `pub struct Spring`.

Members:

- `pub const fn new(stiffness: f32, damping: f32) -> Self` — public method, returns `Self`; called by `BOUNCY`, `GENTLE`, `SNAPPY`.
- `pub const fn mass(mut self, mass: f32) -> Self` — public method, returns `Self`.
- `pub fn response(self) -> Duration` — the time one swing would take with no damping: `2π / √(k/m)`.
- `pub fn damping_ratio(self) -> f32` — the damping ratio `c / (2√(km))`. Below 1 the spring overshoots.
- `fn slowed(self, factor: f32) -> Self` — the same motion, `factor` times slower.
- `pub fn config(self) -> SpringConfig` — for `with_spring` and `sampled_easing`, slowed by the global speed factor.
- `pub fn animation(self) -> Animation` — one run of the spring from rest at 0 to rest at 1, as an animation.

## Depends on

- [[Speed Module]] — uses `scale`
- [[Spring Module]] — uses `EPSILON`

## Used by

- [[Spring Module]] — from `BOUNCY`, `GENTLE`, `SNAPPY`
- [[Enter]] — from `Enter`, `rise`, `slide`
- [[Enter Module]] — from `enter`

## Tested by

5 tests inline in `src/spring.rs`.

```sh
cargo test -p gpui-kinetic --lib spring::
```

## What the tests protect

The tests inside `src/spring.rs` hold the maths of `Spring`. `response` and `damping_ratio` give the expected figures for `SNAPPY` and agree with what GPUI computes from the same `SpringConfig`. `slowed` keeps the damping ratio, makes the response time the factor times longer, and with a factor of 1 changes nothing. `animation` has a positive length and its easing runs from 0 to 1.

Not protected: `config` reading the global speed factor, an overshoot above 1 along the way, and bad inputs such as a mass of zero or less.

## Gotchas

- A damping ratio below 1 means the spring overshoots its target and comes back.
- `config` and `animation` read the speed factor when they are called. A spring built before `set` is called on [[Speed Module]] keeps the old speed.
- The mass is not checked. A mass of zero or less gives a nonsense response time.

## See also

- [[_index]]
- [[Spring Module]]
