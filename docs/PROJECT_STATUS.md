# OPHANUT — Project status

Last updated: 2026-12-18  
Repository: elyadgh/ophanut  
Foundation branch: feat/independent-foundation  
Foundation PR: #1 (merged)  
Engine evaluation PR: #2 (merged)

## Executive status

**Phase:** 1 — specifications and engine evaluation.  
**Product readiness:** not usable as a VPN client.  
**Build verification:** GitHub Actions Core CI passed on commit `d7bb5bdb6f4e6f671c0cdb162f6f211b1ee11d1e` using stable Rust 1.100.1.

## Implemented in the repository

- Initial ophanut-core Rust crate.
- Domain enums for platform, protocol, transport, and connection state.
- Connection-state transition guard.
- Basic connection-profile validation.
- Latency and traffic-counter data structures.
- Deterministic candidate ordering helper for Smart Connect.
- Unit tests for state transitions, profile validation, and candidate ranking.
- GitHub Actions CI for formatting, Rust unit tests, and Clippy.
- Initial architecture and reference-project audit documents.\n- Preliminary Android/Windows engine comparison in docs/ENGINE_EVALUATION.md (no engine selected).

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
- Android or Windows build pipelines.
- APK, MSI, EXE, or signed release artifact.

## Validation matrix

| Check | State | Notes |
|---|---|---|
| Repository tree reviewed | Done | GitHub source inspected |
| Reference architecture review | Partial | Not a complete security audit |
| Rust unit tests authored | Done | Unit tests are in core/src/lib.rs |
| Rust formatting | Passed | Core CI run #4 on commit `d7bb5bdb6f4e6f671c0cdb162f6f211b1ee11d1e` |
| Rust unit tests executed | Passed | 7 passed; 0 failed in Core CI run #4 |
| Rust Clippy | Passed | `-D warnings`; Core CI run #4 |
| Android build | Not started | Module does not exist |
| Windows build | Not started | Desktop module does not exist |
| Dependency audit | Not started | No engine selected |
| Release signing | Not started | No signing identity configured |

## Immediate next tasks

1. Prepare an evidence-based engine evaluation matrix covering platform/protocol coverage, license, provenance, maintenance, security, and packaging.
2. Confirm the supported Windows versions and Android API/ABI matrix.
3. Record the engine decision in an ADR before integration.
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
