---
tags: [operations]
---

# Build and Test

> Commands and automation that build, check and test the repository.

## Source

- `.github/workflows/ci.yml` — CI workflow
- `.github/workflows/upstream.yml` — CI workflow
- `Cargo.toml` — workspace manifest
- `rust-toolchain.toml` — pinned toolchain

## How it works

```sh
cargo build --workspace
cargo test --workspace
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
python .github/scripts/upstream_check.py
```

The pinned toolchain in `rust-toolchain.toml` is the stable channel with rustfmt and clippy. The crate asks for Rust 1.100 or newer, because GPUI 0.3.0 needs it, and uses edition 2024.

The CI workflow runs on Windows for every push to main and every pull request. It checks out the code, installs stable Rust, restores a cache, and then runs three steps in order: the format check, clippy with warnings as errors, and the tests. Clippy and the tests use `--locked`, so a stale `Cargo.lock` fails the run. A new push to a pull request cancels the run it replaces; runs on main are never cancelled.

The Upstream workflow runs every Monday and on demand. Its `versions` job runs `.github/scripts/upstream_check.py`, which compares `Cargo.lock` and `[package.metadata.upstream]` with crates.io and npm and keeps one issue labelled `upstream` in step. Its `latest-compatible` job runs `cargo update` and then clippy and the tests without `--locked`, to see whether the newest releases the requirements allow still build.

## Depends on

- [[gpui-kinetic (gpui-kinetic-python)]] — runs from `upstream_check.py`

## Gotchas

- Only the lints named in `Cargo.toml` are enabled, `clippy::all` as warnings, and CI turns every warning into an error.
- The development profile builds dependencies without debug information and turns incremental builds off. This keeps the build folder small, because GPUI is large; a backtrace in this crate still shows line numbers.
- The doctest in the crate documentation is compiled by `cargo test`, so a change to the public API can break it.
- CI uses whatever stable Rust is newest. With `rust-version` at 1.100, an older local toolchain fails inside GPUI.
- The `latest-compatible` job ignores `Cargo.lock` on purpose, so it can fail on a day when the normal CI is green. The exact `gpui` pin stays in force, so it tests the other dependencies.

## See also

- [[_index]]
- [[Package Dependency Flow]]
