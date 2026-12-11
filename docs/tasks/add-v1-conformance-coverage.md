+++

id = "task:add-v1-conformance-coverage"
type = "task"
state = "backlog"

[properties]
title = "Add v1 conformance coverage"

[[relations]]
type = "part_of"
target = "plan:establish-v1-compatibility-contract"

[[relations]]
type = "depends_on"
target = "task:decide-v1-compatibility-policy"

[docgraph_generated]
schema_version = 1

[[docgraph_generated.incoming]]
source = "task:audit-v1-readiness"
predicate = "depends_on"
target = "task:add-v1-conformance-coverage"

[[docgraph_generated.inverses]]
source = "task:add-v1-conformance-coverage"
type = "required_by"
target = "task:audit-v1-readiness"

+++
<a id="s-Q0JZXMPQYM"></a>
# Add v1 conformance coverage

Turn the compatibility decision into conformance coverage for each stable surface:
configuration, managed frontmatter, CLI, JSON output, and logic contracts.

<a id="s-XBFQYM49SX"></a>
## Acceptance

- Each stable surface has tests that fail when the surface changes incompatibly.
- Pre-1.0 repositories are handled explicitly, by migration or by a clear refusal.
