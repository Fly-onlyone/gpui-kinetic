---
tags: [integration]
---

# gpui

> External crate `gpui`, imported by 2 source files.

## What it does

GPUI is the UI framework this crate animates. GPUI Kinetic uses little of it: the animation types (`Animation`, `AnimationElement`, `AnimationExt`), the spring types (`SpringConfig`, `sampled_easing`) and the basic layout types (`Pixels`, `ElementId`, `Styled`, `IntoElement`). It does not draw anything itself; it only builds animations and style changes that GPUI runs.

## Used for

Imported by 2 source files. Main users:

- [[Enter Module]] — imports `Animation`, `AnimationElement`, `AnimationExt`, `ElementId` and 3 more
- [[Spring Module]] — imports `Animation`, `SpringConfig`, `sampled_easing`

## Configuration

- `Cargo.toml` — declares the dependency: version `=0.3.12`

## Wire-up

In `Cargo.toml` the dependency is written as `gpui = { package = "gpui-pre", version = "=0.3.12" }`. The crate on crates.io is `gpui-pre`, and the key `gpui` lets the code say `use gpui::...`.

[[Spring Module]] converts a spring into a GPUI `SpringConfig` and samples it with `sampled_easing` to get an `Animation`. [[Enter Module]] attaches animations to an element with `with_animations` and sets its position and opacity from the stage and progress GPUI passes in.

## Gotchas

- The version is an exact pin. The comment in `Cargo.toml` says it is the version that GPUI Kit 0.9.1 pins, so that a crate built on both resolves one copy of GPUI. A looser requirement could pull in a second copy whose types do not match.
- An update of GPUI needs a matching update of the pin, and of every crate that shares these types.

## See also

- [[_index]]
