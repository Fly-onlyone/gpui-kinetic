---
tags: [core, gpui-kinetic, module]
---

# Spring Module

> Springs, described the way Framer Motion describes them.

## What it does

This module gives a [[Spring]] a name and three ready values. A spring is described by stiffness, damping and mass, the way Framer Motion describes it. GPUI uses the same three numbers, so the values carry over without conversion.

The module offers the presets `SNAPPY`, `BOUNCY` and `GENTLE`, which are the values of the three Framer Motion presets of the same names. The source comment records that Motion 15.0.2 still takes stiffness, damping and mass as physics, and that all three presets are underdamped, which is the case its rewritten overdamped path does not touch. The same Motion version is named under `[package.metadata.upstream]` in `Cargo.toml`, which the weekly upstream check compares with npm.

## Source

- `src/spring.rs` — module `gpui_kinetic::spring`

## How it works

The presets are constants built with `Spring::new` and, for `BOUNCY`, `mass`. `SNAPPY` is the default for things that enter or follow the pointer. `BOUNCY` overshoots and suits dialogs and small accents. `GENTLE` is slow and soft, for single elements and counters.

`EPSILON` is the share of its travel within which a spring counts as settled. `Spring::animation` hands it to GPUI's `sampled_easing`, which samples the spring until it rests and returns the animation time and the easing.

## Items

- [[Spring]] — A spring as Framer Motion describes one.
- `pub const SNAPPY: Spring` — `spring.snappy`: the default for things that enter or follow the pointer.
- `pub const BOUNCY: Spring` — `spring.bouncy`: overshoots; for dialogs and small accents.
- `pub const GENTLE: Spring` — `spring.gentle`: slow and soft; for single elements and counters.
- `const EPSILON: f32` — springs settle to within this share of their travel.

## Depends on

- [[Spring]] — uses `Spring`, `mass`, `new`

## Used by

- [[Spring]] — from `animation`

## Tested by

5 tests inline in `src/spring.rs`.

```sh
cargo test -p gpui-kinetic --lib spring::
```

## What the tests protect

The tests inside the module pin the three preset values to the Framer Motion numbers, so a changed constant fails at once. They check the response time and damping ratio of `SNAPPY` (0.75), the order of the presets by damping, and that the conversion to GPUI's `SpringConfig` gives the same frequency and ratio when GPUI reads them back. They also check that a slowed spring keeps its damping ratio and takes the factor times longer, and that a spring animation has a positive length and starts at 0 and ends at 1.

Not protected: the exact `EPSILON` value, the shape of the curve between the ends, the effect of the global speed factor through `config`, and a mass of zero.

## Gotchas

- The three presets are all underdamped, with a damping ratio below 1, so even `GENTLE` overshoots a little. Only `BOUNCY` is meant to overshoot visibly.
- There is no duration or bounce setting. A spring takes as long as its physics need.
- The presets follow Motion's values; when the Motion version in `Cargo.toml` moves, check them again against its spring generator.
- A spring animation always has a length above zero, which is what lets [[Enter Module]] chain it without a zero-length step.

## See also

- [[_index]]
- [[gpui-kinetic]]
