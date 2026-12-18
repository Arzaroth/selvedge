# Selvedge

Start at [brain/BRAIN.md](brain/BRAIN.md) and follow the relevant topic.
Use `mise run why -- <path-or-symbol>` before changing a rule. Record who
decided what, when, where and why in the [register](brain/decisions/README.md).
Distinguish agent defaults from user requirements. Use an ADR for architecture
or costly reversals. Follow the [brain skill](.claude/skills/brain/SKILL.md)
and use `mise run decision new <slug>` for a rule or append `--adr` for an ADR.
Keep existing IDs. List records with `mise run decision index` without editing the index.

## Contracts

This library keeps callers' binaries and desktop payloads at the same version.
Keep project names, version and asset naming in the caller's Project descriptor.
Respect package ownership, MSI handoff and locking. Preserve offline builds
without default features and the caller-selected TLS provider with updater.
Use sample projects and temporary installs. Verify platform-specific paths on
Windows and macOS and review the caller fixtures before changing public APIs.

## Completion

- Preserve layered commits with bracketed branch subjects and at most 149 files per branch.
- Correct affected brain pages in the same branch. Cite implementation and tests.
  Maintain [contract paths](brain/impact.json). For an unchanged mapped page,
  explain why in a commit body with `Brain-unchanged: path.md | reason`.
- Update [Unreleased](CHANGELOG.md) for user-visible changes.
- Run `mise run check` while editing and `mise run gate` on committed work.
  The Linux Rust coverage floor is 88% on the way to 98%.
  Use `mise run audit` for full history, dependency and documentation checks.
- Use the shared `babysit-pr` skill for branch preparation and hosted OCR.
  Drafts skip review unless a maintainer requests that exact head. Check the
  bot's `OCR / review` verdict. Baseline and CI comparisons give no review approval.
  Stop after the initial review and one delta review. Coordinate the shared slot and batch fixes.
  Only push to origin. Use [release](.claude/skills/release/SKILL.md) for releases.

Tags are the distribution artifact. Check downstream project pins and release
asset naming before coordinating a release.
