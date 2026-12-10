---
tags: [operations]
---

# Build and Test

> Commands and automation that build, check and test the repository.

## Source

- `.github/workflows/ci.yml` — CI workflow
- `Cargo.toml` — workspace manifest
- `rust-toolchain.toml` — pinned toolchain

## How it works

```sh
cargo build --workspace
cargo test --workspace
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
```

The pinned toolchain in `rust-toolchain.toml` is the stable channel with rustfmt and clippy. The crate asks for Rust 1.95 or newer and uses edition 2024.

The CI workflow runs on Windows for every push to main and every pull request. It checks out the code, installs stable Rust, restores a cache, and then runs three steps in order: the format check, clippy with warnings as errors, and the tests. Clippy and the tests use `--locked`, so a stale `Cargo.lock` fails the run. A new push to a pull request cancels the run it replaces; runs on main are never cancelled.

## Gotchas

- Only the lints named in `Cargo.toml` are enabled, `clippy::all` as warnings, and CI turns every warning into an error.
- The development profile builds dependencies without debug information and turns incremental builds off. This keeps the build folder small, because GPUI is large; a backtrace in this crate still shows line numbers.
- The doctest in the crate documentation is compiled by `cargo test`, so a change to the public API can break it.

## See also

- [[_index]]
