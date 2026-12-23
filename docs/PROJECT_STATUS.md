# OPHANUT — Project status

Last updated: 2026-12-23  
Repository: elyadgh/ophanut  
Smart Router squash merge: `049f75f85f25d003301718dea12555b443a301d7` (PR #6)  
CIDR dataset foundation squash merge: `7d260e932277371dc0f75f91fc1ecf3504b8ceeb` (PR #7)  
Refresh orchestration squash merge: `66773dfdc3afbab5b6c98ba3033edca94a767482` (PR #9)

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
- Forty-nine Rust unit tests in main (including 11 Smart Router policy tests and 30 CIDR dataset tests).
- GitHub Actions CI for formatting, Rust unit tests, and Clippy.
- Architecture, development, security, release, and reference-audit documentation.
- Preliminary Android/Windows engine comparison in `docs/ENGINE_EVALUATION.md`.
- AI continuation documentation and repository-level AI contributor instructions.

## Implemented in main — CIDR dataset foundation

- `core/src/ip_dataset.rs`: versioned v1 envelope parser, metadata validation, IPv4/IPv6 canonicalization, deduplication, overlap reporting, input-size/prefix-count limits, and an atomic-store interface.
- `docs/data-sources/README.md`: IPdeny source URLs, source limitations, redistribution requirements, fair-use limits, and refresh contract.
- `docs/data-sources/IPdeny-Copyrights.txt`: preserved upstream notice for future redistribution of IPdeny zone data.
- PR #7 merged via squash commit `7d260e932277371dc0f75f91fc1ecf3504b8ceeb`; post-merge CI run `50498844276` passed formatting, all 33 Rust tests, and Clippy with warnings denied.
- The parser and orchestration remain platform-neutral; concrete adapters are now merged in `updater/` via PR #11. No full source dataset is bundled, and scheduled refresh remains pending.

## Implemented in main — refresh orchestration

- Adds injected `DatasetSource`, `Sha256Provider`, and `DatasetStore` boundaries plus `refresh_ipdeny_dataset`.
- Orchestrates IPv4/IPv6 fetch, HTTP status/content-type/size checks, exact final-URL enforcement, UTF-8 and address-family validation, digest generation, dataset parsing, overlap rejection, and atomic-store handoff.
- Adds failure-path tests for redirects, bad responses, oversized files, invalid UTF-8, wrong address family, overlaps, fetch failures, invalid digest output, and store failures. PR #9 merged via `66773df`; post-merge CI run `50500734469` passed formatting, all 49 Rust tests, and Clippy with warnings denied.
- The orchestration layer is paired with concrete adapters in `updater/`: pinned HTTPS fetch, streaming cap, redirect rejection, SHA-256, immutable versioned filesystem snapshots, inter-process locking, and read-back verification. PR #11 is merged via `be1a5a167e146e9017680a6ed77468c238f380f4`; post-merge CI run `50521298001` passed. No scheduler, live-data validation, OS routing, or VPN is implemented.

## Implemented in main — concrete updater adapters

- `updater/` keeps concrete network and filesystem dependencies outside `ophanut-core`.
- `HttpIpdenySource` pins the two exact IPdeny URLs, disables redirects, applies 10-second connect / 30-second total timeouts, caps response bytes while streaming, and enforces at least 500 ms between completed downloads.
- `RealSha256` uses RustCrypto SHA-256 over the canonical source payload.
- `FileDatasetStore` uses immutable versioned snapshots, an inter-process lock, digest/parser read-back verification, monotonic version checks, and retention of previous snapshots. `refresh_once` serializes full refresh attempts across processes sharing the store directory.
- Recovery falls back to the previous valid snapshot if the newest is corrupt; if all snapshots are corrupt, loading returns an error. Directory fsync is best-effort on Unix and is not portable through the standard library on Windows.
- Tests cover a SHA-256 known vector, bounded reads, URL allowlisting, immutable publication, monotonic versions, idempotency, corrupt-latest fallback, CLI argument parsing, and concurrent snapshot writers.
- PR #11 merged via `be1a5a167e146e9017680a6ed77468c238f380f4`; PR #13 adds Linux/Windows CI coverage; PR #14 adds the one-shot updater CLI; PR #15 adds help and argument-validation tests. PR #16 adds a concurrent-writer regression test.
- Latest PR #15 CI run `50549458840` passed formatting, core/updater tests, and Clippy on both Windows and Ubuntu. After PR #16, expected CI coverage is 49 core tests and 14 updater tests; this count is subject to the PR #16 CI result. No updater-driven full-source validation has been performed.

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
| Rust unit tests authored | Done | `core/src/lib.rs` and `core/src/ip_dataset.rs` |
| Rust formatting | Passed | PR #6, PR #7 `50498844276`, PR #9 `50500734469`, PR #11 `50521298001` |
| Rust unit tests executed | Passed | Core: 49; updater: 9; main after PR #11 in run `50521298001` |
| Rust Clippy | Passed | Core and updater in PR #11 post-merge run `50521298001`; warnings denied |
| Android build | Not started | Android module does not exist |
| Windows build | Not started | Desktop module does not exist |
| Engine/dependency audit | Partial | Preliminary comparison only; exact-version audit pending |
| Release signing | Not started | No signing identity configured |

## Immediate next tasks

1. Run a controlled full-source validation against both IPdeny zone files and record counts, duplicates, canonicalization changes, and overlaps.
2. Validate persistence and crash-recovery behavior on Android target filesystems; Windows CI now exercises the updater test suite, but does not replace target-filesystem durability testing.
3. Finish A2 only after full-source and storage acceptance checks pass.
4. Resume exact-version source, license, dependency, provenance, security, and platform-lifecycle audits for sing-box and Xray-core; resolve Mihomo's license discrepancy before considering it.

Detailed next action: [docs/NEXT_TASK.md](NEXT_TASK.md). AI session handoff: [docs/AI_HANDOFF.md](AI_HANDOFF.md).

## Status update rules

- Update this file in the same PR whenever implementation status changes.
- Move roadmap tasks only when acceptance criteria are met.
- Distinguish authored, locally tested, CI-tested, and released functionality.
- Record major architecture decisions in docs/decisions.
- Never claim a binary exists unless it was actually built and is available.
