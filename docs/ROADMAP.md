# OPHANUT roadmap

Milestones are dependency-ordered. A phase is complete only when its acceptance criteria are met and status is updated in PROJECT_STATUS.md.

## Phase 0 — independent foundation

Status: foundation implemented; Core CI passed on 2026-12-18.

- [x] Independent repository baseline.
- [x] Initial architecture and clean-room reference audit.
- [x] Rust domain types and state transitions.
- [x] Initial unit tests authored.
- [x] CI runs formatting, lint, and tests.
- [x] Rust API and lint output reviewed.

Exit criteria: CI green; core API reviewed; test claims backed by execution.

## Alpha — Smart Router first vertical slice

See [ALPHA_PLAN.md](ALPHA_PLAN.md) for the task breakdown and acceptance gates. A1 policy code is merged to main via PR #6; Core CI run `50484105110` passed formatting, 18 unit tests, and Clippy. A2 parser/source foundation merged via PR #7 (squash commit `7d260e932277371dc0f75f91fc1ecf3504b8ceeb`); post-merge CI run `50498844276` passed formatting, 33 tests, and Clippy. Core refresh orchestration merged via PR #9 (squash commit `66773dfdc3afbab5b6c98ba3033edca94a767482`); post-merge CI run `50500734469` passed formatting, 49 tests, and Clippy. PR #11 added the concrete pinned HTTPS adapter, real SHA-256 provider, and immutable versioned filesystem snapshot store; post-merge CI run `50521298001` passed formatting, 49 core tests, 9 updater tests, and Clippy. Full live-source validation, target-platform storage tests, OS routing, DNS, fail-closed enforcement, and client UI remain outstanding.

## Phase 1 — specifications and engine selection

Status: preliminary comparison drafted. The owner confirmed personal/free use, no commercial sale planned, and copyleft acceptable in principle. Engine selection remains pending exact-version technical, security, provenance, and license-compliance audits.

- [x] Initial candidate shortlist and preliminary comparison documented in docs/ENGINE_EVALUATION.md.

- [ ] Confirm supported Windows versions and Android API/ABI matrix.
- [ ] Confirm required protocols and transports.
- [x] Create preliminary candidate comparison for both platforms.
- [ ] Complete exact-version, source-backed comparison and lifecycle verification.
- [ ] Complete exact-version license/source-obligation, dependency, provenance, security, and maintenance audits (copyleft is acceptable in principle).
- [ ] Decide single-engine or multi-engine adapter strategy.
- [ ] Define profile compatibility and migration policy.
- [ ] Record decision in an ADR.

Exit criteria: written engine decision, license review, and platform capability matrix.

## Phase 2 — native application shells

Windows:
- [ ] Desktop shell and OPHANUT-specific bundle identifier.
- [ ] Typed frontend-to-native command boundary.
- [ ] Settings and structured redacted logging.
- [ ] Narrow privilege/elevation boundary.
- [ ] Build and packaging pipeline.

Android:
- [ ] Native application shell and OPHANUT-owned application ID.
- [ ] VPN consent and service lifecycle skeleton.
- [ ] Foreground notification and cleanup behavior.
- [ ] API/ABI compatibility checks and Android CI.
- [ ] Signing key kept outside source control.

Exit criteria: both shells build and launch; neither advertises a VPN connection before engine integration.

## Phase 3 — profiles and configuration

- [ ] Versioned profile schema.
- [ ] Parser/validator with malformed-input and size-limit tests.
- [ ] Local persistence and migration.
- [ ] Safe import/export.
- [ ] Subscription refresh with TLS, timeouts, limits, and last-known-good rollback.
- [ ] Secret redaction.

Exit criteria: profile round-trip and migration tests pass; invalid input rejected safely; secrets not exposed.

## Phase 4 — first end-to-end connection

- [ ] Engine adapter interface.
- [ ] Integrate selected engine on one platform.
- [ ] Verify native payload provenance and integrity.
- [ ] Session start/stop/cancel and readiness signaling.
- [ ] Bounded reachability verification.
- [ ] Transactional route setup and rollback.
- [ ] Startup failure, disconnect, crash recovery, and repeated connect/disconnect tests.

Exit criteria: real tunnel works in controlled tests and cleans up after cancellation/failure.

## Phase 5 — second platform and parity

- [ ] Integrate engine on second platform.
- [ ] Platform-specific routing and permission behavior.
- [ ] Cross-platform profile compatibility tests.
- [ ] Document capability gaps and platform differences.

Exit criteria: core workflows work on both platforms with documented differences.

## Phase 6 — advanced features

- [ ] Smart Connect probes, ranking, timeouts, cancellation.
- [ ] Latency/reachability diagnostics.
- [ ] Reconnect/backoff.
- [ ] Traffic counters and session history.
- [ ] Split tunneling.
- [ ] Capability-driven protocol/transport selector.
- [ ] Persian/RTL and accessibility verification.

Exit criteria: integration-tested features accurately reflect platform support.

## Phase 7 — updates and release hardening

- [ ] OPHANUT-owned release metadata and endpoints.
- [ ] Signed update manifest and artifact digest verification.
- [ ] Key rotation and rollback protection.
- [ ] Android package signature continuity.
- [ ] Windows installer signing and provenance.
- [ ] Privacy policy and diagnostic consent.
- [ ] Dependency/license inventory and security review.
- [ ] Staged beta and rollback plan.

Exit criteria: reproducible, signed, verified, documented, tested release artifacts.

## Not approved by default

- Reusing reference-project trademarks or visual assets.
- Shipping unreviewed third-party binaries.
- Collecting analytics by default.
- Claiming anonymity, guaranteed censorship circumvention, or perfect security.
