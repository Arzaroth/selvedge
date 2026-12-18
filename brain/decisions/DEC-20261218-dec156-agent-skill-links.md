# DEC-20261218-dec156 Expose the project skills to every agent through links

**Kind** Rule

**Status** active

**Who** The maintainer's new-repo template prescribes the links. The maintainer committed them with the repository baseline.

**When** 2026-12-16

**What** `.agents/skills/brain` and `.agents/skills/release` are relative symlinks to the canonical skills under `.claude/skills/`.

**Why** The baseline commit shares agent instructions between agents. Linking keeps one copy of each skill instead of a duplicate that could drift. No surviving text explains the choice further.

**Where** `.agents/skills/*`

**Tests** No automated check verifies the link targets. `mise-tasks/check` validates the brain and decision guidance the links expose.

**Evidence** cb0a0d9 adds the links with the subject "share agent instructions". The new-repo skill says to link brain and release into `.agents/skills/` with relative symlinks, or short Markdown entry points where the host forbids symlinks.

**Revisit** If a host refuses symlinks or the agents converge on one skills directory.
