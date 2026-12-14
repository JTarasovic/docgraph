+++

id = "plan:establish-v1-compatibility-contract"
type = "plan"
state = "active"

[properties]
title = "Establish the v1 compatibility contract"

[[relations]]
type = "required_for"
target = "milestone:v1-0"

[[relations]]
type = "concludes"
target = "milestone:v1-0"

[docgraph_generated]
schema_version = 1

[[docgraph_generated.incoming]]
source = "task:add-v1-conformance-coverage"
predicate = "part_of"
target = "plan:establish-v1-compatibility-contract"

[[docgraph_generated.incoming]]
source = "task:audit-v1-readiness"
predicate = "part_of"
target = "plan:establish-v1-compatibility-contract"

[[docgraph_generated.incoming]]
source = "task:decide-v1-compatibility-policy"
predicate = "part_of"
target = "plan:establish-v1-compatibility-contract"

[[docgraph_generated.incoming]]
source = "task:define-v1-release-contract"
predicate = "part_of"
target = "plan:establish-v1-compatibility-contract"

[[docgraph_generated.incoming]]
source = "task:fail-validate-on-generated-drift"
predicate = "part_of"
target = "plan:establish-v1-compatibility-contract"

[[docgraph_generated.inverses]]
source = "plan:establish-v1-compatibility-contract"
type = "contains"
target = "task:add-v1-conformance-coverage"

[[docgraph_generated.inverses]]
source = "plan:establish-v1-compatibility-contract"
type = "contains"
target = "task:audit-v1-readiness"

[[docgraph_generated.inverses]]
source = "plan:establish-v1-compatibility-contract"
type = "contains"
target = "task:decide-v1-compatibility-policy"

[[docgraph_generated.inverses]]
source = "plan:establish-v1-compatibility-contract"
type = "contains"
target = "task:define-v1-release-contract"

[[docgraph_generated.inverses]]
source = "plan:establish-v1-compatibility-contract"
type = "contains"
target = "task:fail-validate-on-generated-drift"

[[docgraph_generated.backlinks]]
source = "milestone:v1-0#s-T1CMMMPHPV"
target = "docs/plans/establish-v1-compatibility-contract.md"

+++
<a id="s-XG54RH9F18"></a>
# Establish the v1 compatibility contract

Make docgraph's repository-facing contract an explicit compatibility commitment
for [Docgraph v1.0](../milestones/v1-0.md), rather than leaving compatibility as best
effort. The work starts with a compatibility decision, turns it into conformance
coverage and a release contract, and ends with a milestone-readiness audit.

Additional product features, targets, packaging channels, remote enrichment, and
semantic merge stay out of scope; they remain demand-driven rather than implicit
v1 requirements.
