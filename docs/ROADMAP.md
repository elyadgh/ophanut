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

## Phase 1 — approved product architecture and engine decision

Status: product architecture choices approved on 2026-12-19. Engine selection remains pending exact-version audit.

- [x] Confirm Android native UI (Kotlin + Compose).
- [x] Confirm compatibility-first engine evaluation strategy.
- [x] Confirm balanced Version 1 priority.
- [x] Record architecture direction in ADR 0003.
- [x] Define target architecture and next task.
- [ ] Confirm supported Windows versions and Android API/ABI matrix.
- [ ] Confirm required protocols and transports from real intended profiles.
- [ ] Complete exact-version Aether Core and Xray source/dependency/license/security/provenance review.
- [ ] Validate Windows and Android lifecycle integration for shortlisted engine versions.
- [ ] Compare alternatives only where a mandatory capability or platform gap is evidenced.
- [ ] Record engine recommendation in a separate engine-selection ADR.
- [ ] Define profile compatibility and migration policy.

Exit criteria: engine decision backed by immutable version evidence, license review, platform capability matrix, and documented risks.

## Phase 2 — shared contracts and first vertical slice

- [ ] Define typed engine and platform ports in Rust.
- [ ] Define versioned profile/capability schema.
- [ ] Prototype Rust/Kotlin bridge (JNI vs UniFFI) and measure complexity, size, and overhead.
- [ ] Prototype one platform's engine start/readiness/stop/cancel lifecycle.
- [ ] Verify route/DNS transaction and rollback under failure.
- [ ] Add lifecycle, cancellation, and cleanup tests.

Exit criteria: a repeatable vertical slice proves a real tunnel and deterministic cleanup on one platform. No UI may claim Connected before readiness and reachability verification.

## Phase 3 — balanced client shells and profile workflows

Android:
- [ ] Native Kotlin/Compose app shell, OPHANUT-owned application ID.
- [ ] VpnService consent, foreground notification, lifecycle, and stop behavior.
- [ ] Lifecycle-aware state collection and accessible connection dashboard.

Windows:
- [ ] Tauri v2 shell with small TypeScript frontend and OPHANUT-owned bundle identity.
- [ ] Typed command/event boundary and narrow privilege/elevation path.
- [ ] TUN/route/DNS adapter and deterministic rollback.

Shared:
- [ ] Profile creation, import/export, validation, secure persistence, and migration.
- [ ] Basic settings, redacted diagnostics, connection state, and traffic counters.
- [ ] Android/Windows build and packaging pipelines.

Exit criteria: both clients build; supported profiles can be managed; the first verified connection path works without leaks or stale routes.

## Phase 4 — second platform parity and reliability

- [ ] Bring the second platform to the same tested engine lifecycle.
- [ ] Cross-platform profile compatibility tests.
- [ ] Reconnect/backoff and failure recovery.
- [ ] Network-change, sleep/resume, DNS, IPv4/IPv6, and UDP test matrix.
- [ ] Document platform-specific capability gaps.

Exit criteria: core connection workflow is integration-tested on both platforms with documented differences.

## Phase 5 — advanced user-facing capabilities

- [ ] Smart Connect probes, ranking, timeouts, cancellation, and cache invalidation.
- [ ] Latency/reachability diagnostics and session history.
- [ ] Split tunneling only where platform support and leak tests pass.
- [ ] Capability-driven protocol/transport selection.
- [ ] Persian RTL, English LTR, accessibility, and localization QA.

Exit criteria: each advertised feature has platform-specific integration evidence.

## Phase 6 — performance and release hardening

- [ ] Establish repeatable idle, connected, reconnect, and UI interaction baselines.
- [ ] Profile app/UI, shared core, engine, and OS networking separately.
- [ ] Optimize measured bottlenecks; avoid background polling and unbounded logs.
- [ ] OPHANUT-owned signed update metadata and artifact digest verification.
- [ ] Key rotation, rollback protection, dependency/license inventory, and security review.
- [ ] Reproducible builds, staged beta, rollback plan, and release checklist.

Exit criteria: signed, verified, reproducible release artifacts; performance results and known limitations published.

## Not approved by default

- Reusing reference-project trademarks or visual assets.
- Shipping unreviewed third-party binaries.
- Bundling multiple engines without a documented capability gap.
- Collecting analytics by default.
- Claiming anonymity, guaranteed censorship circumvention, or perfect security.
