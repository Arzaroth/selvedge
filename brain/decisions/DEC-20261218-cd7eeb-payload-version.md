# DEC-20261218-cd7eeb Read each payload's version from its own manifest

**Kind** Rule

**Status** active

**Who** The maintainer committed the public reader with an AI coding agent as co-author.

**When** 2026-09-16

**What** A frontend's version is read from the manifest its desktop uses: `KPlugin.Version` in Plasma `metadata.json`, `version-name` in GNOME `metadata.json` and `version` in Omarchy `manifest.json`, tolerating a number and a leading `v`. `version_in` is public.

**Why** Skew between the binary and its frontends must be visible rather than silent. A project's own tests need to read a payload's version to check its manifests against its binary before a release, which is faster than the release workflow refusing the tag after a push.

**Where** `src/frontend.rs#Frontend.version_in` `src/frontend.rs#VersionSource`

**Tests** `src/frontend.rs#version_is_read_from_each_metadata_shape`.

**Evidence** a242f82 made `version_in` public and gives the reason. The version sources are in the first commit e750463.

**Revisit** When a desktop changes its manifest format.
