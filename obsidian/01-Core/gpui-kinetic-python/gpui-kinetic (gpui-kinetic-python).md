---
tags: [core, gpui-kinetic-python]
---

# gpui-kinetic (gpui-kinetic-python)

> Weekly check: is a newer release out of what this repository follows?

## What it does

This script is the weekly upstream check. It answers one question: is something this repository follows out in a newer release? It looks at three things: the crates named with `--crate`, as `Cargo.lock` resolves them, against crates.io; the Motion release recorded under `[package.metadata.upstream]` in `Cargo.toml` against the `latest` tag on npm; and, with `--paired-gpui`, the `gpui` that the newest GPUI Kit pins against the `gpui` this crate resolves. The two must be one.

It writes a table to the job summary, then keeps a single open issue labelled `upstream` in step with the answer.

## Source

- `.github/scripts/upstream_check.py` — package root

## How it works

`main` calls `collect`, which builds one row for each comparison: what, our version, the latest version, and whether the latest is newer. `locked_versions` reads `Cargo.lock` and keeps only crates.io packages, taking the highest version when a crate appears twice. `version_key` turns a version into numbers so 0.10.0 sorts after 0.9.1. The latest versions come from `crates_io_latest`, `gpui_pinned_by` and `npm_latest`, which all go through `get_json`.

For the paired check, a row is newer when the newest GPUI Kit's pin differs from the locked `gpui` at all, not only when it is higher.

`table` prints the rows. If `GITHUB_STEP_SUMMARY` is set the table is appended to it. Then `sync_issue` uses the `gh` command: with something newer it edits the open issue or creates it, making the label first; with nothing newer it closes the open issue with a comment. With `DRY_RUN=1` it prints the issue body and calls no `gh`. `PIN_OVERRIDE_<NAME>` replaces the version this repository is at, which makes the check testable.

On a missing crate in the lock file, or a key in the metadata table that the script does not know, it stops with an error message.

## Items

Defined at the package root:

- `def get_json(url)` — public function; called by `crates_io_latest`, `gpui_pinned_by`, `npm_latest`.
- `def version_key(version)` — the numeric release part, so 0.10.0 sorts after 0.9.1.
- `def override(name, version)` — public function; called by `collect`.
- `def locked_versions(lock_path)` — public function; called by `collect`.
- `def crates_io_latest(name)` — public function; called by `collect`.
- `def gpui_pinned_by(kit_version)` — public function; called by `collect`.
- `def npm_latest(package)` — public function; called by `collect`.
- `def collect(args)` — public function; called by `main`.
- `def table(rows)` — public function; called by `main`.
- `def gh(*args)` — public function; called by `sync_issue`.
- `def sync_issue(newer, body)` — public function; called by `main`.
- `def main()` — public function; called by `upstream_check`.

## Tested by

No test reaches this code.

## Gotchas

- The script must run from the repository root, because it opens `Cargo.lock` and `Cargo.toml` by relative path.
- It needs the network and the `gh` command with a token that can write issues; the workflow gives it `GH_TOKEN` and `issues: write`.
- The key table covers `mui` and `motion`. A new key under `[package.metadata.upstream]` stops the run until `NPM_PACKAGES` gets an entry for it.
- It only follows the newest stable release on crates.io and the `latest` tag on npm. A pre-release is never newer.
- Only one issue is kept. Edits replace its body, so a hand-written comment in the body is lost; comments below it stay.
- No test covers this script.

## See also

- [[_index]]
- [[Package Dependency Flow]]
