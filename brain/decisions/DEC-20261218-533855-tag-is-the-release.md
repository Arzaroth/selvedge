# DEC-20261218-533855 Distribute the crate by tag

**Kind** ADR

**Status** active

**Who** The maintainer committed the release workflow in PR 3 with an AI coding agent as co-author. Who chose tag-only distribution over a registry is unknown.

**When** 2026-09-16

**What** Callers depend on a git tag, so the tag is the artifact and nothing is uploaded. A `v*` tag publishes a GitHub Release with notes from the matching CHANGELOG section, and the workflow refuses a tag whose version differs from `Cargo.toml`.

**Why** The repository had ten tags and no Release objects, so the only record of what changed between two pins was the commit log. A library consumed by tag that carries another version in its manifest is seen by every caller under the wrong name, and nothing else would catch it.

**Where** `.github/workflows/release.yml` `Cargo.toml`

**Tests** The "The tag and the manifest agree" step in `.github/workflows/release.yml` enforces the version match on every release. It runs only when a tag is pushed or dispatched.

**Evidence** PR 3 (ad062f5) describes the missing releases and the tag check. AGENTS.md says tags are the distribution artifact and asks for downstream pins to be checked before a release.

**Revisit** If the crate is published to crates.io or a caller starts consuming release artifacts.

**Alternatives** Publishing to a package registry was not adopted. History does not record whether it was considered.

**Consequences** Every release bumps `Cargo.toml` and adds a CHANGELOG section before tagging. Downstream projects pin tags and must be checked before release.
