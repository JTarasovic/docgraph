# Repository maintenance

Run `docgraph validate` on merged worktrees and in CI. Derived state is per-worktree
and disposable; canonical Markdown and `.docgraph` configuration remain authoritative.
Keep agent guidance current with `docgraph instructions check` and `sync`.
`docgraph validate` runs the same check and fails on drifted instruction blocks or
skill bundles, as it does on stale generated frontmatter; each diagnostic names the
file and the sync command that repairs it. A bundle installed by another docgraph
release is incompatible, so run `instructions sync` in the same change that upgrades
docgraph. Only set `[agent_instructions].validate = false` when the repository
deliberately leaves its guidance unmanaged.

`instructions check` also verifies each configured skill target. It reports missing,
modified, and incompatible bundles. With no skill targets, it checks no skill bundle.
Preview repairs with `docgraph instructions sync --dry-run`; applying `sync`
replaces only the versioned managed skill files embedded in the CLI. Additional
repository-owned files in those directories are preserved. To give one installed copy
agent-specific `SKILL.md` frontmatter, such as `model`, make its `skill_targets` entry
a table with `path` and `frontmatter` rather than editing `SKILL.md`, which `sync`
would replace.

Use `docgraph review <git-ref>` to inspect graph-level impact separately from the
ordinary Markdown diff. Add `--json` when another tool or agent will consume it.
