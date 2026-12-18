# DEC-20261218-6c1f7b Refuse symlinks inside a frontend payload

**Kind** Rule

**Status** active

**Who** The rule came with the code extracted from TailGauge's copy, committed by the maintainer with an AI coding agent as co-author. Who first chose it is unknown.

**When** 2026-09-16

**What** Copying a payload fails on any symlink instead of copying or following it.

**Why** The Omarchy plugin registry refuses a plugin folder that contains a symlink, no shipped payload contains one, and a link could resolve differently on the target machine.

**Where** `src/frontend.rs#copy_dir`

**Tests** No automated test covers the refusal. `src/frontend.rs#copy_dir` is the only enforcement.

**Evidence** The refusal and its reason are in the first commit e750463, in the comment inside `copy_dir`.

**Revisit** If a payload needs a link or the Omarchy registry accepts them.
