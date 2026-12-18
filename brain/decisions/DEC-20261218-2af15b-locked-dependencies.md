# DEC-20261218-2af15b Build and test against the committed lockfile

**Kind** Rule

**Status** active

**Who** The maintainer committed the lockfile with the first commit and the `--locked` builds with the CI added the same day, both with an AI coding agent as co-author. Who chose to commit a lockfile for a library is unknown.

**When** 2026-09-16

**What** `Cargo.lock` is tracked, and every build, test, lint and coverage command passes `--locked`, so it fails instead of resolving different dependency versions.

**Why** unknown. No commit states the reason. The effect is that CI, local checks and releases test the same dependency versions, and a dependency change shows up as a reviewed lockfile diff.

**Where** `Cargo.lock`

**Tests** `.github/workflows/ci.yml`, `.repo/test`, `.repo/lint` and `.repo/coverage` all run Cargo with --locked.

**Evidence** `Cargo.lock` is in the first commit e750463. a28e96d added CI with `cargo build --locked` and `cargo test --locked`, and eb31775 extended it to the build without default features.

**Revisit** When a dependency update is due, or if callers report incompatibilities hidden by the lockfile, since they resolve their own versions.
