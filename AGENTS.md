# Repository guidance

This repository builds docgraph. The product contract lives in `docs/reference/`; keep implementation and tests aligned with it. Use the pinned mise environment and run `mise run check-local` before handing off changes.

## Commit and pull-request titles

Use Conventional Commits for every commit subject and pull-request title. Pull requests
will be squash-merged, so the title is the permanent release-facing subject. The
executable policy and allowed types live in `committed.toml`; validate a proposed title
with `"<title>" | committed --commit-file -`. CI validates both changed commits and
pull-request titles.

The type is also a version decision: release preparation derives the next version from
these subjects ([decision:derive-release-version](docs/decisions/derive-release-version.md)).
`feat` is a minor bump and every other type a patch bump. Mark a breaking change with `!`
in the title, such as `feat(cli)!: rename --changes`; before 1.0 it is a minor bump,
from 1.0 a major one. Only `!` or a `BREAKING CHANGE:` trailer counts, so do not start
a body line with that phrase when quoting upstream release notes.

## Worktrees

Work happens in [worktrunk](https://worktrunk.dev) (`wt`) worktrees, created as siblings
with `wt switch --create <branch>`. Remove a worktree whose branch has merged without
asking first: `wt remove <branch>` deletes the worktree and its branch. Read state from
`wt list --format=json`, not the table. A branch has merged when its pull request shows
as merged, or its item has `display.state` equal to `integrated`; squash merges leave the
branch commits off `main`, so do not rely on `git branch --merged`. The `empty` and
`same_commit` states mean a new branch with no work yet, not a merged one. Keep any
worktree where a `worktree.changes` flag is true, and leave the one the current session
is working in (`worktree.current`) before you remove it.

## Dogfooding boundary

Docgraph manages only the configured `docs` corpus. Use the `docgraph` skill for task guidance and its CLI for managed frontmatter changes; prose remains directly editable. Do not interpret ordinary links as graph policy. Generated docgraph instructions may extend this file inside their marked block; they do not replace these implementation instructions.

Record graph state in the pull request that does the work, not in a follow-up: transition
the task, resolve the issue it settles, complete the plan when this was its last work, and
update milestone or plan prose the change makes stale. Write a plan's or task's completion
condition so the implementing change can meet it; evidence that needs a published release
belongs in the [release workflow](docs/reference/release-workflow.md), not in a completion
condition.

<!-- docgraph:agent-instructions:v1:begin -->
This repository uses docgraph.

- Edit prose directly. Use `docgraph` commands for managed frontmatter and semantic relationships.
- Inspect the repository model with `docgraph describe`; do not reconstruct semantic impact with grep.
- Preview substantial changes with `--dry-run`, then run `docgraph validate`.
- Keep generated frontmatter current with `docgraph frontmatter sync`.

## Docgraph repository model

Entity types:
- `decision`; workflow `decision` — A recorded architectural or product decision.
- `issue`; workflow `issue` — An observed defect, friction point, or design risk requiring disposition.
- `milestone`; workflow `milestone` — A named product checkpoint reached when its required work is complete.
- `plan`; workflow `plan` — A bounded outcome comprising related work.
- `reference` — A docgraph product reference document.
- `task`; workflow `task` — A concrete unit of work.

Relations:
- `affected_by`: `reference`, `decision`, `milestone`, `plan`, `task`, `section` → `issue`; inverse `affects` — The source is subject to the target issue.
- `affects`: `issue` → `reference`, `decision`, `milestone`, `plan`, `task`, `section`; inverse `affected_by` — The source issue creates friction or risk for the target.
- `concluded_by`: `milestone` → `plan`, `task`; inverse `concludes` — The source milestone's final work is the target; its other required work comes first.
- `concludes`: `plan`, `task` → `milestone`; inverse `concluded_by` — The source is the last work before the target milestone; it waits for the milestone's other required work.
- `contains`: `plan` → `task`; inverse `part_of` — The source plan contains the target task.
- `depends_on`: `task` → `task`; inverse `required_by`; acyclic — The source cannot be completed before the target.
- `implemented_by`: `reference`, `decision`, `section` → `plan`, `task`; inverse `implements` — The source requirement or decision is implemented by the target work.
- `implements`: `plan`, `task` → `reference`, `decision`, `section`; inverse `implemented_by` — The source performs work required by the target.
- `part_of`: `task` → `plan`; inverse `contains` — The source task contributes to the target plan.
- `required_by`: `task` → `task`; inverse `depends_on`; acyclic — The source must be completed before the target.
- `required_for`: `plan`, `task` → `milestone`; inverse `requires` — The source work must be completed before the target milestone can be reached.
- `requires`: `milestone` → `plan`, `task`; inverse `required_for` — The source milestone cannot be reached before the target work is complete.

Workflows:
- `decision`; initial `proposed`: `proposed` → `accepted`, `rejected`; `accepted` → `superseded`; `rejected` (terminal); `superseded` (terminal)
- `issue`; initial `open`: `open` → `resolved`, `accepted`; `accepted` (terminal); `resolved` (terminal)
- `milestone`; initial `planned`: `planned` → `reached`, `cancelled`; `cancelled` (terminal); `reached` (terminal)
- `plan`; initial `proposed`: `proposed` → `active`, `abandoned`; `abandoned` (terminal); `active` → `completed`, `abandoned`; `completed` (terminal)
- `task`; initial `backlog`: `backlog` → `ready`, `dropped`; `blocked` → `ready`, `dropped`; `done` (terminal); `dropped` (terminal); `in_progress` → `done`, `blocked`, `dropped`; `ready` → `in_progress`, `dropped`

Named queries:
- `docgraph query milestone_blockers --arg milestone=<value>` — Explain unresolved blockers for a milestone.
- `docgraph query next_work [--arg plan=<value>]` — Find project-level candidates for what to do next.

Repository commands:
- `docgraph next` — Show project-level candidates for what to do next.

Common operations:
- Inspect: `docgraph describe`, `docgraph review`, `docgraph get`, `docgraph search`, `docgraph neighbors`, `docgraph incoming`, `docgraph outgoing`, `docgraph traverse`, `docgraph context`, and `docgraph path`.
- Mutate: `docgraph document`, `docgraph section`, `docgraph transition`, `docgraph property`, `docgraph relate`, `docgraph unrelate`, and `docgraph normalize`.
- Maintain: `docgraph validate`, `docgraph frontmatter`, and `docgraph instructions`.
<!-- docgraph:agent-instructions:end -->
