+++

id = "reference:dependency-management"
type = "reference"

[properties]
role = "design"

[docgraph_generated]
schema_version = 1

[[docgraph_generated.incoming]]
source = "task:automate-dependency-management"
predicate = "implements"
target = "reference:dependency-management"

[[docgraph_generated.inverses]]
source = "reference:dependency-management"
type = "implemented_by"
target = "task:automate-dependency-management"

[[docgraph_generated.backlinks]]
source = "issue:automate-dependency-management#s-X480QRF7ND"
target = "docs/reference/dependency-management.md"

+++
<a id="s-PRNVYT7ZFG"></a>
# Dependency management

Renovate is the repository's single dependency-update path. Its root
`renovate.json` configuration covers Cargo manifests and `Cargo.lock`,
digest-pinned GitHub Actions, pinned mise tools, and the source revisions used to
build the native logic-runtime companion.

<a id="s-KTM6T391Q5"></a>
## Where Renovate runs

Renovate runs as the Mend Renovate Community Cloud GitHub App, installed for this
repository only. The app reads `renovate.json` from `main`, rescans on Mend's free
schedule (about every four hours), and maintains the Dependency Dashboard issue,
where approval-gated updates wait. Its commits are signed and its pull requests
trigger the normal checks, so they satisfy the `main` ruleset without bypasses.

Before changing `renovate.json`, run `renovate-config-validator --strict`. For a
change to managers or package rules, also preview it with a Renovate dry run
(`renovate --platform=github --dry-run=full`, configured to read the change's
branch), which lists every branch Renovate would open without writing anything.

<a id="s-NRX8TB97RG"></a>
## Update policy

Non-major updates are grouped to avoid one pull request per package. Major
updates require Dependency Dashboard approval, and so do minor updates of 0.x
crates, which Cargo's semver treats as breaking. Updates wait three days after a
release where the datasource exposes a release timestamp, except
`JTarasovic/actions`: the maintainer's own shared actions, released by their own CI,
are taken as soon as they are published. Periodic lockfile maintenance catches
transitive Cargo changes.

Renovate merges non-major updates and lockfile maintenance itself, squashing them
through GitHub's auto-merge once the required checks pass. Updates that need review
or manual steps are left to the maintainer: major and 0.x minor updates, cargo-dist,
and the native runtime inputs.

GitHub Actions remain pinned to full commit digests with readable version
comments. Renovate updates the digest and comment together, and trusts the comment
as the pin's version, so a wrong comment turns into a wrong update. zizmor's
`ref-version-mismatch` audit, run by `mise run workflow-lint` and the quality gate,
rejects a comment that does not match its digest. Do not replace those pins with
floating tags.

Renovate leaves `.github/workflows/release.yml` alone because cargo-dist generates
it. A cargo-dist update is approval-gated and bumps the `mise.toml` pin and
`dist-workspace.toml` together; before merging it, run `dist generate`, commit the
regenerated workflow, and confirm `mise run release-check` passes.

Native runtime changes are approval-gated and grouped because a source update is
not complete by itself. Before merging such a pull request:

1. Rebuild and smoke-test the Windows and Linux runtime companions.
2. Publish both immutable companion releases for the new source revision.
3. Update the pinned release identity and producer commit
   in `install-runtime/action.yml` (release identity and producer commit). Source and build dependencies remain
   in `tools/logic-runtime/sources.toml`; CI and releases use the public installer.
4. Run the same `mise run check-local` contract required for authored changes.

Renovate pull requests use the normal pull-request workflow and receive no CI or
merge bypass. The Linux `rust` job runs the complete shared contract, including Cargo
policy and unused-dependency checks. The `quality-gate` job runs on every pull request
and consolidates the fast merge gates — the Conventional Commit title check and the
validation-action failure-propagation checks — into one billed job. The path-filtered
`windows-e2e` workflow runs the locked test suite for changes that can affect Windows
behavior. Because GitHub leaves path-filtered required checks pending when their
workflow does not run, require `rust` and `quality-gate` globally but do not make
`windows-e2e` an unconditional branch-protection check.

<a id="s-AYC97346QC"></a>
## Security advisories

`mise run deny` checks the whole crate graph against the RustSec advisory database,
including unmaintained transitive crates, and fails on warnings, so an ignore or
skip that stops matching is removed rather than kept. CI runs it on every pull
request and push to `main`, and the `Advisories` workflow reruns it on `main` every
Monday, so an advisory published against a crate already shipped fails a run
without waiting for the next change.

Renovate also reads advisories from osv.dev. A vulnerable dependency gets its own
fix pull request immediately, without the release-age wait or dashboard approval.
It sees the dependencies Renovate tracks, which for Cargo are the manifests'
direct dependencies; a vulnerable transitive crate surfaces through cargo-deny.
