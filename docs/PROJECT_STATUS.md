# OPHANUT — Project status

Last updated: 2026-12-18  
Repository: elyadgh/ophanut  
Foundation branch: feat/independent-foundation  
Foundation PR: #1 (draft)

## Executive status

**Phase:** 0 — repository and domain foundation.  
**Product readiness:** not usable as a VPN client.  
**Build verification:** Rust tests have been authored but were not executed in a build environment during this work session.

## Implemented in the repository

- Initial ophanut-core Rust crate.
- Domain enums for platform, protocol, transport, and connection state.
- Connection-state transition guard.
- Basic connection-profile validation.
- Latency and traffic-counter data structures.
- Deterministic candidate ordering helper for Smart Connect.
- Unit tests for state transitions, profile validation, and candidate ranking.
- Initial architecture and reference-project audit documents.

## Not implemented

- Android application module, manifest, Activity, or VpnService.
- Windows desktop shell, Tauri project, Windows service, or route manager.
- VPN/TUN implementation or packet forwarding.
- Protocol engine selected, downloaded, built, or bundled.
- Profile persistence, encryption-at-rest, import/export, or subscription parser.
- Smart Connect probe scheduler or history store.
- Latency test implementation.
- Split tunneling.
- Update client, signed manifest, signing key management, or release channel.
- Telemetry/diagnostics pipeline.
- CI workflow or automated platform build.
- APK, MSI, EXE, or signed release artifact.

## Validation matrix

| Check | State | Notes |
|---|---|---|
| Repository tree reviewed | Done | GitHub source inspected |
| Reference architecture review | Partial | Not a complete security audit |
| Rust unit tests authored | Done | Execution still required |
| Rust tests executed | Not verified | Do not report as passing |
| Android build | Not started | Module does not exist |
| Windows build | Not started | Desktop module does not exist |
| Dependency audit | Not started | No engine selected |
| Release signing | Not started | No signing identity configured |

## Immediate next tasks

1. Add GitHub Actions CI for formatting, lint, and Rust tests.
2. Execute tests and fix warnings/failures.
3. Define an engine evaluation matrix covering platforms, protocols, licenses, provenance, maintenance, and security.
4. Create the Windows shell with an OPHANUT-specific application identity.
5. Create the Android shell with an OPHANUT-specific application ID and VPN service boundary.
6. Define a versioned profile schema and parser tests.
7. Implement session coordination and lifecycle integration tests.

## Status update rules

- Update this file in the same PR whenever implementation status changes.
- Move roadmap tasks only when acceptance criteria are met.
- Distinguish authored, locally tested, CI-tested, and released functionality.
- Record major architecture decisions in docs/decisions.
- Never claim a binary exists unless it was actually built and is available.
