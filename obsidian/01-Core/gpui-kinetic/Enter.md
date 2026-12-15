---
tags: [core, gpui-kinetic]
---

# Enter

> An entrance: where the element comes from, on which spring, after what wait.

## What it does

`Enter` describes one entrance: the offset the element starts from, the [[Spring]] that moves it, and how long it waits before it starts. It is plain data and can be copied; `EnterExt::enter` in [[Enter Module]] is what applies it to an element.

The offsets are `Pixels` exactly as given. A caller that zooms its UI scales them before it builds the entrance.

## Source

- `src/enter.rs` — definition of `Enter`

## How it works

`Enter::rise` starts the element below its place, `Enter::slide` starts it to the left, and `after` sets the wait. All three return a new value, so they chain: `Enter::slide(px(20.0), SNAPPY).after(wait)`.

`at` is the pure part. Given the progress of the spring it returns the x offset, the y offset and the opacity. The offset is the start offset times the part still to go, so it is the full start offset at progress 0 and zero at progress 1. The opacity is the progress clamped between 0 and 1.

The private `animations` builds the chain that `EnterExt::enter` runs. It scales the delay by the global speed factor. Only when the result is not zero does it put a wait animation first; then comes the spring's animation. It returns the chain and the number of waits, 0 or 1, so the caller knows which stages hold the element at its start.

## Items

Declared as `pub struct Enter`.

Members:

- `pub const fn rise(distance: Pixels, spring: Spring) -> Self` — comes up from `distance` below. A negative distance drops in from above.
- `pub fn slide(distance: Pixels, spring: Spring) -> Self` — comes in from `distance` to the left. A negative distance comes in from the right.
- `pub const fn after(mut self, delay: Duration) -> Self` — waits `delay` before it starts.
- `pub fn at(self, progress: f32) -> (Pixels, Pixels, f32)` — where the element is and how visible, `progress` of the way in. `progress` may pass 1 while the spring overshoots; the offset follows it and the opacity does not.
- `fn animations(self) -> (Vec<Animation>, usize)` — the chain an entrance runs, and how many waits lead it: a wait that holds the element at its start, then the spring. With no wait to make the chain is the spring alone, since GPUI divides the time elapsed by each animation's duration and one of no length gives 0/0 on its first frame.

## Depends on

- [[Spring]] — uses `Spring`, `animation`
- [[Speed Module]] — uses `scaled`

## Used by

- [[Enter Module]] — from `enter`

## Tested by

6 tests inline in `src/enter.rs`.

```sh
cargo test -p gpui-kinetic --lib enter::
```

## What the tests protect

The tests hold what an `Enter` promises as data: `rise` and `slide` store the distance, spring and a zero wait, a negative distance flips the direction, and `after` keeps the wait. They also hold the curve of `at`: at progress 0 the element is at its start and invisible, at progress 1 it is at rest and opaque, and past 1 the offset overshoots while the opacity stays 1.

They also hold the chain from `animations`: no animation has a zero duration, a wait leads the spring only when there is a delay, and the wait lasts the delay and is counted in `waits`.

Not protected: values between 0 and 1, a progress below 0, the stretching of the delay by the speed factor, and how an `Enter` is applied to an element, which is in [[Enter Module]] and has no test.

## Gotchas

- A negative distance flips the direction: `rise` with a negative value drops in from above, `slide` with a negative value comes in from the right.
- A bouncy spring can pass progress 1. The offset follows it, so the element goes a little past its place and comes back, but the opacity stays at 1.
- With no delay, `animations` makes no wait. A wait of zero length would give GPUI 0/0 on its first frame and panic in debug builds.

## See also

- [[_index]]
- [[Enter Module]]
