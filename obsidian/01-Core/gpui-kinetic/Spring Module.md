---
tags: [core, gpui-kinetic, module]
---

# Spring Module

> Springs, described the way Framer Motion describes them.

## What it does

This module gives a [[Spring]] a name and three ready values. A spring is described by stiffness, damping and mass, the way Framer Motion describes it. GPUI uses the same three numbers, so the values carry over without conversion.

The module offers the presets `SNAPPY`, `BOUNCY` and `GENTLE`, which are the values of the three Framer Motion presets of the same names. Motion 15.0.1 still takes stiffness, damping and mass as physics, and all three presets are underdamped, which is the case its rewritten overdamped path does not touch.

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

## Gotchas

- The three presets are all underdamped, with a damping ratio below 1, so even `GENTLE` overshoots a little. Only `BOUNCY` is meant to overshoot visibly.
- There is no duration or bounce setting. A spring takes as long as its physics need.

## See also

- [[_index]]
- [[gpui-kinetic]]
