# DEC-20261218-a31c13 Keep build and coverage output out of the repository

**Kind** Rule

**Status** active

**Who** The maintainer committed both ignore entries. The `*.profraw` entry came with the coverage gate.

**When** 2026-12-16

**What** Git ignores Cargo's `/target` directory and the `*.profraw` profiles written by coverage runs.

**Why** Both are generated on every build or coverage run and describe one machine's state, not the source.

**Where** `.gitignore`

**Tests** No automated check. `.repo/coverage` is the run that writes the ignored profiles.

**Evidence** `/target` is in the first commit e750463 (2026-09-16). 29e3222 added `*.profraw` together with `.repo/coverage`.

**Revisit** When another tool writes generated files into the checkout.
