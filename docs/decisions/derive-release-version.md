+++

id = "decision:derive-release-version"
type = "decision"
state = "accepted"

[properties]
title = "Derive the release version from conventional commits"

[docgraph_generated]
schema_version = 1

[[docgraph_generated.incoming]]
source = "issue:derive-release-version-from-commits"
predicate = "affects"
target = "decision:derive-release-version"

[[docgraph_generated.incoming]]
source = "plan:derive-release-versions"
predicate = "implements"
target = "decision:derive-release-version"

[[docgraph_generated.incoming]]
source = "task:derive-release-version"
predicate = "implements"
target = "decision:derive-release-version"

[[docgraph_generated.inverses]]
source = "decision:derive-release-version"
type = "affected_by"
target = "issue:derive-release-version-from-commits"

[[docgraph_generated.inverses]]
source = "decision:derive-release-version"
type = "implemented_by"
target = "plan:derive-release-versions"

[[docgraph_generated.inverses]]
source = "decision:derive-release-version"
type = "implemented_by"
target = "task:derive-release-version"

[[docgraph_generated.backlinks]]
source = "plan:derive-release-versions#s-F24PPWCYVM"
target = "docs/decisions/derive-release-version.md"

[[docgraph_generated.backlinks]]
source = "reference:release-workflow#s-5DGJ989FQ4"
target = "docs/decisions/derive-release-version.md"

[[docgraph_generated.backlinks]]
source = "task:derive-release-version#s-RH9BY23MNQ"
target = "docs/decisions/derive-release-version.md"

+++
<a id="s-APDQQJ57GS"></a>
# Derive the release version from conventional commits

<a id="s-9W2V4WS3MQ"></a>
## Context

[Release workflow ownership](release-workflow-ownership.md) makes cargo-release own
"explicit version preparation": the release author picks a numeric version and passes
it to `cargo release <version>`. Commit subjects and squash-merged pull-request titles
are already enforced as Conventional Commits by `committed.toml`, so the information
needed to compute the SemVer bump exists and is trustworthy, but nothing uses it. Picking
the number by hand is a judgment step that can produce the wrong bump
([issue](../issues/derive-release-version-from-commits.md)).

<a id="s-NPG37AX58X"></a>
## Decision

Derive the proposed release version from the conventional-commit history since the
latest stable tag: `feat` is a minor bump, `fix` is a patch bump, and `!` or a
`BREAKING CHANGE` footer is a major bump. While the product is below 1.0, a breaking
change bumps the minor version, as Cargo's 0.x SemVer convention treats it. The release
author confirms the derived version rather than inventing one, and may override it
explicitly when they must deviate.

Every other allowed type, such as `chore`, `build`, `ci`, `docs`, or `refactor`, is a
patch bump, so a release containing only dependency or packaging changes still gets a
new patch version. With no commits since the latest stable tag there is nothing to
release.

Only a `!` after the type or scope, or a `BREAKING CHANGE:` or `BREAKING-CHANGE:`
trailer, marks a breaking change; prose that mentions breaking changes does not. Pull
requests are squash-merged, so the marker belongs in the pull-request title. A body that
quotes upstream release notes must not form that trailer by accident: below 1.0 a false
match costs nothing, but after 1.0 it would produce an unintended major release.

The 0.x rule never produces 1.0.0. The v1.0.0 release is cut with the explicit override.
From 1.0 onward the 0.x adjustment ends and a breaking change is a major bump. What
counts as breaking is defined by the v1 compatibility policy
([task:decide-v1-compatibility-policy](../tasks/decide-v1-compatibility-policy.md));
commit labels record that judgment rather than define it.

This narrows only the version-selection part of release workflow ownership. cargo-release
still performs preparation, git-cliff still owns the changelog, and dist still owns
distribution; the derived number is an input to `cargo release`, not a new authority.
The tool that computes it (for example git-cliff's bumped-version output or cargo-release
bump levels) is chosen during implementation, provided it reads the same commit history
git-cliff uses for the changelog.

<a id="s-WD49KXNVVN"></a>
## Consequences

The version and the changelog come from one source and cannot disagree. Commit-type
discipline becomes release-relevant: a mislabelled `fix` that should have been `feat`
now produces the wrong bump, not just a misfiled changelog entry. The override keeps the
release author accountable for the final number.
