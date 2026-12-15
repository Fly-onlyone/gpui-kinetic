---
tags: [architecture, flow]
---

# Package Dependency Flow

> How the 2 packages of the repository depend on each other, from entry points down to shared foundations.

## Source

- `Cargo.toml` — declares dependencies

## How it works

```mermaid
flowchart LR
    n0[gpui-kinetic]
    n1[gpui-kinetic]
```

The repository holds two packages, and neither depends on the other. [[gpui-kinetic]] is the Rust crate, the only thing that is published. [[gpui-kinetic (gpui-kinetic-python)]] is the single script `.github/scripts/upstream_check.py`, which only the weekly workflow runs. The picture shows two boxes with no arrow between them for that reason.

The real dependency of the crate lies outside the repository: `gpui`, pinned in `Cargo.toml` to the exact version `=0.3.0`. The script reads `Cargo.toml` and `Cargo.lock` as data, but it does not import them.

## Depends on

- [[gpui-kinetic]] — used by 0 other packages
- [[gpui-kinetic (gpui-kinetic-python)]] — used by 0 other packages

## Gotchas

- Do not read the lack of arrows as a lack of coupling. The script and the crate are tied by files: the `[package.metadata.upstream]` table in `Cargo.toml` and the lock file are its input, and a key it does not know makes it stop.
- The Python package is not part of the published crate, since `include` in `Cargo.toml` lists only the source, the README, the notice and the license.

## See also

- [[_index]]
