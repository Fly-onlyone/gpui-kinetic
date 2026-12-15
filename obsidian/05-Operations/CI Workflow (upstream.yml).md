---
tags: [operations, ci-workflow]
---

# CI Workflow (upstream.yml)

> GitHub Actions workflow in `.github/workflows/upstream.yml`, named `Upstream`: 2 jobs, started by `schedule` and `workflow_dispatch`.

## What it checks

This workflow does not guard a commit; it watches the world around the code. On Monday at 06:00 UTC, and on demand, `versions` asks whether a newer `gpui`, GPUI Kit or Motion exists than the repository follows, and keeps one issue labelled `upstream` open while any is newer and closes it when all are current. The job itself stays green either way: an issue is the signal, not a red run.

`latest-compatible` answers a different question: does the crate still build and pass with the newest versions that its requirements allow? It updates the dependencies, then runs clippy and the tests, so a semver-compatible release that breaks the crate shows here before a user meets it. The `gpui` pin is exact, so that package does not move.

## Source

- `.github/workflows/upstream.yml` — workflow file

## Triggers

- `schedule` — cron: `0 6 * * 1`.
- `workflow_dispatch`

## Jobs

Environment variables for every job: `CARGO_TERM_COLOR`.

- `versions`: Runs on `ubuntu-latest`. Points at [[gpui-kinetic (gpui-kinetic-python)]]. Environment variables: `GH_TOKEN`.
  - `actions/checkout@v7`
  - `python3 .github/scripts/upstream_check.py --crate gpui --paired-gpui`
- `latest-compatible`: Runs on `windows-latest`. Step labels: lint and test.
  - `actions/checkout@v7`
  - `dtolnay/rust-toolchain@stable`
  - `Swatinem/rust-cache@v2`
  - `cargo update`
  - `cargo clippy --all-targets -- -D warnings` — lint
  - `cargo test` — test

## When it fails

- `versions`: a red run means the script itself stopped. Open the step output. A network error to crates.io or npm is usually temporary: start the workflow again. `Cargo.lock has no crates.io package` or a key in `[package.metadata.upstream]` that the script does not know are fixes in the repository. A `gh` error points to the token or the `issues: write` permission.
- `latest-compatible`: red means a new release of a dependency breaks the crate, or clippy has a new lint. Run `cargo update`, then the clippy and test commands below, and read the first error. It is not a regression of this repository's own code until you check that.
- A scheduled workflow runs only from the default branch, and GitHub may switch it off after a long time with no activity in the repository.

## Run it locally

```sh
python3 .github/scripts/upstream_check.py --crate gpui --paired-gpui
cargo update
cargo clippy --all-targets -- -D warnings
cargo test
```

Set `DRY_RUN=1` before the first command to print the issue body without calling `gh`. Without it the script edits real issues and needs a signed-in `gh`. The first command also needs `GH_TOKEN`, which the workflow takes from `github.token`. `cargo update` rewrites `Cargo.lock`; restore it with git afterwards. The schedule and the issue write permission exist only on GitHub.

## See also

- [[_index]]
- [[From Push to Release]]
- [[Testing]]
- [[Build and Test]]
