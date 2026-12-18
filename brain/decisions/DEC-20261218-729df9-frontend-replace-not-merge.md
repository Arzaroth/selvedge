# DEC-20261218-729df9 Replace a frontend payload whole, through a staged copy

**Kind** Rule

**Status** active

**Who** The rule came with the code extracted from TailGauge's copy, committed by the maintainer with an AI coding agent as co-author. Who first chose it in TailGauge is unknown.

**When** 2026-09-16

**What** A frontend install copies the payload into a hidden staging directory beside the destination, compiles GSettings schemas there, moves the old install aside, renames the staged copy into place and only then removes the old one. A failure at any step removes the staging directory and leaves the previous install where it was. The install replaces the directory rather than merging into it.

**Why** A file dropped upstream must disappear from the install, or a stale QML file keeps loading beside the new one. Staging beside the destination makes the final move a rename on the same filesystem and keeps desktop scanners from loading a half-written copy. GNOME switches to the extension's own schema directory as soon as `schemas/` exists and then fails without `gschemas.compiled`, so a machine without the schema compiler must keep its old install rather than gain a broken one.

**Where** `src/frontend.rs#Frontend.install_into` `src/frontend.rs#compile_schemas` `src/frontend.rs#Frontend.schemas_ready`

**Tests** `src/frontend.rs#install_replaces_rather_than_merges`, `src/frontend.rs#a_failed_replacement_leaves_the_old_install_where_it_was`, `src/frontend.rs#a_failed_install_leaves_nothing_staged` and `src/frontend.rs#a_gnome_install_compiles_its_schemas`.

**Evidence** The staging, rollback and schema compilation are present since the first commit e750463, which says the code was taken from TailGauge's copy. Their reasons survive in the comments of `install_into` and `compile_schemas`.

**Revisit** If a desktop starts loading payloads from a location that cannot be renamed atomically.
