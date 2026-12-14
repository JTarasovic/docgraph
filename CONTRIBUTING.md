# Contributing to docgraph

This repository builds docgraph. The product contract lives in `docs/reference/`;
keep implementation and tests aligned with it.

## Commit and pull-request titles

Use [Conventional Commits](https://www.conventionalcommits.org/) for every commit
subject and pull-request title. Pull requests are squash-merged, so the title is
the permanent release-facing subject. The executable policy and allowed types live
in `committed.toml`; validate a proposed title with:

```text
"<title>" | committed --commit-file -
```

CI validates both changed commits and pull-request titles.
The type is also a version decision: release preparation derives the next version from
these subjects ([decision:derive-release-version](docs/decisions/derive-release-version.md)).
`feat` is a minor bump and every other type a patch bump. Mark a breaking change with `!`
in the title, such as `feat(cli)!: rename --changes`; before 1.0 it is a minor bump,
from 1.0 a major one. Only `!` or a `BREAKING CHANGE:` trailer counts, so do not start
a body line with that phrase when quoting upstream release notes.

## Building from source

The repository pins its toolchain and task commands with [mise](https://mise.jdx.dev/).
With Rust and mise installed, run the aggregate local check:

```text
mise run check-local
```

This installs the pinned native logic runtime for the current Linux or Windows
host, then runs the shared `mise run check` contract: formatting, lint, tests,
managed-change validation, dependency policy, and unused-dependency detection. All
Cargo build and test commands use `Cargo.lock`.

The runtime comes from `mise run logic-runtime-fetch`, which downloads the companion
pinned in `install-runtime/action.yml` into `target/logic-runtime/`, verifies its
SHA-256 and GitHub producer attestation as CI does, and does nothing when that version
is already installed. It needs an authenticated `gh`. `DOCGRAPH_LOGIC_RUNTIME` in
`mise.toml` points at the installed runtime, and new Worktrunk worktrees run the fetch
in their `post-start` hook. When changing the runtime's build recipe, build it from
source instead with `mise run logic-runtime-linux` or `mise run logic-runtime-windows`;
the fetch leaves a source-built runtime in place until you delete it.

Run `mise run check-local` before handing off changes.

## Agent tools

Claude Code and Codex load the project MCP servers from `.mcp.json` and
`.codex/config.toml`, respectively. Both provide DeepWiki for questions about
public dependency repositories and rust-analyzer-mcp for Rust symbol navigation
and diagnostics. Run `mise run install-agent-tools` before starting an agent
session. This task installs rust-analyzer and standard library source for the
Rust toolchain selected by `mise`, then builds rust-analyzer-mcp 0.4.0 because its
release has no prebuilt binary for this repository's binstall-only policy.
Restart the agent after installing or changing these servers. DeepWiki uses the public
`https://mcp.deepwiki.com/mcp` endpoint and requires no credentials.

## Continuous integration

Linux CI installs a checksum-verified packaged runtime, then runs the complete
`mise run check` contract. Set `DOCGRAPH_CHANGE_BASE` to review managed changes
against a ref other than the local default, `HEAD`.

A separate path-filtered Windows workflow starts in parallel for changes to Rust,
fixtures, the validation action, or native-runtime infrastructure. It uses a
shallow checkout, installs only Rust and nextest, verifies the packaged Windows
runtime, and runs the shared test suite through the named `windows-e2e` overlay.
Documentation-only changes do not allocate a Windows runner.

A single developer host cannot reproduce the other operating system's runtime
installation, path behavior, or end-to-end execution; CI owns that cross-platform
coverage.

## Releasing

Contributors rehearse and publish releases with the
[release runbook](docs/reference/release-workflow.md).

## Working with the docs corpus

This repository uses docgraph to manage its own `docs` corpus. Edit prose
directly, but use `docgraph` commands for managed frontmatter, states, properties,
relations, and lifecycle changes. Inspect the model with `docgraph describe`,
preview substantial changes with `--dry-run`, and run `docgraph validate` before
committing. The release skill source lives in `.agents/skills/docgraph/SKILL.md`; repository
guidance lives in `AGENTS.md`.

Record graph state in the pull request that does the work, not in a follow-up: transition
the task, resolve the issue it settles, complete the plan when this was its last work, and
update milestone or plan prose the change makes stale. Write a plan's or task's completion
condition so the implementing change can meet it; evidence that needs a published release
belongs in the [release workflow](docs/reference/release-workflow.md), not in a completion
condition.
