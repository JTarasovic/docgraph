# Changelog

All notable changes to docgraph are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

<!-- git-cliff: end of header -->
## [0.8.0] - 2026-12-14

### Changed

- **Breaking:** `docgraph validate`, and so the validation action, now fails when
  generated agent guidance drifts: a missing, stale, or malformed instruction block in
  a configured target such as `AGENTS.md`, or a configured skill bundle that is missing
  files, was edited, or was installed by a different docgraph release. Each diagnostic
  names the file and `docgraph instructions sync`. A skill bundle records the release
  that wrote it, so run `instructions sync` in the change that upgrades docgraph. Set
  `[agent_instructions].validate = false` to opt out (#94).
- `docgraph validate` text output now includes each diagnostic's file and line, as
  `error: <code>: <path>:<line>: <message>`, and generated-frontmatter diagnostics name
  `docgraph frontmatter sync` (#94).

## [0.7.1] - 2026-12-14

### Fixed

- The release's Windows smoke test now extracts the archive with Windows' own `tar`.
  The v0.7.0 tag produced no release because the current Windows runner image has no
  `unzip`; this release ships the same 0.7.0 contents below from a new immutable
  tag (#91).

## [0.7.0] - 2026-12-14

### Added

- A `skill_targets` entry in `project.toml` may now be a table that adds frontmatter
  keys to that target's `SKILL.md`, for example
  `{ path = ".claude/skills/docgraph", frontmatter = { model = "haiku" } }`. Bare paths
  keep working, and `instructions check` treats a hand edit to a configured key as
  `modified` (#76).

### Changed

- **Breaking:** Linux builds now require glibc 2.38 or newer (Ubuntu 24.04, Debian 13,
  RHEL 10). Ubuntu 22.04, Debian 12 and RHEL 9 are no longer supported; CI checks
  that the Linux CLI and runtime stay within this floor (#87).
- HTTPS requests to external sources now verify certificates against the operating
  system's trust store instead of a bundled root list, so certificate authorities
  installed on the machine (such as a corporate proxy's) are trusted (#84).
- Updated the bundled SQLite through rusqlite 0.44 (#85).

### Fixed

- A docgraph installed with mise on Windows now finds its logic runtime. mise copies
  `docgraph.exe` into a `.mise-bins` subdirectory, so the runtime is now also looked
  for one directory above the executable (#79, #89).
- Without `--name`, `docgraph init` names the project after the `origin` remote or the
  repository directory instead of the current worktree's directory (#74).
- `docgraph init` on Windows writes paths in `project.toml` with forward slashes, so
  the committed configuration also works on Linux (#77).

## [0.6.0] - 2026-12-11

### Added

- Added `SKILL.md` discovery metadata to the portable agent skill, and generated
  instructions now refer to the skill by name and point at `docgraph describe --all`
  for the live predicate inventory (#49).

### Changed

- **Breaking:** installing the portable skill is now opt-in. `docgraph init` accepts
  repeatable `--skill-target <path>` options, recorded as
  `[agent_instructions].skill_targets`; with no targets, `instructions sync` and
  `instructions check` no longer manage a `skills/docgraph` bundle. Existing bundle
  files are left in place. Duplicate, nested, and symlinked targets are refused (#49).
- The installation actions now use `download-verify-install` from the shared
  `JTarasovic/actions` repository (#57).
- Updated dependencies to clear security advisories, including rusqlite 0.41 for the
  bundled SQLite fix in RUSTSEC-2026-0459 and rustls 0.23.48 (#58).

### Fixed

- `docgraph frontmatter sync` no longer rewrites documents whose generated block is
  already current, and keeps CRLF documents CRLF instead of mixing line endings. On
  Windows checkouts this previously produced large whitespace-only diffs (#52, #59).
- The validation action now installs on the current Windows runner images. It pinned
  an installer that fell back to Git Bash's GNU tar when `unzip` was missing, failing
  with `tar: Cannot connect to D: resolve failed` (#60).

## [0.5.1] - 2026-09-16

### Fixed

- Granted the packslip release job the `id-token` permission it needs for keyless
  signing. The v0.5.0 tag produced no release artifacts because the Release workflow
  failed at startup on that missing permission; this release ships the same 0.5.0
  contents below from a new immutable tag.

## [0.5.0] - 2026-09-16

### Added

- Published a signed `packslip.sigstore.json` manifest beside each release so docgraph
  installs through mise's packslip backend
  (`mise use packslip:github.com/JTarasovic/docgraph`), with SHA-256 checksum and GitHub
  attestation parity to the existing cargo-dist archives (#44).

### Changed

- Overhauled the README and split contributor and release documentation into dedicated
  guides (#43).

## [0.4.1] - 2026-09-14

### Changed

- Published the verified installation actions, release attestations, SBOM coverage,
  and rustls security update described in 0.4.0 below. The 0.4.0 tag produced no
  release artifacts because the Release workflow was disabled; this release uses
  a new immutable tag after enabling that workflow.

## [0.4.0] - 2026-09-14

### Added

- Added reusable actions to install a released CLI or the pinned native runtime
  with checksum and producer-attestation verification.
- Added native-runtime SBOMs and attestations, and product-release attestation
  coverage for archives, checksums, and the Rust workspace SBOM.

### Changed

- Simplified validation and release automation around the shared installers.
  The validation action installs the latest stable docgraph release by default;
  an exact version or an existing installation can also be selected.

### Fixed

- Excluded companion-runtime releases when resolving the latest docgraph version.
- Accepted Windows line endings when preparing changelog comparison links.

### Security

- Updated rustls to address RUSTSEC-2026-0285.

## [0.3.0] - 2026-09-01
### Added

- Added safe repair for invalid typed properties without weakening repository policy.
- Exposed the complete logic predicate vocabulary for discoverable custom queries.
- Added lossless YAML-frontmatter migration and expanded query and section inspection.
- Made CLI help and portable agent guidance teach supported authoring and recovery flows.

### Changed

- Replaced hand-maintained release packaging with pinned cargo-release, git-cliff, and
  dist automation, including native smoke gates and conventional change descriptions.

### Fixed

- Rejected nonportable entity IDs before writes.
- Resolved repository-relative Markdown links consistently.

## [0.2.0] - 2026-08-31

### Added

- Added portable agent guidance and a checksum-verifying repository validation action.
- Added external GitHub issue references with cached, stale, and offline behavior.
- Added repository initialization and the first v1-readiness plans.

### Fixed

- Preserved quoted string properties and masked logic comments correctly.

## [0.1.0] - 2026-08-28

### Added

- Published the first docgraph CLI with graph validation, querying, managed mutations,
  and native Windows and Linux release bundles.

[Unreleased]: https://github.com/JTarasovic/docgraph/compare/v0.8.0..HEAD
[0.8.0]: https://github.com/JTarasovic/docgraph/compare/v0.7.1..v0.8.0
[0.7.1]: https://github.com/JTarasovic/docgraph/compare/v0.7.0..v0.7.1
[0.7.0]: https://github.com/JTarasovic/docgraph/compare/v0.6.0..v0.7.0
[0.6.0]: https://github.com/JTarasovic/docgraph/compare/v0.5.1..v0.6.0
[0.5.1]: https://github.com/JTarasovic/docgraph/compare/v0.5.0..v0.5.1
[0.5.0]: https://github.com/JTarasovic/docgraph/compare/v0.4.1..v0.5.0
[0.4.1]: https://github.com/JTarasovic/docgraph/compare/v0.4.0..v0.4.1
[0.4.0]: https://github.com/JTarasovic/docgraph/compare/v0.3.0..v0.4.0
[0.3.0]: https://github.com/JTarasovic/docgraph/compare/v0.2.0..v0.3.0
[0.2.0]: https://github.com/JTarasovic/docgraph/compare/v0.1.0..v0.2.0
[0.1.0]: https://github.com/JTarasovic/docgraph/tree/v0.1.0
