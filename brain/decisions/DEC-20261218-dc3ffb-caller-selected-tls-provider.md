# DEC-20261218-dc3ffb Let the caller choose the TLS provider

**Kind** ADR

**Status** active

**Who** The maintainer committed the feature with an AI coding agent as co-author. Which caller prompted it is unknown, the README names iroh and quinn as examples of ring users.

**When** 2026-10-11

**What** The `updater` feature is the updater without `self_update`'s rustls feature. rustls is linked through reqwest's `rustls-no-provider` and uses whatever crypto provider the caller installs as the process default. `self-update`, the default, keeps bringing aws-lc.

**Why** A binary already built on ring should not link aws-lc beside it.

**Where** `Cargo.toml#updater`

**Tests** `.repo/lint` and `.github/workflows/ci.yml` run Clippy with --no-default-features --features updater. No test installs a provider and performs a request.

**Evidence** d71b0c8 on the feature/package-owners branch. The README "Features" section documents installing the provider before calling the updater.

**Revisit** When reqwest or self_update change how they select a rustls provider.

**Alternatives** Keeping only `self-update` forced aws-lc on every caller.

**Consequences** A caller using `updater` must install a process-default provider before any update call, or the request fails at run time.
