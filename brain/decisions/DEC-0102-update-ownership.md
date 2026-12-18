# DEC-0102 Respect installation ownership during updates

**Kind** ADR

**Status** active

**Who** Original decision maker unknown. Codex recorded the surviving evidence on 2026-12-18.

**When** unknown

**What** Use the package manager for managed packages, hand MSI installs to the installer, and lock direct updates before replacing the binary and desktop payloads.

**Why** Only the installer that owns the files can keep its package state consistent. Mixing payload versions also breaks the caller's release contract.

**Where** `src/update.rs` `src/state.rs`

**Tests** `src/update.rs` `tests/callers.rs`

**Evidence** [Update ownership contract](../features/updates.md)

**Revisit** When adding another installation owner or changing the archive contract.

**Alternatives** Unconditional binary replacement would bypass package ownership.

**Consequences** Callers must handle installer handoff and coordinate frontend installation.
