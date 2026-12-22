# Testing

## Branch checks

Run `mise run check` during development. Run `mise run gate` on committed
changes after fetching the target branch. If `origin/HEAD` is missing or points to the wrong target,
set `BASE_REF` to the remote-tracking ref for the PR target branch. For a PR
that targets `master` on `origin`, run
`BASE_REF=origin/master mise run gate`. Run the default and feature-free suites. Clippy also checks updater without the default TLS provider. Leave Windows and macOS checks to the respective CI hosts. Linux CI enforces at least 88% Rust line coverage across the workspace. Raise the floor toward 98% as coverage improves.

The gate fails if the branch has no commits beyond the comparison base.
It also fails if the branch exceeds a file limit in
[reviewers.json](../../.repo/reviewers.json). See
[DEC-20261222-e3379f](../decisions/DEC-20261222-e3379f-reviewer-file-limits.md).
On a fork, fetch the upstream target and set `BASE_REF` to that ref.
For a full scan without a branch diff, use `mise run audit`.

PRs check mapped contracts and compare security findings with the merge base.
If mapped files change after a `Brain-unchanged` explanation, review the page
again. Update it or record a fresh explanation for the final changes.

Repository checks run the proposed workflow, [scanner](../../.repo/security.py)
and [Semgrep rules](../../.repo/semgrep.yml). Before merging, check CI and
`OCR / baseline` on the same commit. The private reviewer checks the workflow,
[launcher](../../.repo/scan), scanner, documentation validator and rules
against independently approved Git objects and file modes. If the status
is missing, verify the policy independently. For intended changes, review the
shared template and update the private pins before publishing the branch.

`mise run audit` checks the full history for secrets and the current tree for
security issues. It also lists source changes since each mapped page was edited.
Review those candidates against the tests before changing the documentation.

## PR comparison

The read-only evidence job runs on relevant changes, including drafts.
The workload is **500,000 update version comparisons**.
This library has no visual surface.
The driver compares the unique merge base with the PR head. The artifact keeps
the original base and head IDs and records the merge base as `measured_base`.
Each timed sample has 60 seconds before the driver stops its process group.
This Rust workload runs without Node.

Both revisions run with the same driver. After warm-up, eleven alternating
runs per revision give median and p95 elapsed time and peak resident memory.
Use the CI summary and the bot's `ci-comparison` artifact for investigation.
These measurements neither approve changes nor trigger OCR.

## Sources

- [Workflow](../../.github/workflows/evidence.yml), [paired measurements](../../.repo/evidence.py) and [workload](../../.repo/scenario.py)

[Gate](../../mise-tasks/gate), [project tests](../../.repo/test),
[coverage](../../.repo/coverage), [security workflow](../../.github/workflows/baseline.yml),
[documentation checks](../../.repo/brain.py)

[Native jobs](../../.github/workflows/ci.yml)
