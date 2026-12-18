# DEC-20261218-6fae27 Keep a project icon at the repository root

**Kind** Rule

**Status** active

**Who** The maintainer added icons to the repositories in one pass. The new-repo template later required each new project to have an icon the maintainer approves. Who designed this icon is unknown.

**When** 2026-11-07

**What** The repository keeps a square SVG icon named `icon.svg` at its root.

**Why** The icon identifies the project wherever the maintainer's tools list repositories. The commit has no message body, so any reason specific to this crate is unknown.

**Where** `icon.svg`

**Tests** No automated check covers `icon.svg`.

**Evidence** 18e9152 adds the icon on the chore/project-icons branch, the same branch name and date used across the maintainer's other repositories. The new-repo skill asks for a root SVG icon and its approval.

**Revisit** If the project is renamed or the icon convention changes.
