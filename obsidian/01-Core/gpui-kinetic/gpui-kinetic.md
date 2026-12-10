---
tags: [core, gpui-kinetic]
---

# gpui-kinetic

> Springs, entrances and stagger for GPUI, with a global motion speed factor.

## What it does

GPUI Kinetic is the motion half of a GPUI interface, as a small library. It gives a program springs described the way Framer Motion describes them (stiffness, damping, mass), entrances that fade and travel an element into place, a delay to space a group of entrances, a figure that counts up from zero, and the progress of an eased move. One global speed factor stretches all of them, so a window capture can catch an animation half way.

It knows nothing about a theme, a zoom or any component set. Offsets are `gpui::Pixels` that the caller has already scaled, and the durations a caller picks are its own. It is an unofficial port of Motion's spring semantics, not affiliated with Motion.

## Source

- `Cargo.toml` — package manifest
- `src/lib.rs` — crate root

## How it works

The crate root declares six public modules and re-exports their main items, so a user writes `gpui_kinetic::Enter` and not the full path. [[Spring Module]] holds the `Spring` type and the three presets. [[Enter Module]] turns a spring into a fade and a travel on any element. [[Stagger Module]], [[Count Module]] and [[Glide Module]] are small pure functions that the caller feeds with a delay, a progress or an elapsed time. [[Speed Module]] holds the speed factor that the springs, the waits and the glide all read.

A typical use builds an `Enter` from a distance and a preset, adds a wait from `stagger_delay`, and attaches it with the `enter` method of `EnterExt` on an element.

## Items

Modules:

- [[Count Module]] — A figure that counts up from zero.
- [[Enter Module]] — entrances: an element fades in and travels into place on a spring.
- [[Glide Module]] — the progress of an eased move.
- [[Speed Module]] — the factor every motion is stretched by.
- [[Spring Module]] — springs, described the way Framer Motion describes them.
- [[Stagger Module]] — spacing a group of entrances.

## Gotchas

- `speed::set` is not re-exported at the crate root, because a bare `set` says nothing there. Call it as `gpui_kinetic::speed::set`.
- The dependency on GPUI is pinned to one exact version, `=0.3.12` of `gpui-pre`. GPUI types such as `Animation`, `Pixels` and `Styled` cross the boundary between this crate and a crate built on GPUI Kit, so both must resolve to one copy of GPUI.
- The crate forbids unsafe code.
- Only the files listed in `include` in `Cargo.toml` go into the published package, which are the source, the README, the notice and the license.

## See also

- [[_index]]
