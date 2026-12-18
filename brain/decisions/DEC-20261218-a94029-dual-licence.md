# DEC-20261218-a94029 License the crate under MIT or WTFPL

**Kind** ADR

**Status** active

**Who** The maintainer licenses the code as its sole author and copyright holder. The dual licence landed in PR 4, co-authored by an AI coding agent.

**When** 2026-09-16

**What** selvedge is available under either the MIT License or the WTFPL version 2, at the user's choice, with the SPDX expression `MIT OR WTFPL` in the manifest. No third-party code is vendored and no dependency is copyleft.

**Why** The crate started under MIT. WTFPL was added beside it to match TokenGauge, so callers do not have to reason about two different permissive licences, and it costs nothing to add. One person wrote every line that came here, so no contributor's terms constrain the choice.

**Where** `LICENSE` `LICENSE-MIT` `LICENSE-WTFPL` `Cargo.toml#license`

**Tests** No automated check compares `LICENSE`, the licence texts and `Cargo.toml#license`, or audits dependency licences. The README "Provenance and licence" section records the manual audit.

**Evidence** The first commit e750463 shipped the MIT text as `LICENSE`. PR 4 (16cb010) added WTFPL, split the texts and audited provenance and dependencies. PR 5 (84be898) withdrew the claim that TailGauge was GPL and stopped describing callers' licences.

**Revisit** If outside contributions arrive or a copyleft dependency is proposed.

**Alternatives** MIT alone was the initial state. History does not record any other licence being considered for this crate.

**Consequences** Contributions must be acceptable under both licences. A dependency change needs a manual licence check because nothing enforces it.
