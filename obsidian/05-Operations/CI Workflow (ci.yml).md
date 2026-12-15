---
tags: [operations, ci-workflow]
---

# CI Workflow (ci.yml)

> GitHub Actions workflow in `.github/workflows/ci.yml`, named `CI`: 1 job, started by `push` and `pull_request`.

## What it checks

When this workflow is green, the code is formatted by rustfmt, passes clippy with every warning treated as an error, and passes every test and the doctest, all against the exact versions in `Cargo.lock`. It runs on Windows, for each push to main and for each pull request. It does not build a release and publishes nothing.

## Source

- `.github/workflows/ci.yml` — workflow file

## Triggers

- `push` — branches: `main`.
- `pull_request`

## Jobs

Environment variables for every job: `CARGO_TERM_COLOR`.

- `check`: Runs on `windows-latest`. Step labels: format, lint, and test.
  - `actions/checkout@v7`
  - `dtolnay/rust-toolchain@stable`
  - `Swatinem/rust-cache@v2`
  - `cargo fmt --all -- --check` — format
  - `cargo clippy --locked --all-targets -- -D warnings` — lint
  - `cargo test --locked` — test

## When it fails

- Format step: the code is not formatted. Run `cargo fmt --all` and commit the result.
- Lint step: clippy found a warning, and `-D warnings` makes it an error. Read the message, fix the code, and run the same command again. The `--locked` flag also fails when `Cargo.lock` is out of date with `Cargo.toml`; run `cargo update -w` or `cargo build` once and commit the lock file.
- Test step: a test or the doctest in `src/lib.rs` failed, or the build failed. Run `cargo test --locked` and read the first failure.
- A failure inside `gpui` that mentions an unstable `trim_prefix` means the Rust toolchain is older than the `rust-version` in `Cargo.toml`.
- A run can end early with a cancel: a newer push to the same pull request replaced it.

## Run it locally

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Everything can be run locally with a stable Rust of 1.100 or newer that has rustfmt and clippy. What differs is the runner: CI uses Windows and a restored cache, so a platform-specific failure may not show on another system.

## See also

- [[_index]]
- [[From Push to Release]]
- [[Testing]]
- [[Build and Test]]
