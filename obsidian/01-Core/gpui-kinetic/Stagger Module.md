---
tags: [core, gpui-kinetic, module]
---

# Stagger Module

> Spacing a group of entrances.

## What it does

When a group of elements enters together, such as the rows of a table, it looks better if each one starts a little after the one above. This module computes that wait. `stagger_delay` takes the position of an item, the gap between neighbours and a cap, and returns how long that item waits before its entrance starts. The result is handed to `Enter::after`.

## Source

- `src/stagger.rs` — module `gpui_kinetic::stagger`

## How it works

The wait is the step times the index of the item, with the index limited to the cap. Item 0 waits nothing, item 3 with a step of 30 ms waits 90 ms, and every item from the cap on waits the same, the cap times the step.

The function is pure: it reads no clock and does not look at the speed factor. The entrance applies the factor later, when it turns the wait into an animation.

## Items

- `pub fn stagger_delay(index: usize, step: Duration, cap: usize) -> Duration` — how long item `index` of a staggered group waits before it enters: `step` per item, and no more than `cap` steps in all. Items after the cap enter together with the last staggered one; without it the last row of a long table would arrive seconds late.

## Tested by

2 tests inline in `src/stagger.rs`.

```sh
cargo test -p gpui-kinetic --lib stagger::
```

## What the tests protect

The tests hold that the wait grows by one step per item, starts at zero for the first item, stops growing at the cap so that items far past it get the same wait as the capped one, and that a cap of zero staggers nothing. They use a card step and a row step of different sizes.

Not protected: a zero step, and an index so large that the product of step and cap overflows the 32-bit count the function converts to.

## Gotchas

- Items after the cap do not stagger. They enter together with the last staggered item. This is the point of the cap: without it the last row of a long table would arrive seconds late.
- A cap of zero staggers nothing, and every item waits zero.
- The step is a plain duration and the index is counted from 0. The first item of a list is not delayed.

## See also

- [[_index]]
- [[gpui-kinetic]]
