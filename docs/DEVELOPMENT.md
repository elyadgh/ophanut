# Development guide

## Current requirements

For the existing Rust core: Git and stable Rust/Cargo. Android and Windows toolchains are not required yet because the application projects do not exist.

## Verify the current core

Run from repository root:

    cargo fmt --manifest-path core/Cargo.toml -- --check
    cargo test --manifest-path core/Cargo.toml --locked
    cargo clippy --manifest-path core/Cargo.toml --locked --all-targets -- -D warnings

The same checks run in GitHub Actions through `.github/workflows/core-ci.yml`. A check is complete only when its actual run is green; adding a workflow is not evidence that the code passed.

## Branch and pull request workflow

- Keep main as the stable integration branch.
- Use focused feature branches, e.g. feat/profile-schema or fix/session-cleanup.
- Keep each PR reviewable.
- Do not force-push or rewrite user commits.
- Every PR must receive a code review and pass all applicable checks before merge.
- The repository owner has authorized the maintainer workflow to merge reviewed, green PRs; do not wait for a separate approval for each routine merge.
- Include summary, design impact, security/privacy impact, test commands/results, limitations, and follow-up work.

## Coding conventions

Rust:
- Run rustfmt.
- Prefer explicit types and errors over panics in production paths.
- Avoid unwrap/expect in runtime code; tests may use them where appropriate.
- Keep domain logic deterministic and free of I/O.
- Use cancellation and timeouts for async operations.
- Never log secrets or raw connection configuration.
- Add unit tests for pure rules and integration tests for lifecycle behavior.

Cross-platform:
- Define capability interfaces before platform-specific behavior.
- Keep OS APIs behind adapters.
- Make cleanup and rollback part of API contracts.
- Derive UI state from application/domain state, not duplicated flags.

## Documentation maintenance

Every implementation PR should update PROJECT_STATUS.md when status changes, ROADMAP.md when tasks change, architecture docs when contracts change, and an ADR for significant cross-cutting decisions.

## Definition of done

A feature is done only when implementation exists (not just a mock), failure/cancellation behavior is defined, tests cover normal and important failure paths, checks pass, secrets are redacted, docs are updated, and the PR is reviewed.
