# DEC-20261218-1fd570 Let a fork redirect updates through an environment variable

**Kind** Rule

**Status** active

**Who** The maintainer committed the override and its fallback with an AI coding agent as co-author. Who requested fork support is unknown.

**When** 2026-09-16

**What** `Project.repo_env` names an environment variable that replaces the built-in `owner/repo` at run time. A value without a slash falls back to the built-in repository instead of producing an empty owner. Each project uses its own variable.

**Why** A fork can update from its own releases without a rebuild. The variable comes from outside the program and can hold anything, so a malformed value must not become a repository owner of an empty string. Two callers sharing one variable would let one redirect the other.

**Where** `src/lib.rs#Project.repo` `src/lib.rs#Project.owner_and_name`

**Tests** `src/lib.rs#a_malformed_repo_override_falls_back_to_the_one_built_in` and `src/lib.rs#a_well_formed_override_is_taken_whole` cover both branches, serialised by `src/lib.rs#env_lock`. `tests/callers.rs#the_repository_is_overridable_per_project` checks the two callers use different variables.

**Evidence** `repo_env` exists since the first commit e750463. PR 3 (ad062f5) added the fallback tests and explains why the fallback matters and why tests that move the environment take turns.

**Revisit** If releases move off GitHub or a caller needs a different override mechanism.
