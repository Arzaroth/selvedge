# DEC-20261218-a3866b Hold the update lock on an open descriptor

**Kind** ADR

**Status** active

**Who** CodeRabbit reported the stale lock file on TailGauge PR 11, where the fix was deferred to this crate. The maintainer committed the fix with an AI coding agent as co-author.

**When** 2026-09-16

**What** An update takes an exclusive kernel lock with `File::try_lock` on `.<primary>-update.lock` in the install directory, held for as long as the descriptor is open. Each project locks separately. The crate requires Rust 1.89, where `File::try_lock` is stable.

**Why** The earlier lock created a file and removed it on a clean exit, so an update killed mid-download blocked every later update until someone deleted the file by hand. A process that dies closes its descriptors, so a kernel lock disappears with it. Two projects can share an install directory and must not refuse each other.

**Where** `src/update.rs#UpdateLock` `Cargo.toml`

**Tests** `src/update.rs#a_lock_file_left_by_a_dead_process_does_not_block_the_next_update`, `src/update.rs#two_projects_sharing_an_install_directory_lock_separately` and `src/update.rs#the_lock_is_exclusive_and_released_on_the_way_out`.

**Evidence** 7c9e1f8 describes the bug, the rejected alternative and the report. It also added the `rust-version` comment in `Cargo.toml`. The README "The lock" section restates the rule.

**Revisit** If the minimum Rust version must drop below 1.89 or an install directory sits on a filesystem without advisory locks.

**Alternatives** Expiring the lock file by age would let a second process take the lock during a slow download and race the first through the same staging directory.

**Consequences** Callers must build with Rust 1.89 or later. A lock file remains on disk after an update, which is harmless because its existence means nothing.
