# Agents

Read the canonical [PerishLab delivery governance](https://github.com/PerishLab/.github/blob/main/GOVERNANCE.md)
at work start and again before delivery or Issue closure. That document owns
organization-wide Issue, pull-request and acceptance policy; this file keeps
repository-specific constraints without copying that policy.

This repository is guarded by its own laws. An agent maintaining it holds to the
same constitution ectropy enforces on others.

## Laws in practice

- KISS: refuse anonymous models. Each concrete law names one mechanically
  visible projection; `kiss` is never a finding or suppression label.
- Single word: each name is one vocabulary atom. `word` admits no boundary
  exemption, toggle, or allowlist. DESIGN.md defines validation and usage for
  root `terms`.
- Block depth <= 4. Path depth <= 3 from a declared module root. Flatten before
  nesting deeper.
- No comments by default. Move explanation into a name, a test, the vocabulary,
  or an admitted document. Boundary exemptions live in `plumb.toml [ectropy]`
  (or legacy `ectropy.toml`).

## Architecture

Three crates, no plugin crate: `grammar` (substrate + embedded g4), `kernel`
(structure tree + checks + thin adapters), `cli`. Dependency direction is
`cli -> kernel -> grammar`. [DESIGN.md](DESIGN.md) owns the structure-tree and
adapter contracts; do not reach around them. Add a language as grammar and
namespace data inside the existing crates, never as a plugin crate.

## Operating

- Never commit on `main`. Branch before committing.
- Guard hooks come from `plumb configuration install`; a commit carries the
  staged-tree Guard proof, and `plumb land` is the landing authority.

## Release

- Plumb owns repository governance, release markers, and landing; wharf
  builds, binds, and distributes each release. Read their current help and
  rules; do not restate a release workflow or changelog shape here.
- `plumb.toml` (including `[ectropy]` overlays, or transitional legacy
  `ectropy.toml`) holds this repository's own declarations, layered over Plumb
  Depot configuration. Where they depart from that base, `plumb doctor` says so
  as a noted finding.
- The repository carries no workflow, no release notes and no skill. Each
  stable's release notes and skill are written for it and consigned to Depot
  with `--dir`; the standing generations there are the only source.
