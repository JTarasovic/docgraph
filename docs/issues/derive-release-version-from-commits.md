+++

id = "issue:derive-release-version-from-commits"
type = "issue"
state = "resolved"

[properties]
title = "Derive the release version from conventional commits"

[[relations]]
type = "affects"
target = "reference:release-workflow"

[[relations]]
type = "affects"
target = "decision:release-workflow-ownership"

[[relations]]
type = "affects"
target = "milestone:v1-0"

[[relations]]
type = "affects"
target = "decision:derive-release-version"

[[relations]]
type = "affects"
target = "task:derive-release-version"

[[relations]]
type = "affects"
target = "plan:derive-release-versions"

[docgraph_generated]
schema_version = 1

[[docgraph_generated.backlinks]]
source = "decision:derive-release-version#s-9W2V4WS3MQ"
target = "docs/issues/derive-release-version-from-commits.md"

[[docgraph_generated.backlinks]]
source = "milestone:v1-0#s-XHXCWTTW9K"
target = "docs/issues/derive-release-version-from-commits.md"

[[docgraph_generated.backlinks]]
source = "plan:derive-release-versions#s-F24PPWCYVM"
target = "docs/issues/derive-release-version-from-commits.md"

+++
<a id="s-N0XZ4BZCK6"></a>
# Derive the release version from conventional commits

The release version is chosen by hand: the release workflow requires the author to pick
an explicit version and pass it to `cargo release <version>`. git-cliff proposes
changelog entries from conventional commits, but nothing derives the SemVer bump from
those commit types. Every commit subject and squash-merged pull-request title is already
validated against Conventional Commits (`committed.toml`), so the information needed to
compute the bump is present and enforced; choosing it by hand leaves a manual judgment
step and a class of wrong-bump mistakes.

The intended direction is to compute the next version from the conventional-commit
history since the latest stable tag (`feat` to minor, `fix` to patch, `!` or
`BREAKING CHANGE` to major, adjusted by the 0.x policy), wire it into release preparation
so the author confirms rather than invents the number, and keep an explicit override for
deliberate deviations. This reopens the explicit operator-supplied version chosen in
[decision:release-workflow-ownership](../decisions/release-workflow-ownership.md) and
changes the preparation steps in
[reference:release-workflow](../reference/release-workflow.md).

Tracked upstream as [#45](https://github.com/JTarasovic/docgraph/issues/45).
