+++

id = "plan:evaluate-agent-guidance"
type = "plan"
state = "proposed"

[properties]
title = "Evaluate shipped agent guidance"

[[relations]]
type = "required_for"
target = "milestone:v1-0"

[[relations]]
type = "implements"
target = "reference:design#s-Q30QTKRZQ6"

[docgraph_generated]
schema_version = 1

[[docgraph_generated.incoming]]
source = "issue:measure-agent-guidance-effectiveness"
predicate = "affects"
target = "plan:evaluate-agent-guidance"

[[docgraph_generated.incoming]]
source = "task:build-agent-guidance-eval-suite"
predicate = "part_of"
target = "plan:evaluate-agent-guidance"

[[docgraph_generated.incoming]]
source = "task:choose-agent-guidance-eval-harness"
predicate = "part_of"
target = "plan:evaluate-agent-guidance"

[[docgraph_generated.incoming]]
source = "task:run-agent-guidance-evals-in-ci"
predicate = "part_of"
target = "plan:evaluate-agent-guidance"

[[docgraph_generated.inverses]]
source = "plan:evaluate-agent-guidance"
type = "affected_by"
target = "issue:measure-agent-guidance-effectiveness"

[[docgraph_generated.inverses]]
source = "plan:evaluate-agent-guidance"
type = "contains"
target = "task:build-agent-guidance-eval-suite"

[[docgraph_generated.inverses]]
source = "plan:evaluate-agent-guidance"
type = "contains"
target = "task:choose-agent-guidance-eval-harness"

[[docgraph_generated.inverses]]
source = "plan:evaluate-agent-guidance"
type = "contains"
target = "task:run-agent-guidance-evals-in-ci"

[[docgraph_generated.backlinks]]
source = "milestone:v1-0#s-T1CMMMPHPV"
target = "docs/plans/evaluate-agent-guidance.md"

+++
<a id="s-9PTP5ES6XR"></a>
# Evaluate shipped agent guidance

Turn "we believe the shipped agent guidance works" into a suite that fails when it stops
working. The portable `docgraph` skill and the generated instruction blocks exist to
change what agents do, and they have already failed silently in ways found only by luck
([issue](../issues/measure-agent-guidance-effectiveness.md)). Each evaluation gives an
agent a task in a fresh fixture repository with only the shipped guidance loaded, and
scores the resulting repository state and command trace against objective pass
conditions.

<a id="s-DXWK6MG2QA"></a>
## Work slices

<a id="s-1F5V9HBBFV"></a>
### Choose the harness

Decide the harness, fixtures, scoring, and CI gating policy, including how agents that
read only `AGENTS.md` are covered as well as Claude Code skill users.

<a id="s-2C4MXWVY0N"></a>
### Build the first suite

Cover the scenarios drawn from real friction, each with an objective pass condition.

<a id="s-H6W5EM8X1V"></a>
### Run it locally and in CI

Add a `mise` task and a CI entry point that follows the gating policy, and name what the
suite does not yet cover.

<a id="s-XRAEKTPDRK"></a>
## Completion

The plan is complete when the suite runs locally and in CI, fails on a deliberately
broken guidance change, and its known gaps are written down.
