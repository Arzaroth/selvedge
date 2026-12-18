# DEC-20261218-f1856d Find a sibling program where the installers put it

**Kind** Rule

**Status** active

**Who** The maintainer moved the lookup from both callers on the feature/usage-contracts branch, committed with an AI coding agent as co-author.

**When** 2026-11-01

**What** `installed` looks for a program on `PATH`, then in `~/.local/bin`, and appends `.exe` on Windows.

**Why** Both callers found each other's binary this way and each kept its own copy. A GUI or service started outside a login shell often has no `~/.local/bin` on its `PATH`, which is where the installers put the binaries.

**Where** `src/proc.rs#installed` `src/proc.rs#installed_in`

**Tests** `src/proc.rs#a_program_off_path_is_found_where_the_installer_puts_it` on Unix. No test covers the Windows suffix.

**Evidence** bc924a3 and 7bc1fa6 add the lookup and the Windows suffix. The README section "Finding installed programs" restates it.

**Revisit** If an installer starts using another directory.
