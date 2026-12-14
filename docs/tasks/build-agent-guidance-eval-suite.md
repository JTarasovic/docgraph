+++

id = "task:build-agent-guidance-eval-suite"
type = "task"
state = "backlog"

[properties]
title = "Build the first agent-guidance evaluation suite"

[[relations]]
type = "part_of"
target = "plan:evaluate-agent-guidance"

[[relations]]
type = "depends_on"
target = "task:choose-agent-guidance-eval-harness"

[docgraph_generated]
schema_version = 1

[[docgraph_generated.incoming]]
source = "task:run-agent-guidance-evals-in-ci"
predicate = "depends_on"
target = "task:build-agent-guidance-eval-suite"

[[docgraph_generated.inverses]]
source = "task:build-agent-guidance-eval-suite"
type = "required_by"
target = "task:run-agent-guidance-evals-in-ci"

+++
<a id="s-N95K4DTFC8"></a>
# Build the first agent-guidance evaluation suite

Implement the first evaluation scenarios with the chosen harness, each with an objective
pass condition:

- Add a heading, then relate it: the agent runs `docgraph normalize` unprompted and
  recovers from `missing-section-id`.
- Edit a link or relation: the agent runs `docgraph frontmatter sync`.
- Answer a graph question: the agent uses `outgoing` or `query`, reads the correct JSON
  field, and gives the right answer.
- Set managed metadata: the agent uses `docgraph property` instead of editing
  frontmatter.
- Discover the skill: `SKILL.md` loads, its description supports a relevance decision,
  and its vocabulary matches the CLI's output.

<a id="s-170PQA9GYQ"></a>
## Acceptance

- Every scenario passes against the current guidance and fails against a deliberately
  broken variant.
