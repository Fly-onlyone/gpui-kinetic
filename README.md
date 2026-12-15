# GPUI Kinetic

Springs, entrances and stagger for [GPUI](https://www.gpui.rs), with a global
motion speed factor.

An unofficial port of the spring semantics of
[Motion](https://motion.dev) (Framer Motion): a spring is stiffness, damping
and mass, and the values carry over as they are. The crate knows nothing about
a theme or a zoom, so it fits under any UI built on GPUI.

- `Spring`, with the presets `SNAPPY`, `BOUNCY` and `GENTLE`.
- `Enter` and `EnterExt::enter`: an element fades and travels into place on a
  spring, after an optional wait.
- `stagger_delay`: the wait of item `n` in a group, with a cap.
- `count_up`: a figure such as `62.5%` or `1,204 lines` counting up from zero.
- `glide`: the progress of an eased move.
- `scale`, `scaled`, `parse_scale` and `speed::set`: one factor that stretches
  every motion, so a window capture can catch an animation half way.

## Install

```toml
[dependencies]
gpui-kinetic = "0.2"
```

## Example

```rust
use std::time::Duration;

use gpui::{div, px, prelude::*};
use gpui_kinetic::{Enter, EnterExt as _, SNAPPY, stagger_delay};

// Row `index` of a list slides in from the left, a little after the row above.
// Offsets are `Pixels`: scale them first if your UI zooms.
fn row(index: usize) -> impl IntoElement {
    let wait = stagger_delay(index, Duration::from_millis(30), 12);
    div().child("A row").enter(
        ("row", index),
        Enter::slide(px(20.0), SNAPPY).after(wait),
    )
}
```

The host can slow everything down, for instance for a capture:

```rust
gpui_kinetic::speed::set(gpui_kinetic::parse_scale(
    std::env::var("MOTION_SCALE").ok().as_deref(),
));
```

## GPUI version

The crate depends on [`gpui`](https://crates.io/crates/gpui) `=0.3.0`, the
exact version that [GPUI Kit](https://crates.io/crates/gpui-kit) 1.0.0 pins.
GPUI types (`Pixels`, `Animation`, `Styled`) cross the crate boundary, so a
crate built on GPUI Kit and this one must resolve to the same `gpui`. Version
0.1 is for GPUI Kit 0.9, on `gpui-pre` 0.3.12.

## Upstream

The spring semantics follow **Motion 15.0.2**. A weekly workflow
(`.github/workflows/upstream.yml`) opens an issue when a newer Motion, `gpui`
or GPUI Kit is out.

## License

Apache-2.0. See `LICENSE`, and `NOTICE` for the notice of Motion, whose spring
values this crate follows.
