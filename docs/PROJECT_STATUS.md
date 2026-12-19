# OPHANUT — Project status

Last updated: 2026-12-19  
Repository: elyadgh/ophanut  
Current documentation branch: `docs/aethon-inspired-architecture`  
Open review: [PR #5](https://github.com/elyadgh/ophanut/pull/5) — draft, not merged  
Base main SHA at PR creation: `9d3f242a476d6af1ff52aa5ea4979f026a065a5b`  
PR head SHA at creation: `d34d97bfedfce2e8d9bcaf32fb4f4b057c0c9a73` (new documentation commits have since been added)

## Executive status

**Phase:** 1 — approved product architecture; engine evaluation still in progress.  
**Product readiness:** not usable as a VPN client.  
**Owner-approved direction:**
- Android UI: native Kotlin + Jetpack Compose.
- Windows UI: Tauri v2 + small TypeScript frontend.
- Engine strategy: compatibility-first; audit Aether Core and Xray first. Neither is selected yet.
- Version 1 priority: balanced — reliable core connectivity and profile workflows, minimal polished UI, and measured resource efficiency before exhaustive feature parity.
- Distribution: personal/free use; copyleft acceptable in principle. Existing Apache-2.0 license for original OPHANUT code remains unchanged.

## Implemented in the repository

- Initial `ophanut-core` Rust crate.
- Domain enums for platform, protocol, transport, and connection state.
- Connection-state transition guard.
- Basic connection-profile validation.
- Latency and traffic-counter data structures.
- Deterministic candidate ordering helper for Smart Connect.
- Seven Rust unit tests.
- GitHub Actions CI for formatting, Rust unit tests, and Clippy.
- Architecture, development, security, release, and reference-audit documentation.
- Preliminary Android/Windows engine comparison.
- Owner-approved architecture direction and compatibility-first next-task sequence documented in ADR 0003 and target architecture (in PR #5).

## Not implemented

- Android application module, manifest, Activity, or VpnService.
- Windows desktop shell, Tauri project, Windows service, TUN integration, or route manager.
- VPN/TUN implementation or packet forwarding.
- Protocol engine selected, downloaded, built, or bundled.
- Profile persistence, encryption-at-rest, import/export, or subscription parser.
- Smart Connect probe scheduler or history store.
- Real latency/reachability test implementation.
- Split tunneling.
- Update client, signed manifest, signing key management, or release channel.
- Telemetry/diagnostics pipeline.
- Android or Windows build pipelines.
- APK, MSI, EXE, or signed release artifact.

## Validation matrix

| Check | State | Evidence |
|---|---|---|
| Rust formatting | Passed on prior main snapshot | Workflow run `50341696167` |
| Rust unit tests | Passed on prior main snapshot | 7 tests in workflow run `50341696167` |
| Rust Clippy | Passed on prior main snapshot | Workflow run `50341696167`, warnings denied |
| Architecture docs | Updated in open PR | PR #5; documentation only |
| Android build | Not started | Android module does not exist |
| Windows build | Not started | Desktop module does not exist |
| Engine/dependency audit | Preliminary only | Exact-version audit pending |
| Engine integration | Not started | No engine selected or bundled |
| Release signing | Not started | No signing identity configured |

The historical CI run validates only the Rust core on the main SHA it tested. It does not validate the current PR head, Android/Windows builds, or a working VPN.

## Immediate next tasks

1. Complete exact-version Aether Core audit, including the exact version used by the audited Aethon release.
2. Complete exact-version Xray-core audit and compare actual required protocol/transport/security combinations.
3. Confirm Windows and Android support matrices and required profile formats.
4. Decide whether one engine is sufficient; add another only for a documented capability gap.
5. Record the engine recommendation in a separate ADR.
6. Prototype a real engine lifecycle on one platform, including readiness, cancellation, route/DNS rollback, and leak tests.
7. Only then build out native Android and Tauri Windows shells around proven interfaces.

Detailed next action: [docs/NEXT_TASK.md](NEXT_TASK.md). Architecture decision: [ADR 0003](decisions/0003-aethon-class-product-architecture.md).

## Status update rules

- Update this file in the same PR whenever implementation status changes.
- Move roadmap tasks only when acceptance criteria are met.
- Distinguish authored, locally tested, CI-tested, and released functionality.
- Record major architectural choices in docs/decisions.
- Never claim a binary exists unless it was actually built and is available.
