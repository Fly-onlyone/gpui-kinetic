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

- `Cargo.toml` — declares the dependency: version `=0.3.0`, locked `0.3.0`

## Wire-up

In `Cargo.toml` the dependency is written as `gpui = "=0.3.0"`: Zed's published `gpui` crate, under its own name, so the code says `use gpui::...` with no rename.

[[Spring Module]] converts a spring into a GPUI `SpringConfig` and samples it with `sampled_easing` to get an `Animation`. [[Enter Module]] attaches a chain of animations to an element with `with_animations` and sets its position and opacity from the stage and progress GPUI passes in. A delay becomes a first `Animation` of that length, added only when it is not zero.

## Auth mode

None. GPUI is a library linked into the program, and it needs no sign-in or secret. The weekly upstream workflow reads crates.io and npm with plain HTTP requests, and uses only the workflow's own `GH_TOKEN` to edit one issue.

## Gotchas

- The version is an exact pin. The comment in `Cargo.toml` says it is the version that GPUI Kit 1.0.0 pins, so that a crate built on both resolves one copy of GPUI. A looser requirement could pull in a second copy whose types do not match.
- GPUI 0.3.0 calls `str::trim_prefix`, so the crate asks for Rust 1.100.
- GPUI divides the time elapsed by an animation's duration, and gpui 0.3.0 asserts in debug builds that the result is finite. An `Animation` of zero length gives 0/0 on its first frame and panics, so this crate never hands GPUI one.
- An update of GPUI needs a matching update of the pin, and of every crate that shares these types. The weekly check with `--paired-gpui` compares the pin with what the newest GPUI Kit asks for, and opens an issue when the two differ.

## See also

- [[_index]]
