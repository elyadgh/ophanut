# OPHANUT — Project status

Last updated: 2026-12-19  
Repository: elyadgh/ophanut  
Smart Router squash merge: `049f75f85f25d003301718dea12555b443a301d7` (PR #6)

## Executive status

**Phase:** 1 — product requirements and networking-engine evaluation.  
**Product readiness:** not usable as a VPN client.  
**Distribution intent:** personal/free use; no commercial sale or monetization planned; copyleft is acceptable in principle. Current Apache-2.0 license for original OPHANUT code remains unchanged.

## Implemented in main — Smart Router policy core

- `core/src/smart_router.rs`, exported as `ophanut_core::smart_router`.
- Supports IPv4/IPv6 CIDR, domain suffix, app ID, Direct/Proxy/Block actions, explicit default policy, deterministic priority, and validation.
- PR #6 merged after CI run `50484105110` passed formatting, all 18 Rust tests (including 11 Smart Router tests), and Clippy.
- This is policy evaluation only; it does not configure OS networking, forward packets, create a VPN, or provide leak protection.

## Implemented in the repository

- Initial `ophanut-core` Rust crate.
- Domain enums for platform, protocol, transport, and connection state.
- Connection-state transition guard.
- Basic connection-profile validation.
- Latency and traffic-counter data structures.
- Deterministic candidate ordering helper for Smart Connect.
- Eighteen Rust unit tests (including 11 Smart Router policy tests).
- GitHub Actions CI for formatting, Rust unit tests, and Clippy.
- Architecture, development, security, release, and reference-audit documentation.
- Preliminary Android/Windows engine comparison in `docs/ENGINE_EVALUATION.md`.
- AI continuation documentation and repository-level AI contributor instructions are being added in this change.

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
| Repository and architecture docs | Done | Current main tree inspected |
| Reference architecture review | Partial | First-pass review only; not a full security audit |
| Rust unit tests authored | Done | `core/src/lib.rs` |
| Rust formatting | Passed | PR #6 workflow run `50484105110` |
| Rust unit tests executed | Passed | PR #6 workflow run `50484105110`; 18 passed |
| Rust Clippy | Passed | PR #6 workflow run `50484105110`; warnings denied |
| Android build | Not started | Android module does not exist |
| Windows build | Not started | Desktop module does not exist |
| Engine/dependency audit | Partial | Preliminary comparison only; exact-version audit pending |
| Release signing | Not started | No signing identity configured |

## Immediate next tasks

1. Inspect latest main, open PRs, and CI before beginning.
2. Complete exact-version source, license, dependency, provenance, security, and platform-lifecycle audits for sing-box and Xray-core; resolve Mihomo's license discrepancy before considering it.
3. Confirm required protocols/transports from actual intended server/profile use cases; do not infer requirements from enum names.
4. Record the engine recommendation and alternatives in a dedicated ADR.
5. Prototype engine lifecycle and TUN integration on one platform before full UI work.
6. Create independent Windows and Android shells after platform boundaries and engine interface are clear.

Detailed next action: [docs/NEXT_TASK.md](NEXT_TASK.md). AI session handoff: [docs/AI_HANDOFF.md](AI_HANDOFF.md).

## Status update rules

- Update this file in the same PR whenever implementation status changes.
- Move roadmap tasks only when acceptance criteria are met.
- Distinguish authored, locally tested, CI-tested, and released functionality.
- Record major architecture decisions in docs/decisions.
- Never claim a binary exists unless it was actually built and is available.
