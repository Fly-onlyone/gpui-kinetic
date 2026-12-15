---
tags: [operations]
---

# From Push to Release

> How a push becomes a checked, built and released version: the workflows and what starts each.

## Source

- `.github/workflows/upstream.yml` — workflow file
- `.github/workflows/ci.yml` — workflow file

## How it works

```mermaid
flowchart LR
    e0["push, pull_request"]
    e1["schedule, workflow_dispatch"]
    w0["ci.yml"]
    w1["upstream.yml"]
    e0 --> w0
    e1 --> w1
```

Two workflows exist, and neither builds or publishes a release. A push to main and any pull request start [[CI Workflow (ci.yml)]]: format, clippy and tests on Windows against the locked versions. A new push to a pull request cancels the run before it; main runs are kept. Nothing gates a merge except what the repository's branch rules require of that check.

On a schedule, every Monday, and on a manual start, [[CI Workflow (upstream.yml)]] runs. It compares the versions this repository follows with crates.io and npm, keeps the single `upstream` issue in step, and builds against the newest allowed dependencies.

The tag push and the publishing of the crate are not in any workflow here; they are done by hand. Neither workflow reacts to a tag. No Dependabot configuration is among the sources.

## Depends on

- [[CI Workflow (ci.yml)]] — started by `push` and `pull_request`
- [[CI Workflow (upstream.yml)]] — started by `schedule` and `workflow_dispatch`

## Gotchas

- A tag pushed from a commit that has no green CI run is not stopped by anything.
- The upstream workflow is the only one that writes to GitHub (the issue), and a red `latest-compatible` run does not touch the issue.
- Scheduled runs happen only on the default branch, and `workflow_dispatch` needs the file to be on it.
- A pull request from a fork gets a read-only token, which suits `ci.yml`, since it needs no secret.

## See also

- [[_index]]
- [[Build and Test]]
- [[Testing]]
