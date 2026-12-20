---
name: release
description: Publish an authorized Selvedge library tag and verify the mirrored release.
---

Use a clean Worktrunk release branch based on the latest `origin/master`. Reconcile Unreleased with the public API and verify the
caller fixtures. Bump Cargo.toml and Cargo.lock together with the dated
changelog, in a commit whose body carries `Decision: DEC-20261219-92cf40`
([the release bump record](../../../brain/decisions/DEC-20261219-92cf40-release-bump-files.md),
which a file that starts carrying the version joins). Run the gate and check
the platform jobs. Use babysit-pr to push the release branch to origin and open a ready PR
on the GitHub mirror. Wait for CI, hosted OCR and required approvals.
Integrate under AGENTS.md and verify the resulting master on both hosts.
Check the integrated version and changelog before tagging that exact SHA.
Push only the matching annotated vX.Y.Z tag to origin. Verify the
mirrored tag, manifest check and GitHub release. Never move a published tag.
Report which consumers still need to update their dependency pins.
