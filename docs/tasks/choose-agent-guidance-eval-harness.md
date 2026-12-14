+++

id = "task:choose-agent-guidance-eval-harness"
type = "task"
state = "backlog"

[properties]
title = "Choose the agent-guidance evaluation harness"

[[relations]]
type = "part_of"
target = "plan:evaluate-agent-guidance"

[docgraph_generated]
schema_version = 1

[[docgraph_generated.incoming]]
source = "task:build-agent-guidance-eval-suite"
predicate = "depends_on"
target = "task:choose-agent-guidance-eval-harness"

[[docgraph_generated.inverses]]
source = "task:choose-agent-guidance-eval-harness"
type = "required_by"
target = "task:build-agent-guidance-eval-suite"

+++
<a id="s-7D6W7BWYGJ"></a>
# Choose the agent-guidance evaluation harness

Record a decision on how shipped agent guidance is evaluated:

- **Harness:** whether `claude plugin eval` covers the skill bundle, and how
  `AGENTS.md`-only agents such as Codex are exercised.
- **Fixtures:** reuse the existing `fixtures/` tree or add small, deterministic
  evaluation corpora.
- **Scoring:** objective post-conditions on repository state, exit codes, and a clean
  `docgraph validate`, with model-graded rubrics only where no objective check exists.
- **Gating:** whether evaluations gate merges, run nightly, or run on changes to
  `skills/**` and the instruction generator.

<a id="s-GQDFE0QGC9"></a>
## Acceptance

- An accepted decision records the harness, fixture strategy, scoring rule, and CI
  gating policy.
