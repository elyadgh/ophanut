# OPHANUT — continuity and handoff notes

Read this file and PROJECT_STATUS.md before changing code. This document preserves project intent and decisions so a future development session can resume accurately.

## Product identity

- Product: OPHANUT.
- Targets: Android and Windows.
- Goal: advanced, premium, stable, maintainable product.
- Repository: elyadgh/ophanut.
- This is an independent repository, not a fork.
- Do not use Aethon/AetherGUI names, logos, icons, UI assets, package identifiers, signing keys, updater URLs, or copied source files in OPHANUT.

## User-approved direction

The user requested a standalone OPHANUT application for Android and Windows, with code reviewed and original implementation pushed to their own GitHub repository through Pull Requests. The user explicitly rejected a Fork and asked for durable architecture/project documentation and a complete README.

Feature direction:
- Smart Connect.
- Profile and subscription management.
- Latency/speed diagnostics.
- Split tunneling.
- Protocol/transport selection.
- Independent updater.
- Premium original UI.
- Traffic statistics and connection history.

These are goals. Always consult PROJECT_STATUS.md for actual implementation state.

## Reference project reviewed

Public reference: hamvex/AetherGUI.

First-pass review covered product documentation, Windows Tauri configuration, Rust project configuration, Android manifest/build configuration, and selected Android connection/integrity lifecycle source. The reference uses a Windows Tauri/Rust/frontend client and a native Java Android client built around Android VpnService.

This was an architecture review, not a complete line-by-line source audit, dependency audit, or runtime verification. Never claim every source file has been reviewed.

## Clean-room and licensing rules

- Do not copy source files or assets from the reference repository.
- Reimplement product behavior from independently written specifications.
- Before adopting a library, engine, or binary, record source, exact version, checksum/signature, supported platforms, license, redistribution conditions, source obligations, provenance, and maintenance/security status.
- The reference repository declares AGPL-3.0 and has separate third-party components and trademark terms. A source license does not automatically grant trademark rights.
- Keep OPHANUT branding, app IDs, signing identity, update endpoints, and release metadata independent.
- Do not claim OPHANUT owns third-party protocols, libraries, or engines.

## Current codebase

The current implementation is intentionally small:
- core/Cargo.toml
- core/src/lib.rs
- .github/workflows/core-ci.yml

The foundation and Core CI are merged to main. No engine or platform app has been selected or integrated.

The Rust crate contains domain types, a state-transition guard, profile validation, and a simple candidate comparator with unit tests. It does not open sockets, create a VPN, modify routes, persist data, or call platform APIs.

## GitHub workflow

Foundation PR #1 and engine-evaluation PR #2 are merged to main. Before starting new work, inspect the latest main head, open PRs, and CI state. Continue in a new feature branch for separate work; never force-push or rewrite user commits. Inspect the current branch head and PR state before pushing. Continue in a new feature branch for separate work, or update the existing PR branch only when the change belongs to the same foundation scope. Never force-push or rewrite user commits.

## Required procedure for future sessions

1. Read README, PROJECT_CONTEXT, PROJECT_STATUS, ROADMAP, and relevant architecture/ADR docs.
2. Inspect current repository tree and branch/PR state; this handoff may be stale.
3. Confirm target branch before pushing.
4. Make small, reviewable commits on a feature branch.
5. Add tests with behavior changes.
6. Run available formatting, lint, unit, and build checks. Report exactly what ran and what did not.
7. Update status, roadmap, and ADRs where appropriate.
8. Open/update a PR with summary, risks, validation, and remaining work.
9. The user has authorized routine merges after review and all applicable CI checks pass. Never merge a failing, incomplete, or unreviewed PR.
10. Do not claim an artifact exists unless it was actually built.

## Next concrete action

Core CI is established and passing. The preliminary engine comparison is merged. The next required product decision is whether OPHANUT is permissive open source, copyleft open source, or proprietary; then complete exact-version license/provenance review and isolated TUN lifecycle prototypes before recording an engine ADR.
