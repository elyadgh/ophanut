# OPHANUT — continuity and handoff notes

Read `AGENTS.md`, `docs/AI_HANDOFF.md`, and this file before changing code. This document preserves durable project intent; verify the live repository because any snapshot can become stale.

## Product identity

- Product: OPHANUT.
- Targets: Android and Windows.
- Goal: advanced, stable, maintainable, independently authored application.
- Repository: `elyadgh/ophanut`.
- This is not a fork or rebrand.
- Do not use Aethon/AetherGUI names, logos, icons, UI assets, package identifiers, signing keys, updater URLs, or copied source files in OPHANUT.

## Owner-approved direction

The owner wants an independent Android + Windows client with:
- Smart Connect.
- Profile and subscription management.
- Latency/reachability diagnostics.
- Split tunneling where supported.
- Protocol/transport selection based on actual capability.
- Independent updater and release infrastructure.
- Original premium UI, traffic statistics, and connection history.
- Persian localization and RTL support.

Distribution preference clarified on 2026-12-18:
- Personal/free use; no commercial sale or monetization planned.
- Copyleft licensing is acceptable in principle.
- Keep current Apache-2.0 license for original core code unless a deliberate ADR changes it.
- Exact dependency licenses, source obligations, notices, provenance, and redistribution conditions must still be audited.
- Do not repeat the commercial/proprietary-vs-open-source question unless the owner changes this preference.

## Reference project reviewed

Public reference: `hamvex/AetherGUI`.

First-pass review covered product documentation, Windows Tauri configuration, Rust project configuration, Android manifest/build configuration, and selected Android connection/integrity lifecycle source. This was an architecture review, not a complete line-by-line source audit, dependency audit, or runtime verification.

## Clean-room and licensing rules

- Do not copy source files or assets from the reference repository.
- Reimplement product behavior from independently written specifications.
- Before adopting a library, engine, or binary, record source, exact version/commit, checksum/signature, supported platforms, license, redistribution conditions, source obligations, provenance, maintenance, and security status.
- The reference repository declares AGPL-3.0 and has separate third-party components and trademark terms. A source license does not automatically grant trademark rights.
- Keep OPHANUT branding, app IDs, signing identity, update endpoints, and release metadata independent.
- Do not claim OPHANUT owns third-party protocols, libraries, or engines.

## Current codebase

- `core/Cargo.toml`: Rust package `ophanut-core`, version 0.1.0, edition 2021, Apache-2.0.
- `core/src/lib.rs`: platform-neutral domain enums, connection state guard, profile validation, latency/traffic structs, candidate ranking, and seven original unit tests.
- `core/src/smart_router.rs`: IPv4/IPv6 CIDR matching and deterministic Direct/Proxy/Block policy rules.
- `core/src/ip_dataset.rs`: versioned source-attributed CIDR dataset parser, canonicalization, duplicate/overlap reporting, validation limits, and refresh orchestration ports (PR #9).
- `updater/`: concrete pinned HTTPS IPdeny adapter, SHA-256 provider, and immutable versioned filesystem snapshot store with read-back verification and recovery (PR #11).
- `.github/workflows/core-ci.yml`: stable Rust fmt/test/Clippy workflow.
- No Android or Windows application project and no networking engine integration exist.

## Verified CI snapshot

Main SHA before the AI continuity documentation PR: `6dd3a097cea1c4654afc59f406c1442ddd6331e7`.
GitHub Actions run `50341696167` completed successfully:
- formatting check passed;
- 7 Rust unit tests passed;
- Clippy passed with warnings denied.

This validates only the Rust core. It does not validate a VPN tunnel or either platform application.

## GitHub workflow

- Main is the stable integration branch.
- Start every task by checking latest main SHA, open PRs, and CI.
- Use focused feature branches and PRs; never force-push or rewrite commits.
- The owner requested each addition be reviewed and merged rather than accumulating.
- Routine merge is authorized after review and all applicable checks pass. Never merge failing or unreviewed work.
- Update handoff, status, roadmap, and ADRs in the same PR as relevant.
- Verify post-merge state and CI.

## Next concrete action

Follow `docs/NEXT_TASK.md`: complete exact-version engine audits, validate required protocol/transport needs, then write a separate engine-selection ADR. No engine is selected yet. Do not start full platform app work or claim a VPN works.
