# Contributing to CalCol

Thank you for helping improve **CalCol**.

## Branching Workflow

1. Create a topic branch from `main-preview` (for example `feat/matrix-solver` or `fix/rounding-edge-case`).
2. Keep pull requests focused and include unit tests in `src/engine/` for any math or conversion logic changes.
3. Target `main-preview` for feature/fix PRs. Verified staging builds are promoted from `main-preview` to `main` and tagged as releases.

## Pre-PR Verification Checklist

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
trunk build --release
```
