---
tags: [core, gpui-kinetic, module]
---

# Glide Module

> The progress of an eased move.

## What it does

A glide is a move over a fixed time with an easing curve, such as a scroll to a heading. This module turns the time that has passed into how far the move has gone, a number from 0 to 1. The caller reads the clock, calls `glide` on every frame and moves its view by that share of the distance.

The module has no state and no timer. It is a single function, so it works for any move the caller can measure in time.

## Source

- `src/glide.rs` — module `gpui_kinetic::glide`

## How it works

`glide` stretches the total time by the global factor through `scaled` in [[Speed Module]]. Then it divides the elapsed time by that stretched total to get a raw progress.

A total of zero returns 1 at once, since a move of no time has arrived. A raw progress of 1 or more also returns exactly 1. Otherwise the raw progress goes through the easing function and the result is clamped between 0 and 1.

## Items

- `pub fn glide(elapsed: Duration, total: Duration, easing: impl Fn(f32) -> f32) -> f32` — how far a glide, such as a scroll to a heading, has gone after `elapsed`: from 0 to exactly 1 over `total` (stretched by the speed factor), shaped by `easing`. The result stays within 0 and 1 whatever `easing` returns.

## Depends on

- [[Speed Module]] — uses `scaled`

## Tested by

4 tests inline in `src/glide.rs`.

```sh
cargo test -p gpui-kinetic --lib glide::
```

## What the tests protect

The tests hold the contract of `glide`: it is 0 at the start and exactly 1 at the total and after it, it follows the easing it is given and never goes backwards, the result is clamped when an easing goes below 0 or above 1, and a move of no time has already arrived.

Not protected: the speed factor. Every test runs with the factor at 1, so no test shows that the total is stretched. A negative elapsed time is also not tried by any test.

## Gotchas

- The end is exact. Once the elapsed time reaches the stretched total the function returns 1 without calling the easing, so an easing that ends at 0.98 still lands on 1.
- The clamp hides overshoot. An easing that goes below 0 or above 1 is cut at the edges, so a glide cannot overshoot like a spring does.
- The speed factor changes the total, not the elapsed time. Raising it in the middle of a move changes the progress at once, and the move can jump back.

## See also

- [[_index]]
- [[gpui-kinetic]]
