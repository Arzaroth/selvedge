# DEC-20261218-64d7f2 Tell a live process from a recycled pid by its start time

**Kind** Rule

**Status** active

**Who** The maintainer moved the Linux reader from both callers and later added macOS, each committed with an AI coding agent as co-author. Who requested macOS support is unknown.

**When** 2026-11-01

**What** `start_time` returns clock ticks since boot from field 22 of `/proc/<pid>/stat` on Linux, read as bytes and counted after the last `)`, and microseconds since the epoch from `proc_pidinfo` on macOS. It returns `None` on other platforms or once the process is gone.

**Why** Both callers told a live process from a later one handed the same pid this way and each kept its own copy. The command name in the stat line is cut at 15 bytes and may split a UTF-8 character or contain spaces and parentheses.

**Where** `src/proc.rs#start_time` `src/proc.rs#stat_start_time` `Cargo.toml#libc`

**Tests** `src/proc.rs#a_start_time_is_the_twenty_second_stat_field`, `src/proc.rs#this_process_has_a_start_time` and `src/proc.rs#a_start_time_on_macos_is_microseconds_since_the_epoch`, which runs on the macOS job in `.github/workflows/ci.yml`.

**Evidence** bc924a3 and cddea80 (2026-11-01) add the reader and the byte-level fix. 63a3732 and 599df2d (2026-11-18) add macOS and its test and the macOS-only `libc` dependency.

**Revisit** If a caller needs start times on Windows.
