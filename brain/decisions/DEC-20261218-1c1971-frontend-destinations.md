# DEC-20261218-1c1971 Install frontends only where their desktop looks

**Kind** Rule

**Status** active

**Who** The maintainer committed the destinations and the platform test with an AI coding agent as co-author. Who chose the paths originally is unknown beyond their origin in TailGauge's copy.

**When** 2026-09-16

**What** The Plasma applet goes to `$XDG_DATA_HOME/plasma/plasmoids`, the GNOME extension to `$XDG_DATA_HOME/gnome-shell/extensions` and the Omarchy widget to `$XDG_CONFIG_HOME/omarchy/plugins`, each falling back to the XDG default under `$HOME`. An unknown frontend id, or a platform without those variables, resolves to no destination and reports nothing as installed.

**Why** These are the directories each desktop loads payloads from. Off the desktop there is nowhere for a payload to go, which is what a caller with no desktop frontends expects to see.

**Where** `src/frontend.rs#Frontend.dest_dir` `src/frontend.rs#installed`

**Tests** `src/frontend.rs#every_frontend_resolves_a_destination` on Unix and `src/frontend.rs#a_desktop_payload_has_nowhere_to_go_off_the_desktop` elsewhere.

**Evidence** The destinations are in the first commit e750463. ea849c5 split the test by platform and explains the off-desktop behaviour. PR 4 (16cb010) notes that the Omarchy references are path conventions a plugin has to match, not copied code.

**Revisit** When a desktop moves its payload directory or a new frontend kind is added.
