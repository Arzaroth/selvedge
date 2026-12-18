# DEC-20261218-f41093 Install a compiled frontend from the build output

**Kind** Rule

**Status** active

**Who** TokenGauge's `compiled` flag was folded into the extracted code. The maintainer committed it with an AI coding agent as co-author.

**When** 2026-09-16

**What** A payload is looked up under `frontends/` in an extracted archive first. In a checkout, a frontend marked `compiled` is taken from `build/frontends/<payload>`, never from its source directory, while other frontends are taken from `<payload>` at the repository root.

**Why** A compiled frontend's sources are the compiler's input, and installing them lands an extension the shell refuses to load.

**Where** `src/frontend.rs#Frontend.payload_in` `src/frontend.rs#Frontend.checkout_payload` `src/frontend.rs#BUILD_ROOT` `src/frontend.rs#ARCHIVE_ROOT`

**Tests** `src/frontend.rs#payload_is_found_in_an_archive_or_a_checkout` covers the archive and an uncompiled checkout, and `src/frontend.rs#archive_layout_resolves_every_frontend` covers the archive layout. No test covers the build/ lookup for a compiled frontend.

**Evidence** The first commit e750463 explains the flag and its origin in TokenGauge.

**Revisit** If a caller's build script stops writing the archive layout under `build/`.
