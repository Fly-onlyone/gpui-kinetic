---
tags: [core, gpui-kinetic, module]
---

# Enter Module

> Entrances: an element fades in and travels into place on a spring.

## What it does

This module lets an element fade in and travel into place when it first appears. A caller describes the entrance with an [[Enter]] (where it starts, which spring drives it, how long it waits) and attaches it to any GPUI element with the `enter` method of the `EnterExt` trait.

GPUI cannot scale an element, so an entrance keeps only the fade and the travel and leaves out the scale that Framer Motion would add.

## Source

- `src/enter.rs` — module `gpui_kinetic::enter`

## How it works

`EnterExt::enter` is implemented for every element that is `Styled` and `IntoElement`. It builds two animations in a row. The first lasts the entrance's delay, stretched by the global speed factor from [[Speed Module]], and holds the element at its start. The second is the spring's own animation, taken from [[Spring]].

On every frame the callback receives the stage and the progress. During the first stage the progress is forced to 0. Then `Enter::at` turns the progress into an x and y offset and an opacity, and the element is set to relative positioning with that offset and opacity.

The animation starts when the element first appears, and starts again whenever the id passed to `enter` changes. Under reduced motion the element is simply there, as the doc comment of `enter` says.

## Items

- [[Enter]] — an entrance: where the element comes from, on which spring, after what wait.
- `pub trait EnterExt: Styled + IntoElement + Sized + 'static` — elements that can make an entrance.

## Depends on

- [[Enter]] — uses `Enter`, `at`
- [[Speed Module]] — uses `scaled`
- [[Spring]] — uses `animation`

## Tested by

4 tests inline in `src/enter.rs`.

```sh
cargo test -p gpui-kinetic --lib enter::
```

## What the tests protect

The tests check the plain-data part of the module: the constructors keep the offsets as given (including negative ones), `after` keeps the wait, an entrance at progress 0 sits at its start offset and fully transparent, at progress 1 it is in place and fully opaque, and an overshoot moves the element past its place while the opacity stays at 1.

Not protected: `EnterExt::enter` itself. No test builds a GPUI element, so the two-stage animation, the forced progress 0 during the wait, the replay when the id changes and the use of the speed factor have no check. A break there would show only on screen.

## Gotchas

- The id decides when the entrance replays. Reusing one id for different elements in a list makes them share an animation; give each row its own, for example a pair of a name and the row index.
- The element is made `relative` and moved with `left` and `top`. A caller that already positions the element in another way will see that overridden.
- The offsets are plain pixels. A UI that zooms must scale them before building the entrance.

## See also

- [[_index]]
- [[gpui-kinetic]]
