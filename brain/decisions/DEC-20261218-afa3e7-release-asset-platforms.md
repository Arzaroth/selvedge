# DEC-20261218-afa3e7 Name release assets by project-declared platform

**Kind** ADR

**Status** active

**Who** The maintainer committed the naming and the per-project target table with an AI coding agent as co-author. Who asked for target-triple support is unknown.

**When** 2026-10-11

**What** An update downloads the asset named `<primary>-<tag>-<target><suffix>`, where the suffix is `.zip` on Windows and `.tar.gz` elsewhere and `<target>` is the running OS and architecture spelled as the project's `targets` table says. `SHORT_TARGETS` is the `<os>-<arch>` spelling both callers use. The target names the OS as well as the architecture, and a release with no asset for this platform is refused. `ARCHIVE_SUFFIX` and `arch_target` are public.

**Why** A project releasing under Rust target triples could not update with a fixed spelling. Naming only the architecture once matched the Linux tarball on Windows. Falling back to any asset with the suffix handed an aarch64 machine the x86_64 tarball. The names are public because only the consumer's own tests can check that its release workflow publishes what this crate looks for, and a mismatch otherwise ships a release nothing can update from while CI stays green.

**Where** `src/lib.rs#Target` `src/lib.rs#SHORT_TARGETS` `src/update.rs#ARCHIVE_SUFFIX` `src/update.rs#arch_target`

**Tests** `src/update.rs#a_project_releasing_under_target_triples_finds_its_asset`, `src/update.rs#every_platform_asks_for_an_asset_no_other_platform_matches`, `src/update.rs#a_release_with_no_asset_for_this_platform_is_an_error`, `src/update.rs#windows_on_arm_has_a_short_target` and `src/update.rs#the_archive_kind_matches_the_suffix_the_updater_asks_for` cover the naming and the refusal.

**Evidence** 3d2d0f2 (2026-09-16) made the suffix and target public. PR 1 (5c73c4d, 2026-09-16) made the asset and extractor follow the platform. PR 3 (ad062f5, 2026-09-16) removed the suffix-only fallback. 7f43df3 (2026-10-11) added `Project.targets` and `SHORT_TARGETS` with windows-aarch64.

**Revisit** When a caller publishes another archive format or a platform two targets would both match.

**Alternatives** A spelling hardcoded in the crate excluded projects releasing under target triples. An architecture-only target or a suffix-only fallback downloaded binaries for another platform.

**Consequences** A caller's release workflow and its `targets` table must change together. Renaming a published asset strands every installed copy that still looks for the old name.
