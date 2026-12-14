+++

id = "task:fail-validate-on-generated-drift"
type = "task"
state = "backlog"

[properties]
title = "Report generated-artifact drift as validation diagnostics"

[[relations]]
type = "part_of"
target = "plan:establish-v1-compatibility-contract"

[[relations]]
type = "implements"
target = "reference:validation-action"

[docgraph_generated]
schema_version = 1

[[docgraph_generated.incoming]]
source = "issue:fail-validate-on-generated-drift"
predicate = "affects"
target = "task:fail-validate-on-generated-drift"

[[docgraph_generated.inverses]]
source = "task:fail-validate-on-generated-drift"
type = "affected_by"
target = "issue:fail-validate-on-generated-drift"

+++
<a id="s-QYS8C8E9BT"></a>
# Report generated-artifact drift as validation diagnostics

Make `docgraph validate` fail when the installed skill bundle, generated instruction
blocks, or generated frontmatter differ from what the current CLI and ontology would
emit, so [the validation action](../reference/validation-action.md) and every existing
pipeline catch drift without adding commands. The checks behind
`docgraph instructions check` and `docgraph frontmatter check` already exist; this
folds them into validation. See
[the issue](../issues/fail-validate-on-generated-drift.md).

Default-on drift failure changes what a passing `validate` means for existing consumers,
so it belongs in the v1 compatibility contract. If it is gated, the gate defaults to on
and opting out is the deliberate act.

<a id="s-D9581GRHFS"></a>
## Acceptance

- `docgraph validate` reports drift in the skill bundle, instruction blocks, and
  generated frontmatter as diagnostics with stable codes.
- Each diagnostic names the drifted file and the command that fixes it, such as
  `docgraph instructions sync` or `docgraph frontmatter sync`.
- The validation action fails on drift with no new required input.
- This repository's `mise run check` exercises the same check.
- The reference documents describe the new diagnostics and any opt-out.
