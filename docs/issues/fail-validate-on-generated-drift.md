+++

id = "issue:fail-validate-on-generated-drift"
type = "issue"
state = "resolved"

[properties]
title = "Fail validation when generated guidance or frontmatter drifts"

[[relations]]
type = "affects"
target = "reference:validation-action"

[[relations]]
type = "affects"
target = "reference:design#s-Q30QTKRZQ6"

[[relations]]
type = "affects"
target = "milestone:v1-0"

[[relations]]
type = "affects"
target = "task:fail-validate-on-generated-drift"

[docgraph_generated]
schema_version = 1

[[docgraph_generated.backlinks]]
source = "milestone:v1-0#s-XHXCWTTW9K"
target = "docs/issues/fail-validate-on-generated-drift.md"

[[docgraph_generated.backlinks]]
source = "task:fail-validate-on-generated-drift#s-QYS8C8E9BT"
target = "docs/issues/fail-validate-on-generated-drift.md"

+++
<a id="s-SG1BBDJ7HW"></a>
# Fail validation when generated guidance or frontmatter drifts

`docgraph validate`, and the [validation action](../reference/validation-action.md)
that runs it, checks the corpus, the repository logic, and managed-frontmatter changes
against a base ref when `--changes` is given. Nothing in that path compares the emitted
skill bundle, the instruction blocks, or generated frontmatter with what the current CLI
and ontology would produce. A hand edit inside a managed block, a version bump without a
sync, or an ontology change that leaves the skill's vocabulary stale all stay green, and
agents load stale guidance.

The checks that catch this already exist as `docgraph instructions check` and
`docgraph frontmatter check`, but users must know about them and add each to their
pipeline by hand. This repository has the same gap: `mise run check` runs
`validate --changes HEAD` and neither check. This is the enforcement half of the drift
risks in [#16](https://github.com/JTarasovic/docgraph/issues/16) and
[#18](https://github.com/JTarasovic/docgraph/issues/18).

The preferred direction is to fold the sync checks into `validate`, on by default with a
deliberate opt-out, so the action and existing pipelines pick them up. Drift should be
reported as ordinary diagnostics naming the drifted file and the command that fixes it,
such as `docgraph instructions sync`. This repository's `check` task should exercise the
same check so its own bundle cannot drift green.

Tracked upstream as [#50](https://github.com/JTarasovic/docgraph/issues/50).
