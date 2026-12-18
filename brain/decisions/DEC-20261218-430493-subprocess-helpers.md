# DEC-20261218-430493 Share one set of subprocess helpers

**Kind** Rule

**Status** active

**Who** The maintainer moved the helpers from both callers in PR 2, committed with an AI coding agent as co-author.

**When** 2026-09-16

**What** `which` resolves a program on `PATH` and only accepts a file with an execute bit on Unix. `run`, `run_quiet` and `output` never inherit stdin, and a missing or failing program is an answer (`None` or `false`) rather than an error. `selvedge::which` stays re-exported from the crate root.

**Why** Both callers had reimplemented these helpers. TokenGauge's `which` stopped at `is_file`, so a readable file named like a program, without an execute bit, answered for it and the spawn then failed somewhere less obvious. A dedicated dependency or a `which` subprocess was not worth it for reading `PATH`. The re-export kept existing callers compiling.

**Where** `src/proc.rs#which` `src/proc.rs#is_executable` `src/proc.rs#run` `src/proc.rs#run_quiet` `src/proc.rs#output`

**Tests** `src/proc.rs#a_file_that_is_not_executable_is_not_a_program`, `src/proc.rs#a_name_that_is_not_on_path_resolves_to_nothing` and `src/proc.rs#output_is_trimmed_and_a_failure_is_not_an_answer`.

**Evidence** PR 2 (84a6b8f) explains the move and the execute-bit check. The module documentation states the shared rules, and the comment on `which` gives the reason for not taking a dependency.

**Revisit** If a caller needs to feed stdin to a child or distinguish a missing program from a failed one.
