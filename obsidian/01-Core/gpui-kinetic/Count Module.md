---
tags: [core, gpui-kinetic, module]
---

# Count Module

> A figure that counts up from zero.

## What it does

This module makes a figure on screen count up from zero, the way a statistic on a dashboard does when it appears. It turns a text such as `286`, `62.5%` or `1,204 lines` and a progress value into the text to show at that moment. It does no animation by itself: the caller feeds it the progress of a spring or another animation and draws the string it returns.

## Source

- `src/count.rs` — module `gpui_kinetic::count`

## How it works

`count_up` takes the leading run of digits, dots and commas as the figure and keeps whatever follows it (`%`, ` lines`) as a suffix. It drops the commas, parses the figure as a number and multiplies it by the progress. The result is printed with as many decimals as the original figure had, followed by the suffix.

The progress is clamped between 0 and 1 first, because a spring may dip below zero or pass its target. At a progress of 1 or more the function returns the original text unchanged, so the last frame shows exactly what the caller wrote, commas included.

A text that does not start with a number (`medium`, an empty string, `v2`) is returned as it is at every progress.

## Items

- `pub fn count_up(value: &str, progress: f32) -> String` — A figure such as `286`, `62.5%` or `1,204 lines`, `progress` of the way up from zero. Text that does not start with a number is returned as it is.

## Gotchas

- The commas of a figure are shown only in the final text. While it counts, `1,204` appears as `602` at half way, with no thousands separator; the original text comes back on the last frame.
- The number of decimals is fixed by the target. `62.5%` at half way shows `31.2%`, so a figure with many decimals shows many digits during the whole count.
- Only the start of the text is read. A figure in the middle of a sentence is not counted, and a text that begins with a sign or a currency symbol is treated as plain text and returned as it is.

## See also

- [[_index]]
- [[gpui-kinetic]]
