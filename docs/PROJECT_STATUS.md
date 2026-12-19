# OPHANUT — Project status

Last updated: 2026-12-19  
Repository: elyadgh/ophanut  
Current documentation branch: `docs/aethon-inspired-architecture`  
Open review: [PR #5](https://github.com/elyadgh/ophanut/pull/5) — draft, not merged  
Base main SHA at PR creation: `9d3f242a476d6af1ff52aa5ea4979f026a065a5b`  
Current PR head SHA: `94e823dccbd284cc527415acdeca6518e8bf66d5`

## Executive status

**Phase:** 1 — approved product architecture; engine evaluation still in progress.  
**Product readiness:** not usable as a VPN client.

**Owner-approved direction:**
- Android UI: native Kotlin + Jetpack Compose.
- Windows UI: Tauri v2 + small TypeScript frontend.
- Engine strategy: compatibility-first; audit Aether Core and Xray first. Neither is selected yet.
- Version 1 priority: balanced — reliable core connectivity and profile workflows, minimal polished UI, and measured resource efficiency before exhaustive feature parity.
- New required feature: ordered first-hop tunnel/proxy → final VLESS egress, with stable website-visible IP when the final server has a static public address.
- New required safety property: fail-closed leak protection for chain-enabled sessions, including DNS and IPv4/IPv6 handling.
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
- Owner-approved architecture direction documented in ADR 0003.
- Fixed-egress chain and fail-closed leak-protection requirements documented in ADR 0004, target architecture, roadmap, and next-task queue (all in PR #5).

## Not implemented

- Android application module, manifest, Activity, or VpnService.
- Windows desktop shell, Tauri project, Windows service, TUN integration, or route manager.
- VPN/TUN implementation or packet forwarding.
- Protocol engine selected, downloaded, built, or bundled.
- Egress-chain runtime, upstream-socket routing, firewall/kill-switch enforcement, or external egress verification.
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
| Chain/leak-protection integration | Not started | Requirement and test plan documented only |
| Engine integration | Not started | No engine selected or bundled |
| Release signing | Not started | No signing identity configured |

The historical CI run validates only the Rust core on the main SHA it tested. It does not validate the current PR head, Android/Windows builds, or a working VPN.

## Immediate next tasks

1. Complete exact-version Aether Core audit, including the exact version used by the audited Aethon release.
2. Complete exact-version Xray-core audit; include VLESS outbound chaining, upstream-socket routing, DNS, IPv6, and platform-specific fail-closed capabilities.
3. Confirm Windows and Android support matrices, required profile formats, and first-hop topology.
4. Decide whether one engine is sufficient; add another only for a documented capability gap.
5. Record the engine recommendation in a separate ADR.
6. Prototype first-hop → final VLESS on one platform and prove egress identity, fail-closed behavior, route/DNS rollback, and no direct-path leakage under fault injection.
7. Only then build out native Android and Tauri Windows shells around proven interfaces.

Detailed next action: [docs/NEXT_TASK.md](NEXT_TASK.md). Architecture decisions: [ADR 0003](decisions/0003-aethon-class-product-architecture.md) and [ADR 0004](decisions/0004-fixed-egress-and-leak-protection.md).

## Status update rules

- Update this file in the same PR whenever implementation status changes.
- Move roadmap tasks only when acceptance criteria are met.
- Distinguish authored, locally tested, CI-tested, and released functionality.
- Record major architectural choices in docs/decisions.
- Never claim a binary exists unless it was actually built and is available.
