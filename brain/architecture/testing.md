# Testing

## Branch checks

Run `mise run check` during development. Run `mise run gate` on committed
changes after fetching the target branch. Set `BASE_REF` for a non-default
target. Run the default and feature-free suites. Clippy also checks updater without the default TLS provider. Leave Windows and macOS checks to the respective CI hosts. Linux CI enforces at least 88% Rust line coverage across the workspace. Raise the floor toward 98% as coverage improves.

PRs check mapped contracts and compare security findings with the merge base.
`mise run audit` checks the full history for secrets and the current tree for
security issues. It also lists source changes since each mapped page was edited.
Review those candidates against the tests before changing the documentation.

## Sources

[Gate](../../mise-tasks/gate), [project tests](../../.repo/test),
[coverage](../../.repo/coverage), [security workflow](../../.github/workflows/baseline.yml),
[documentation checks](../../.repo/brain.py)

[Native jobs](../../.github/workflows/ci.yml)
