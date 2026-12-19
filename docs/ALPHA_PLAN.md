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
- [ ] Define a versioned, source-attributed CIDR dataset format.
- [ ] Select authoritative/public source(s) and document update cadence and licensing.
- [ ] Add strict parser validation, duplicate/overlap reporting, size limits, and atomic replacement.
- [ ] Keep last-known-good data if refresh fails.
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
