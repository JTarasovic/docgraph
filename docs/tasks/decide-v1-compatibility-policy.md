+++

id = "task:decide-v1-compatibility-policy"
type = "task"
state = "backlog"

[properties]
title = "Decide the v1 compatibility policy"

[[relations]]
type = "part_of"
target = "plan:establish-v1-compatibility-contract"

[docgraph_generated]
schema_version = 1

[[docgraph_generated.incoming]]
source = "task:add-v1-conformance-coverage"
predicate = "depends_on"
target = "task:decide-v1-compatibility-policy"

[[docgraph_generated.incoming]]
source = "task:define-v1-release-contract"
predicate = "depends_on"
target = "task:decide-v1-compatibility-policy"

[[docgraph_generated.inverses]]
source = "task:decide-v1-compatibility-policy"
type = "required_by"
target = "task:add-v1-conformance-coverage"

[[docgraph_generated.inverses]]
source = "task:decide-v1-compatibility-policy"
type = "required_by"
target = "task:define-v1-release-contract"

[[docgraph_generated.backlinks]]
source = "decision:derive-release-version#s-NPG37AX58X"
target = "docs/tasks/decide-v1-compatibility-policy.md"

+++
<a id="s-2NPAES2VJ0"></a>
# Decide the v1 compatibility policy

Accept a v1 compatibility decision that names the stable surfaces and defines
semantic versioning, deprecation, migration, and the behavior when a repository's
schema is incompatible with the installed release.

<a id="s-0PSCC4RCMZ"></a>
## Acceptance

- An accepted decision lists the stable surfaces: configuration, managed
  frontmatter, CLI, JSON output, and logic contracts.
- It defines what counts as a breaking change, how deprecations are announced and
  retired, and how pre-1.0 repositories migrate.
