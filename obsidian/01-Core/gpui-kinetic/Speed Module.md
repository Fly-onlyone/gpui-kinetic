---
tags: [core, gpui-kinetic, module]
---

# Speed Module

> The factor every motion is stretched by.

## What it does

This module holds one number for the whole process: the factor every motion is stretched by. It is 1 until the host program calls `set` with a larger value. A window capture or a test can then run every animation, say, ten times slower and catch it half way.

It is a module of its own because the host's own timers may want to hold by the same factor, not only the springs of this crate.

## Source

- `src/speed.rs` — module `gpui_kinetic::speed`

## How it works

The factor lives in a static `SCALE` as the bits of an `f32` inside an atomic integer, so reads and writes need no lock. `scale` reads it, `set` stores a new value, and `scaled` multiplies a `Duration` by it.

[[Enter Module]] and [[Glide Module]] call `scaled` for their waits and totals. `Spring::config` in [[Spring]] calls `scale` and slows the spring by it.

`parse_scale` turns a text, for example the value of an environment variable, into a factor. A missing or unreadable text gives 1. The host can pass its result to `set`.

## Items

- `pub fn scale() -> f32` — the factor every motion is stretched by; 1 unless the host `set` it.
- `struct Factor` — A factor kept as its bits in an atomic.
- `static SCALE: Factor` — the factor behind `scale`, 1.0 at start.
- `pub fn set(factor: f32)` — stretch every motion by `factor`; one `parse_scale` would refuse is 1.
- `pub fn parse_scale(value: Option<&str>) -> f32` — the factor a text names, such as a host's environment variable.
- `pub fn scaled(duration: Duration) -> Duration` — `duration` stretched by `scale`.

## Used by

- [[Enter Module]] — from `enter`
- [[Glide Module]] — from `glide`
- [[Spring]] — from `config`

## Tested by

3 tests inline in `src/speed.rs`.

```sh
cargo test -p gpui-kinetic --lib speed::
```

## What the tests protect

The tests promise that the factor starts at 1, keeps a valid value, and falls back to 1 for anything that would speed motion up or is not a finite number: below 1, zero, negative, infinite or NaN. They also hold that `parse_scale` reads a plain number, trims spaces, and ignores text that is not a valid factor. The tests use a private `Factor`, not the global one, so they do not disturb each other.

Not protected: the global `SCALE` itself, `set` and `scale` as the public functions, and `scaled` multiplying a duration. No test shows that other modules read the factor.

## Gotchas

- Motion is never sped up. A value below 1, zero, a negative number, infinity or NaN is refused, and both `set` and `parse_scale` give 1 for it.
- A refused `set` resets the factor to 1. It does not keep the value that was set before.
- The factor is global. It is shared by every window and thread of the process, and read with relaxed ordering, which is enough for one number.
- It is read when an animation is built. An entrance that is already running keeps the spring it started with.

## See also

- [[_index]]
- [[gpui-kinetic]]
