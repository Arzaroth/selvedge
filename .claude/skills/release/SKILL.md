---
name: release
description: Publish an authorized Selvedge library tag and verify the mirrored release.
---

On current master, reconcile Unreleased with the public API and verify the
caller fixtures. Bump Cargo.toml and Cargo.lock together with the dated
changelog. Run the gate and check the platform jobs. For an authorized release,
push the release commit and matching annotated vX.Y.Z tag to origin. Verify the
mirrored tag, manifest check and GitHub release. Never move a published tag.
Report which consumers still need to update their dependency pins.
