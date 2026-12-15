---
tags: [operations]
---

# Testing

> How the tests of the repository run, and the code they leave out.

## How it works

```sh
cargo test --workspace
```

```text
Files with tests: 6
Tests: 23
Source files no test reaches: 1
.github/scripts/upstream_check.py
```

All tests are unit tests inside the source files, in a `tests` module under `#[cfg(test)]`, one for each of the six modules, plus one doctest in `src/lib.rs`. There is no folder of integration tests, no end to end run and no manual check. The tests are pure: they check numbers and strings, and none opens a GPUI window.

They run in two places. The CI workflow runs `cargo test --locked` on every push to main and every pull request. The weekly upstream workflow runs `cargo test` again after `cargo update`, to see whether newer dependencies break the crate. Nothing runs before a release automatically.

The script `.github/scripts/upstream_check.py` is run by the weekly workflow, not tested. A developer can try it with `DRY_RUN=1` and `PIN_OVERRIDE_<NAME>` to fake an older version.

## Gotchas

- The list of files no test reaches is not a coverage figure. It is files that no test can reach through the dependency graph. Here it names the Python script, which the weekly workflow does run, so a test the index cannot follow may exercise a file in that list.
- A file with a test is reached, which says nothing about how well the test checks it. `Enter::enter` and `EnterExt` have no test that builds a real element; only the pure part, `Enter::at`, is checked.
- The doctest is built by `cargo test` too, so a change to the public API can fail it with a message that does not name a test module.
- The speed factor is a process-wide value. A test that sets it would change the others, which is why the speed tests work on a private `Factor`.

## See also

- [[_index]]
- [[Build and Test]]
