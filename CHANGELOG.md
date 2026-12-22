# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

This crate is consumed as a git dependency pinned by tag, so a release here is
a tag its callers move onto deliberately. TailGauge, TokenGauge, remuda and wyrmyon use the infrastructure here.

## [Unreleased]

### Added

- The README now features the Selvedge logo.

## [0.21.0] - 2026-12-13

### Removed

- AI provider data and usage formats now live in Inferfolio. Replace the
  `selvedge::` prefix with `inferfolio::` for `accounts`, `brands`, `catalog`,
  `plans` and `usage`. Provider assets and the pricing canary moved with them.
  The updater, desktop installer, cached state and process helpers are unchanged.

## [0.20.0] - 2026-12-13

### Added

- The catalog lists the X Subscription's Teams seats under `cursor` and
  `grok` (`x_teams_premium`, `x_teams_super`, `x_teams_ultra`), weighed 4, 14
  and 48 Plus subscriptions: a Premium seat is a Premium's own pool, Super
  3.5x and Ultra 12x that.
- z.ai's Team seats under `glm` (`team_standard`, `team_premium`), weighed
  66 and 155 thousand weekly credits, the unit the individual plans are in.
- opencode Go Teams (`go_teams`, $20 a member) and Kimi Business
  (`business`, $600 a seat a year), priced and unweighed: neither states its
  allowance as a multiple of a plan.

### Changed

- Cursor and x.ai's pricing pages now redirect to grok.com/pricing (Cursor
  is Grok Build since 2026-11-30), so the canary watches that page, and the
  X Subscription's weights cite it rather than third-party guides. The
  legacy Cursor and SuperGrok plans are noted as kept until switched or
  cancelled.
- ChatGPT's Pro 100, 200 and 500 cite OpenAI's 2026-11-08 statement of
  10x, 20x and 50x Plus. No weight moves.
- Go Plus is noted as four times Go on most models rather than every one.

## [0.19.0] - 2026-12-09

### Added

- `accounts::claude` derives a Claude login's account id from its
  `accountUuid` and `organizationUuid` (`<account>__<organization>`), so one
  account holding a personal plan and a Team seat is two logins.
  `accounts::claude_account` reads the `accountUuid` back out.

## [0.18.0] - 2026-12-09

### Added

- The catalog lists Google's AI plans under `antigravity`, by the tier id
  `loadCodeAssist` names them with: Pro (`g1-pro-tier`), Ultra 5x
  (`g1-ultra-lite-tier`) and Ultra 20x (`g1-ultra-tier`), weighed 1, 5 and 20
  against Pro since the I/O 2026 split. The single Ultra plan before it carries
  its $249.99 price and no weight.

## [0.17.0] - 2026-11-18

### Added

- `proc::start_time` answers on macOS too, in microseconds since the epoch
  (`proc_pidinfo`'s `pbi_start_tvsec` and `pbi_start_tvusec`), the value
  remuda writes as its serve record's `started` there.

## [0.16.0] - 2026-11-13

### Added

- **The usage export by the hour**: `usage::export::BY_HOUR` (`--by-hour`)
  asks for a row per hour of the record instead of per local day, each with
  `from` and `until`, so a reader can split spend at the instant a quota
  window reset.

## [0.15.0] - 2026-11-06

### Added

- Brand marks for Antigravity, Copilot, DeepSeek, MiniMax and Muse.

## [0.14.0] - 2026-11-05

### Changed

- **Codex and OpenRouter wear their current marks**: Codex's cloud with a
  prompt in place of OpenAI's knot, and OpenRouter's loop in place of its old
  arrows, both from lobe-icons.
- **Codex, Cursor and OpenRouter draw their mark in the foreground**
  (`mark_color` is `None`) and keep their colour as an accent. Their marks are
  black and white, and tinting them read as a recoloured logo.

## [0.13.0] - 2026-11-03

### Added

- **`catalog`, what each subscription costs and weighs, and since when.**
  Every plan TokenGauge and remuda know, by the id its provider's API names it
  with, as dated terms: monthly list price, weight against the provider's base
  plan, and the source where one was recorded. `Plan::on` reads the term a past day
  was under. It is seeded with the ChatGPT Pro history (5x and 20x, the
  renames, Pro 500, the Pro 200 cut for new subscribers and the 29 October
  doubling) and Claude's Max and Ultra, with each provider's current list
  prices, and Cursor's and Grok's X Subscription plans (12 October 2026)
  beside the legacy ones their subscribers keep. A plan can weigh in its own
  `unit` when its line is not the provider's base one.
- **A daily canary** compares each pricing page's dollar figures with the
  catalog's and opens an issue when one moves, except on pages that fill their
  prices in with a script, which it lists as unchecked.

### Changed

- `Seat::weight` and `MaxPlan::weight` read the catalog. `TEAM_STANDARD_WEIGHT`
  and `TEAM_PREMIUM_WEIGHT` are gone: `Seat::Standard.weight()` and
  `Seat::Premium.weight()` say the same.

## [0.12.0] - 2026-11-01

### Added

- **`usage`, the records remuda writes and TokenGauge reads.** `usage::ledger`
  is which login each CLI spent and when, with `Ledger::login_at` as the rule
  for a billed request; `usage::requests` is remuda's proxy log, one line per
  request with the ids a transcript records, so a reader counts it once;
  `usage::export` is what `tokengauge --usage-json` prints, with a row's
  cost `null` when its model had no price that month. `TokenCounts` and
  `account_digest` move here from TokenGauge unchanged, wire names included.
- **`proc::installed` and `proc::start_time`.** Finding a sibling binary off
  `PATH` in `~/.local/bin`, and field 22 of a process's stat line, which both
  callers kept their own copy of.

## [0.11.0] - 2026-11-01

### Added

- **`plans::max_plan` and `MaxPlan`.** Claude renamed Max 5x to Max and Max
  20x to Ultra, and the 20x only ever described the 5-hour session, which a
  verified Ultra account no longer has: its weekly allowance is 10x a Pro's. `max_plan` names
  the plan a rate-limit tier is sold as, and `MaxPlan::weight` is what it
  weighs in a pooled weekly meter (5 and 10), where `tier_multiplier`'s 20
  overstated Ultra twice over. A Team premium seat can carry the `_5x` tier
  too, so a caller rules a Team plan out before using it.

## [0.10.0] - 2026-10-22

### Added

- **`Brand::foreground_mark` and `Brand::mark_color`.** Kimi's K is black
  beside its blue dot, so a caller tinting the mark in the brand colour drew
  the whole K blue. `mark_color` is the colour to give `currentColor`: the
  brand's, or `None` for the caller's foreground.

## [0.9.0] - 2026-10-22

### Added

- **`brands`: each provider's mark and colour.** TokenGauge carried the SVGs
  and remuda a hand copy of them, and both had drifted from the providers'
  own logos. Kimi's mark is its current K with the blue dot, opencode's has
  the block inside its frame, and Z.ai, opencode and Grok are black and white
  (`color: None`, drawn in the caller's foreground) rather than given a
  colour that is not theirs.

## [0.8.0] - 2026-10-12

### Added

- **`plans::team_seat`: which seat a Claude Team login holds.** A rate-limit
  tier naming an `Nx` makes it premium whatever the seat tier is called - a
  premium seat reports `team_tier_1` beside `default_claude_max_5x` - and
  `team_standard` / `team_premium` decide otherwise. `Seat::weight`,
  `TEAM_STANDARD_WEIGHT`, `TEAM_PREMIUM_WEIGHT` and `tier_multiplier` come
  with it, so TokenGauge and remuda stop each carrying the rule.

## [0.7.1] - 2026-10-11

### Fixed

- **A zip that lists its directories unpacks.** self_update's extractor
  created a file for every entry, so a release zip built by 7-Zip failed on
  its first directory and no Windows update could succeed. Zips are unpacked
  here now, and an entry whose name leads outside the staging directory is
  refused rather than written there.
- **A staged binary must be a regular file.** A symlink in the archive was
  installed as a symlink, and its target made executable.

### Added

- **An MSI owns only the copy in its directory.** Beside the ProductCode, the
  marker key may hold `InstallDir`; a copy running from anywhere else is not
  the MSI's. A marker without it covers every copy, as before.

## [0.7.0] - 2026-10-11

### Added

- **Who owns the binary, before anything is fetched.** `update::owner`
  returns the `Owner` an update must not go around, now public, and
  `Owner::advice` says how to upgrade instead. Besides Homebrew and an app
  bundle it knows a distribution's package (under `/usr` outside
  `/usr/local`, named by the dpkg, rpm or pacman database it finds), the Nix
  store, a snap, and the project's MSI. `apply` refuses the new ones too:
  replacing a file a package database lists leaves it describing a version
  that is gone.
- **Archives that wrap their files in a directory.** An archive holding one
  directory named after the asset, `<name>-v1.2.3-<target>/`, is read from
  inside it.
- **Windows on arm64**: `windows-aarch64` in `SHORT_TARGETS`.
- **`updater`: the updater without a TLS provider.** `self-update` links
  aws-lc through self_update's rustls feature; `updater` leaves the provider
  to the caller, who installs one as the process default, so a binary built on
  ring links one crypto library rather than two.

### Changed

- **A project names its own platforms.** `Project` gains `targets`, how each
  platform is spelled in the release's asset names, so a project releasing
  under Rust target triples can update too. Both callers set
  `targets: selvedge::SHORT_TARGETS` to keep `<os>-<arch>`.
  `update::arch_target` takes the project.

## [0.6.0] - 2026-10-10

### Added

- **`plans`: several subscriptions added up into one meter.** `pool` counts
  each plan in units of the largest ("105% of 105%" for a spent Max 20x and
  Pro), gives the pooled fraction a bar fills to, and each plan's split-bar
  segment, a tenth of the bar at least. `whole_percent` rounds a half to even,
  as `{:.0}` does. TokenGauge and remuda each had a copy, one of them in
  TypeScript. Weights may be fractional: a Claude Team seat is 1.25 Pros.

## [0.5.0] - 2026-09-29

### Added

- **An app bundle is replaced whole.** `apply` refuses when the running binary
  sits under a `.app/Contents/` and points at the latest release to download
  instead, whether it was launched from the bundle or through a symlink inside
  it. A binary swapped inside a signed bundle breaks its seal, and macOS then
  reports the whole app as damaged.

## [0.4.0] - 2026-09-25

### Added

- **macOS.** `arch_target` answers `macos-x86_64` and `macos-aarch64`. It used
  to answer `linux-*` for anything that was not Windows, so a Mac running an
  update would have downloaded the Linux tarball and installed ELF binaries
  over itself. Any other platform is now refused rather than handed Linux.
- **A Homebrew install is left to Homebrew.** `apply` refuses when the running
  binary resolves into a `Cellar`, and says to run `brew upgrade` instead.
  Replacing the keg's files in place leaves brew describing a version that is
  no longer on disk. A binary whose own path cannot be resolved is refused too,
  since that unresolved path is the brew symlink.

### Fixed

- The README described the callers' licence terms. It said TailGauge is
  GPL-3.0-or-later, which its `Cargo.toml` said and its `LICENSE` file did not.
  What another repository is licensed under is that repository's to state, so
  the claim is gone rather than corrected.

### Changed

- Dual-licensed MIT OR WTFPL, matching TokenGauge. It was MIT; nothing is taken
  away.

## [0.3.2] - 2026-09-16

### Added

- `update::silence_progress()` stops downloads drawing a progress bar. The bar
  goes to stdout, which is right for a command line and wrong for a terminal UI
  that owns the screen: it was written across the last frame the UI painted.

## [0.3.1] - 2026-09-16

### Fixed

- **An update could install binaries for another platform.** `asset_for` looks
  for the running target and then falls back to any asset whose name merely
  carries the archive suffix, so a release whose aarch64 build failed handed an
  aarch64 machine the x86_64 tarball and the update succeeded. A release that
  does not carry this platform is now refused as one.

### Changed

- `Applied` derives `Debug`.

## [0.3.0] - 2026-09-16

### Added

- `state::announce_if_new`, which fires a one-shot announcement for a version
  not yet announced. The guard, the claim and the write-back happen under the
  lock a check and an update already take; the caller supplies only the
  wording. A caller doing this for itself was the one writer of that file not
  participating in the lock, and an update finishing mid-announcement was
  undone on paper.
- `proc`: `which`, `has`, `run`, `run_quiet` and `output`. `which` answers only
  for a file that is executable, which the copies in both callers did not.

## [0.2.2] - 2026-09-16

### Fixed

- A check read the cache, spent seconds asking GitHub, then wrote what it had
  decided before the call, over a file `apply` writes under a lock the check
  never took. An update finishing inside that window was undone, and the cache
  went on offering an update to the version already installed.

## [0.2.1] - 2026-09-16

### Fixed

- The release asset and the extractor follow the platform. `arch_target`
  matched on the architecture alone, so an x86_64 Windows build asked for the
  `linux-x86_64` asset, and `ARCHIVE_SUFFIX` and the extractor were hardcoded
  to gzipped tar beside it.

## [0.2.0] - 2026-09-16

### Added

- A `self-update` feature, on by default. Without it the payload installer and
  the cached state arrive with no network stack behind them, which is what a
  GUI reading a cached check needs.

## [0.1.0] - 2026-09-16

### Changed

- Generalised to fit a second caller: two binaries where there was one, aliases
  an update has to keep pointing at the new copy, and an MSI-owned install on
  Windows.

## [0.0.1] - 2026-09-16

### Added

- The updater and the desktop payload installer, extracted from TailGauge.

[Unreleased]: https://github.com/Arzaroth/selvedge/compare/v0.20.0...HEAD
[0.20.0]: https://github.com/Arzaroth/selvedge/compare/v0.19.0...v0.20.0
[0.5.0]: https://github.com/Arzaroth/selvedge/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/Arzaroth/selvedge/compare/v0.3.2...v0.4.0
[0.3.2]: https://github.com/Arzaroth/selvedge/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/Arzaroth/selvedge/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/Arzaroth/selvedge/compare/v0.2.2...v0.3.0
[0.2.2]: https://github.com/Arzaroth/selvedge/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/Arzaroth/selvedge/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/Arzaroth/selvedge/compare/v0.1.1...v0.2.0
[0.1.0]: https://github.com/Arzaroth/selvedge/compare/v0.0.4...v0.1.0
[0.0.1]: https://github.com/Arzaroth/selvedge/releases/tag/v0.0.1
