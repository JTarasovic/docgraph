+++

id = "issue:measure-agent-guidance-effectiveness"
type = "issue"
state = "open"

[properties]
title = "Measure whether shipped agent guidance is effective"

[[relations]]
type = "affects"
target = "reference:design#s-Q30QTKRZQ6"

[[relations]]
type = "affects"
target = "milestone:v1-0"

[[relations]]
type = "affects"
target = "plan:evaluate-agent-guidance"

[docgraph_generated]
schema_version = 1

[[docgraph_generated.backlinks]]
source = "milestone:v1-0#s-T1CMMMPHPV"
target = "docs/issues/measure-agent-guidance-effectiveness.md"

[[docgraph_generated.backlinks]]
source = "plan:evaluate-agent-guidance#s-9PTP5ES6XR"
target = "docs/issues/measure-agent-guidance-effectiveness.md"

+++
<a id="s-MTW7ZM59G4"></a>
# Measure whether shipped agent guidance is effective

Docgraph ships agent-facing guidance, the portable `docgraph` skill bundle and the
generated instruction blocks in `AGENTS.md`, whose whole purpose is to change what an
agent does: query instead of grep, run `normalize` after adding headings, run
`frontmatter sync` after relation edits, and call the CLI instead of hand-writing
frontmatter. Nothing measures whether it does. The guidance has already been present and
still failed to land: a long session on a large corpus fumbled with the skill loaded
([#11](https://github.com/JTarasovic/docgraph/issues/11)), the emitted bundle was not
loadable as-is ([#18](https://github.com/JTarasovic/docgraph/issues/18)), and the
skill's predicate list could drift from the CLI
([#16](https://github.com/JTarasovic/docgraph/issues/16)). Each was caught by luck.

An evaluation gives an agent a task and a fresh fixture repository with only the shipped
guidance loaded, and scores the trace and resulting repository state with objective
pass conditions. Candidate scenarios: normalizing after adding a heading and recovering
from `missing-section-id`; syncing frontmatter after a relation edit; answering a graph
question through `outgoing` or `query` and reading the right JSON field; setting managed
metadata through `docgraph property`; and checking that the skill is discoverable and its
vocabulary matches the CLI.

Open questions are the harness (`claude plugin eval` fits the Claude Code skill, but
`AGENTS.md`-only agents also need coverage), deterministic fixtures, preferring objective
post-conditions over model-graded rubrics, and whether the suite gates merges, runs
nightly, or runs only on guidance changes. The deliverable is a first suite with a local
`mise` task and a CI entry point, plus a note naming what it does not yet cover.

Tracked upstream as [#34](https://github.com/JTarasovic/docgraph/issues/34).
