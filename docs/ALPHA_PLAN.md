# OPHANUT Alpha — Smart Router delivery plan

## Goal

Deliver a testable first alpha of destination-based routing policy: configured Iranian IP ranges can be routed directly while unmatched destinations use a selected proxy profile. The router must also support explicit domain, application, and block rules. This first slice is deterministic policy code, not yet an operating-system router or a usable VPN.

## Alpha scope and work breakdown

### A0 — Scope, branch, and baseline
- [x] Create a focused feature branch from the latest main commit.
- [x] Confirm current main CI is green before changes.
- [x] Keep this work separate from the documentation-only architecture PR.
- [x] Review PR #6 and merge after CI passed.

### A1 — Platform-neutral routing policy
- [x] IPv4 and IPv6 CIDR matching.
- [x] Direct, proxy-profile, and block actions.
- [x] Domain-suffix and application-ID matchers.
- [x] Explicit default action.
- [x] Deterministic priority and tie ordering.
- [x] Validate malformed rules, duplicate IDs, and empty proxy IDs.
- [x] Run fmt, unit tests, and Clippy in CI; fix formatting findings; final run passed (18 tests total, 11 new Smart Router tests).

### A2 — IP range data source
- [x] Define a versioned, source-attributed CIDR dataset format (OPHANUT-CIDR-DATASET v1) with separate IPv4/IPv6 source URLs, country, license, retrieval timestamp, and source digest metadata.
- [x] Select IPdeny IPv4 and IPv6 Iran zone files; document source limitations, terms, redistribution notice, and fair-use limits in docs/data-sources/.
- [x] Preserve IPdeny's required Copyrights.txt notice in the repository for any future redistributed zone data.
- [x] Add strict parser validation, canonicalization, duplicate reporting, bounded overlap reporting, and size/line limits.
- [x] Define the atomic dataset-store boundary; parsing/validation completes before a store is asked to replace its active snapshot.
- [x] Add platform-neutral refresh orchestration using injected source, SHA-256, and store interfaces; validate HTTP metadata, exact URLs, size, UTF-8, expected address family, and overlap policy before storage.
- [x] Implement a concrete HTTPS adapter with timeouts, streaming limits, exact URL pinning, redirect rejection, and conservative request spacing.
- [x] Provide a real SHA-256 implementation and immutable versioned filesystem snapshot storage with read-back integrity checks, inter-process locking, and last-known-good retention.\n- [x] Add an operator CLI for explicit one-shot refresh and status inspection, with help output and strict argument parsing (PR #14 and #15).\n- [x] Add a cross-platform concurrent-writer test proving that racing valid snapshots cannot replace the highest accepted version with an older one (PR #16).
- [ ] Validate the full live IPv4/IPv6 source lists and record actual duplicate/overlap counts.
- [ ] Test storage recovery and durability on Windows and Android target filesystems.
- [ ] Do not hardcode a guessed list of Iranian prefixes.

### A3 — Rule composition and user configuration
- [ ] Define a versioned routing configuration schema.
- [ ] Define precedence between app, domain, CIDR, and default rules.
- [ ] Add import/export and migration tests.
- [ ] Add safe examples: Iran direct + global proxy + explicit exceptions.
- [ ] Keep unknown destinations on the configured safe default; never silently choose Direct.

### A4 — Platform routing adapters
- [ ] Define typed route-policy and capability ports in Rust.
- [ ] Prototype one platform first; choose after platform/engine audit and test-hardware availability.
- [ ] Connect policy decisions to the TUN/engine routing interface.
- [ ] Prove no recursive engine-socket routing or accidental bypass.
- [ ] Add transactional route installation and rollback.

### A5 — DNS, IPv6, and fail-closed
- [ ] Ensure DNS follows the selected route and does not fall back to physical-network resolvers.
- [ ] Tunnel IPv6 safely or block it for protected sessions when unsupported.
- [ ] Define bootstrap exceptions narrowly.
- [ ] Enforce fail-closed behavior for protected traffic when proxy/route setup fails.
- [ ] Fault-inject proxy loss, DNS failure, interface loss, network changes, and process crash.

### A6 — Client controls
- [ ] Add a compact routing-mode selector and status to Android Compose.
- [ ] Add equivalent Windows controls through Tauri's typed command boundary.
- [ ] Show effective route and rule source for diagnostics.
- [ ] Keep app-specific routing hidden unless the platform capability is verified.

### A7 — Alpha acceptance
- [x] CI green on the feature PR (run `50484105110`).
- [ ] Unit and integration tests cover CIDR, rule precedence, DNS, IPv4/IPv6, and fail-closed cases.
- [ ] One platform has a repeatable end-to-end test with a real engine and TUN.
- [ ] A test report records the OS, engine version, route behavior, observed egress, and known limitations.
- [ ] Build an installable artifact only after the above gates pass.

## Initial behavior model

- A matching explicit rule wins according to documented precedence.
- A matching Iranian CIDR may select Direct.
- Other destinations use the configured global Proxy profile by default.
- Block rules are explicit and auditable.
- If no proxy profile is available, a proxy decision is an error/blocked state, not an automatic Direct fallback.
- IP geolocation is not inferred from a domain name. Domain rules are separate explicit rules.
- CDN/shared IPs and stale IP datasets are known classification limitations.

## Safety and honesty gates

- The Rust policy engine does not modify OS routes and cannot itself prevent leaks.
- No real traffic routing, VPN connectivity, or leak protection is claimed until a platform adapter, engine, TUN, DNS handling, and failure tests exist.
- Never claim "zero leaks" or guaranteed Iranian-IP classification.
- Keep source URLs, dataset version, retrieval timestamp, and license/provenance with every IP dataset release.
- Keep secrets and private profile configuration out of source control.

## Current alpha slice

Merged into main via PR #6 (squash commit `049f75f85f25d003301718dea12555b443a301d7`):
- `core/src/smart_router.rs`
- exported as `ophanut_core::smart_router`
- IPv4/IPv6 CIDR matching and policy decisions
- 11 Smart Router unit tests pass in CI

A2 parser/source foundation merged via PR #7 (squash commit `7d260e932277371dc0f75f91fc1ecf3504b8ceeb`); refresh orchestration merged via PR #9 (squash commit `66773dfdc3afbab5b6c98ba3033edca94a767482`); concrete updater adapters merged via PR #11 (squash commit `be1a5a167e146e9017680a6ed77468c238f380f4`). Follow-up hardening: PR #13 adds Linux/Windows CI coverage; PR #14 adds the explicit updater CLI; PR #15 adds help and argument-validation tests; PR #16 adds concurrent snapshot-writer coverage:
- `core/src/ip_dataset.rs`: v1 envelope parser, metadata validation, canonicalization, deduplication, overlap report, atomic-store port, injected source/digest ports, and refresh orchestration.
- `docs/data-sources/README.md`: IPdeny source and update/redistribution contract.
- `docs/data-sources/IPdeny-Copyrights.txt`: required source notice.
- `updater/` contains the pinned HTTPS source adapter, real SHA-256 implementation, and immutable versioned filesystem snapshot store. No live dataset is bundled; scheduled refresh and full-source validation remain outstanding.
- PR #11 post-merge CI run `50521298001` passed formatting, 49 core tests, 9 updater tests, and Clippy for both crates.
- Post-merge Core CI run `50498844276` passed formatting, all 33 Rust tests, and Clippy.
