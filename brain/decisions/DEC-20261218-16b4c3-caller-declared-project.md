# DEC-20261218-16b4c3 Callers declare their project in one value

**Kind** ADR

**Status** active

**Who** The maintainer extracted the crate to serve TailGauge and TokenGauge and committed it with an AI coding agent as co-author. Who proposed a single caller-supplied descriptor, rather than per-caller code, is unknown.

**When** 2026-09-16

**What** Everything the machinery cannot know about a project (binaries with the primary first, release repository and its override variable, version, frontends, aliases, legacy names, platform spellings and MSI marker key) is declared by the caller in a `Project` and threaded through as `&'static Project`. The version must be the caller's `CARGO_PKG_VERSION`. The crate's own tests drive everything against `SAMPLE`, a project that does not exist.

**Why** Both callers carried about 1,400 lines of the same machinery whose main difference was the project's name. Declaring what differs keeps the crate from becoming one caller under another name, and passing the value in rather than reading a global lets a test describe a project that does not exist. This crate's own `CARGO_PKG_VERSION` would report the crate, not the caller.

**Where** `src/lib.rs#Project` `src/lib.rs#Project.primary` `src/lib.rs#SAMPLE`

**Tests** `tests/callers.rs` declares both real callers as they declare themselves and keeps their call sites compiling, so a surface change that breaks either fails the build. `src/lib.rs#the_primary_is_the_first_binary` checks the primary binary is the first one.

**Evidence** The first commit e750463 describes the duplication and the descriptor. a28e96d on the same day replaced `binary` with `binaries` and added `msi_marker_key` so TokenGauge, with two binaries and an MSI, could use it. The README sections "What a caller provides" and "Tests" describe the same contract.

**Revisit** When a third caller needs something the descriptor cannot express.

**Alternatives** Keeping a copy in each caller had already diverged into 1,406 and 1,538 lines. Reading the project from a global would stop tests from driving a project that does not exist.

**Consequences** Every new per-project difference becomes a public field, which is a breaking change for both callers. `tests/callers.rs` must be updated with the real callers' declarations when they change.
