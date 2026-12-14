+++

id = "task:derive-release-version"
type = "task"
state = "backlog"

[properties]
title = "Derive the release version during release preparation"

[[relations]]
type = "implements"
target = "decision:derive-release-version"

[[relations]]
type = "implements"
target = "reference:release-workflow"

[[relations]]
type = "part_of"
target = "plan:derive-release-versions"

[docgraph_generated]
schema_version = 1

[[docgraph_generated.incoming]]
source = "issue:derive-release-version-from-commits"
predicate = "affects"
target = "task:derive-release-version"

[[docgraph_generated.inverses]]
source = "task:derive-release-version"
type = "affected_by"
target = "issue:derive-release-version-from-commits"

+++
<a id="s-RH9BY23MNQ"></a>
# Derive the release version during release preparation

Implement [decision:derive-release-version](../decisions/derive-release-version.md)
once it is accepted. Release preparation computes the next version from conventional
commits since the latest stable tag, shows it to the release author, and passes it to
cargo-release unless the author overrides it.

<a id="s-3JD8DX078D"></a>
## Acceptance

- One documented command prints the derived next version, using the same commit range
  as the git-cliff changelog.
- Release preparation uses the derived version by default and accepts an explicit
  override.
- The 0.x rule maps breaking changes to a minor bump, and tests or a scripted rehearsal
  cover `feat`, `fix`, and breaking-change histories.
- [The release workflow](../reference/release-workflow.md) describes confirming the
  derived version instead of choosing one.
