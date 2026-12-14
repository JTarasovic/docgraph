+++

id = "task:run-agent-guidance-evals-in-ci"
type = "task"
state = "backlog"

[properties]
title = "Run agent-guidance evaluations locally and in CI"

[[relations]]
type = "part_of"
target = "plan:evaluate-agent-guidance"

[[relations]]
type = "depends_on"
target = "task:build-agent-guidance-eval-suite"

[docgraph_generated]
schema_version = 1

+++
<a id="s-P43JNKKKVH"></a>
# Run agent-guidance evaluations locally and in CI

Make the evaluation suite runnable as a `mise` task alongside `check`, add a CI entry
point that follows the chosen gating policy, and document what the suite does not yet
cover so gaps are named rather than assumed closed.

<a id="s-A3AZC7AX4Y"></a>
## Acceptance

- `mise run` has a task that runs the suite locally.
- CI runs the suite according to the gating policy.
- A short note lists uncovered agents, behaviours, and scenarios.
