+++

id = "plan:derive-release-versions"
type = "plan"
state = "completed"

[properties]
title = "Derive release versions from commits"

[[relations]]
type = "required_for"
target = "milestone:v1-0"

[[relations]]
type = "implements"
target = "decision:derive-release-version"

[docgraph_generated]
schema_version = 1

[[docgraph_generated.incoming]]
source = "issue:derive-release-version-from-commits"
predicate = "affects"
target = "plan:derive-release-versions"

[[docgraph_generated.incoming]]
source = "task:derive-release-version"
predicate = "part_of"
target = "plan:derive-release-versions"

[[docgraph_generated.inverses]]
source = "plan:derive-release-versions"
type = "affected_by"
target = "issue:derive-release-version-from-commits"

[[docgraph_generated.inverses]]
source = "plan:derive-release-versions"
type = "contains"
target = "task:derive-release-version"

[[docgraph_generated.backlinks]]
source = "milestone:v1-0#s-XHXCWTTW9K"
target = "docs/plans/derive-release-versions.md"

+++
<a id="s-F24PPWCYVM"></a>
# Derive release versions from commits


Replace the hand-picked release number with one derived from the conventional-commit
history, as [decision:derive-release-version](../decisions/derive-release-version.md)
accepts. Release preparation proposes the next version from the same commit range
git-cliff uses for the changelog, the release author confirms it, and an explicit
override remains for deliberate deviations such as v1.0.0
([issue](../issues/derive-release-version-from-commits.md)).

<a id="s-ANTC5P40V5"></a>
## Work slices

<a id="s-E50FJNDX7P"></a>
### Derive and use the version

Choose the tool that computes the bump, expose it as one documented command, make
release preparation use it by default with an override, and rewrite the version step
of [the release workflow](../reference/release-workflow.md).

<a id="s-7G0DH078T8"></a>
## Completion

The plan is complete when the next release is prepared from a derived version that the
author only confirmed, and the 0.x and override paths are covered by tests or a
scripted rehearsal.

Completed with v0.8.0: `mise run release-version` derived 0.8.0 from the commits
since v0.7.1, and `mise run release-prepare --execute` prepared it with no override
(#99). `mise run check` rehearses the 0.x, post-1.0, and empty-range rules, and the
override path was exercised during implementation (#98).
