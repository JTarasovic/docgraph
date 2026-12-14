+++

id = "reference:validation-action"
type = "reference"

[properties]
role = "design"

[docgraph_generated]
schema_version = 1

[[docgraph_generated.incoming]]
source = "issue:fail-validate-on-generated-drift"
predicate = "affects"
target = "reference:validation-action"

[[docgraph_generated.incoming]]
source = "plan:harden-delivery-integrity"
predicate = "implements"
target = "reference:validation-action"

[[docgraph_generated.incoming]]
source = "task:bulletize-validation-action-usage"
predicate = "implements"
target = "reference:validation-action"

[[docgraph_generated.incoming]]
source = "task:fail-validate-on-generated-drift"
predicate = "implements"
target = "reference:validation-action"

[[docgraph_generated.incoming]]
source = "task:publish-validation-action"
predicate = "implements"
target = "reference:validation-action"

[[docgraph_generated.inverses]]
source = "reference:validation-action"
type = "affected_by"
target = "issue:fail-validate-on-generated-drift"

[[docgraph_generated.inverses]]
source = "reference:validation-action"
type = "implemented_by"
target = "plan:harden-delivery-integrity"

[[docgraph_generated.inverses]]
source = "reference:validation-action"
type = "implemented_by"
target = "task:bulletize-validation-action-usage"

[[docgraph_generated.inverses]]
source = "reference:validation-action"
type = "implemented_by"
target = "task:fail-validate-on-generated-drift"

[[docgraph_generated.inverses]]
source = "reference:validation-action"
type = "implemented_by"
target = "task:publish-validation-action"

[[docgraph_generated.backlinks]]
source = "issue:fail-validate-on-generated-drift#s-SG1BBDJ7HW"
target = "docs/reference/validation-action.md"

[[docgraph_generated.backlinks]]
source = "task:fail-validate-on-generated-drift#s-QYS8C8E9BT"
target = "docs/reference/validation-action.md"

+++
<a id="s-3CMEBZVCCG"></a>
# Validation action

Three public composite actions support combined or separate installation and validation:

- `JTarasovic/docgraph/install-runtime@<sha>` installs the pinned native sidecar
  and exports `DOCGRAPH_LOGIC_RUNTIME`.
- `JTarasovic/docgraph/install@<sha>` installs an exact released CLI and its
  bundled runtime. It exports `DOCGRAPH_EXECUTABLE` and `DOCGRAPH_LOGIC_RUNTIME`.
- `JTarasovic/docgraph@<sha>` installs the requested or latest stable CLI and its
  bundled runtime, then validates. Set `install: false` to use tools already installed.

The installers delegate download, verification, and extraction to the SHA-pinned
`JTarasovic/actions/download-verify-install` action. Docgraph supplies asset names,
producer identity constraints, and environment registration. They support
x86-64 GitHub-hosted Linux and Windows runners. On Linux that means `ubuntu-24.04`
or newer: releases after v0.6.0 need glibc 2.38, which `ubuntu-22.04` lacks.
Consumers need no Rust, mise, or docgraph source checkout.

Each archive must pass SHA-256 checksum verification and gh attestation
verification before extraction or execution. The expected producer is
`JTarasovic/docgraph/.github/workflows/release.yml` at the requested tag for the
CLI, or `logic-runtime.yml` at `refs/heads/main` and the full producer commit
pinned in `install-runtime/action.yml` for the sidecar.
Missing evidence fails installation; there is no verification bypass.
The attested archive digest covers its entire payload. SBOMs remain published
release evidence; installing a binary does not download or inspect them.

`install` requires an exact stable `version` in `vMAJOR.MINOR.PATCH` form.
Both installers accept `token`, defaulting to the workflow token. Private release
access requires a token that can read the producer repository.
`install` outputs `version` (without `v`) and `executable`;
`install-runtime` outputs `executable` and `directory`, including licenses.
Installations use fresh runner temporary directories and are added to PATH.

Validation accepts `working-directory` (default `.`, relative to
`github.workspace`) and optional `changes`, passed as one argument to
`docgraph validate --changes`. Check out enough history for that ref.
Validation propagates the CLI exit status.

Validation also fails when generated frontmatter, agent instruction blocks, or
installed skill bundles differ from what the selected CLI would emit, with no extra
input. An installed skill bundle records the exact CLI version that wrote it, so a
repository with skill targets should pin `version` and run `docgraph instructions
sync` in the change that bumps it; following the latest release fails validation
after each release until the bundle is synced. A repository that deliberately leaves
its agent guidance unmanaged sets `[agent_instructions].validate = false`.

The root action always looks up the latest stable docgraph release using the
SHA-pinned `cardinalby/git-get-release-action` and `token` (the workflow token by
default). Lookup excludes drafts and prereleases and matches product release
names such as `docgraph v0.2.0` or `0.3.0 - 2026-09-01`, excluding runtime
companions. Lookup failure fails the action, even when installation is disabled.

The root action's `install` input defaults to `true`. It composes a SHA-pinned
public CLI installer, using an explicit `version` when provided or the lookup's
tag otherwise. The release already contains the matching runtime, so no second
runtime download is needed. With `install: false`, it does not download release
assets or change the selected tools; `version` is unused, but lookup still runs.

The root action source is published at the repository revision selected by the
consumer's `uses` SHA. Its pinned installer revision is part of that action source;
the requested `version` selects a separate, published CLI release asset. The
validation compatibility contract is the CLI invocation: `docgraph validate`,
optionally followed by `--changes <ref>`, in the requested working directory. A
binary that supports this invocation and returns a nonzero status on validation
failure can be used with the action. This does not imply support for every older
binary version. CI exercises the checked-out action with the latest stable
published binary on Linux and Windows and checks that action setup, installation,
and validation failures stop the action.

```yaml
permissions:
  contents: read
  attestations: read

steps:
  - uses: actions/checkout@<full-commit-sha>
  - uses: JTarasovic/docgraph@<full-commit-sha>
    with:
      version: <exact-release-tag>
```

Pin actions to reviewed full commit SHAs. The CLI includes its matching runtime.
To select the standalone sidecar, run `install-runtime` after `install`, then
validate with `install: false`.
Source-build CI uses `install-runtime` on its own. The last installer sets the
runtime for subsequent steps, including Windows PowerShell steps.

Existing split-install workflows must set `install: false` on their validation
step. Installation outputs remain available from the separate installer actions.
