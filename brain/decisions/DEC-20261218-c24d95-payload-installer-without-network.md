# DEC-20261218-c24d95 Ship the payload installer without the network stack

**Kind** ADR

**Status** active

**Who** TokenGauge's existing feature split set the requirement. The maintainer committed the change with an AI coding agent as co-author.

**When** 2026-09-16

**What** The `self-update` feature is on by default and brings the updater. With `default-features = false` a caller still gets `frontend`, `state` and `proc`, and the `update` module is absent.

**Why** TokenGauge gates its updater so its GUIs never link a network stack: they read a cached check and shell out to the binary that owns the network. Installing a payload is a file copy. One unconditional dependency would have forced the migration to choose between that feature and this crate.

**Where** `Cargo.toml` `src/lib.rs#update`

**Tests** `.repo/test` runs the suite with --no-default-features, `.repo/lint` runs Clippy on that combination, and `.github/workflows/ci.yml` builds and tests it. `tests/callers.rs#a_caller_can_take_the_payload_installer_without_the_updater` exercises the payload and state API a GUI uses.

**Evidence** eb31775 explains the build-topology gap and why CI builds the combination nobody builds by hand. The README "Features" section states the contract. PR 2 (84a6b8f) kept the cache lock in `state` so announcing an update does not require `self-update`.

**Revisit** If a caller needs part of the updater without the network, or the GUIs stop shelling out.

**Alternatives** One unconditional dependency, or callers splitting the crate themselves.

**Consequences** Code that needs the network must stay behind the `updater` feature. Anything a GUI needs, such as the cache lock, must live outside `update`.
