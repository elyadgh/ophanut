# ADR 0003: Aethon-class behavior with independent architecture

- Status: Accepted by project owner
- Date: 2026-12-19
- Owner decisions: Android UI = native; engine strategy = compatible; Version 1 priority = balanced

## Context

The owner wants OPHANUT to deliver the useful user-visible capabilities of Aethon, with a cleaner/minimal interface and better measured resource efficiency, while remaining an independently authored Windows and Android application.

The Aethon v2.2.0 first-pass public audit describes a client coordinating Aether Core, Xray routing, platform VPN APIs, profiles, session lifecycle, Smart Connect, split tunneling, diagnostics, and verified updates. This is a product/architecture audit, not a complete source, dependency, security, or runtime audit.

## Accepted decisions

1. **Product direction:** pursue behavior-level capability parity where technically and legally feasible. Do not copy Aethon/AetherGUI source, UI, assets, brand, identifiers, signing material, updater endpoints, or release artifacts.
2. **Shared foundation:** keep the existing Rust core as the platform-neutral domain/application source of truth.
3. **Windows UI:** use a small Tauri v2 desktop shell with a restrained TypeScript frontend. Windows networking and privileged operations remain in typed Rust platform adapters.
4. **Android UI:** use a native Kotlin + Jetpack Compose application. Android VPN lifecycle belongs to Android VpnService. Do not embed a WebView solely to force UI reuse.
5. **Engine strategy — compatible:** prioritize an exact-version compatibility audit of Aether Core and Xray because they are the closest relevant engine path to the reference behavior. Preserve an OPHANUT-owned engine adapter boundary. This does **not** preselect either engine, require bundling both, or guarantee every Aethon feature/protocol. Compare alternatives where a mandatory requirement, platform limitation, license condition, or security issue makes them necessary.
6. **Version 1 priority — balanced:** deliver a reliable, usable core workflow with a polished minimal UI and disciplined resource use. Do not pursue exhaustive feature parity before a stable connection lifecycle exists. Avoid both a feature-bloated first release and a stripped-down demo that cannot manage real profiles/sessions.
7. **Session ownership:** one coordinator owns each session, cancellation scope, engine process/handle, tunnel, route/DNS changes, readiness checks, and cleanup. Stop is idempotent; rollback failures are surfaced explicitly.
8. **Smart Connect:** bounded, cancellable, cache-aware candidate probing; deterministic scoring; only the selected candidate is fully started by default; fallback topology is visible and logged safely.
9. **Performance:** measure UI, core, engine, and OS networking costs separately on repeatable Windows and Android baselines. Do not invent numeric budgets before baselines exist.
10. **Interop boundary:** keep the Rust-to-Kotlin bridge narrow and typed. Decide JNI versus UniFFI only after a minimal prototype measures lifecycle complexity, binary size, and overhead.
11. **Security/compliance:** pin exact engine versions and dependencies; review source, transitive licenses, notices, provenance, signatures/hashes, security advisories, and redistribution/source obligations before bundling.

## Version 1 scope

### Required for a credible first usable release
- Android native shell and Windows desktop shell.
- Profile creation/import and validation for the explicitly supported formats.
- One selected engine path with a tested Android and Windows lifecycle, or a clearly staged first-platform beta followed by the second platform.
- Connect/disconnect with readiness and bounded reachability verification.
- Deterministic cleanup, cancellation, failure recovery, and route/DNS rollback.
- Basic profile selection, connection state, traffic counters, and redacted diagnostics.
- Persian RTL and English LTR foundations, accessibility, and responsive layouts.
- Reproducible builds and pinned, verified third-party artifacts.

### Follow-up after the stable connection baseline
- Subscription refresh and last-known-good retention.
- Smart Connect and explainable fallback.
- Reconnect/backoff and session history.
- Split tunneling only after platform-specific tests.
- Signed update workflow and staged release hardening.

This is a sequencing decision, not a claim that deferred items are unimportant.

## Consequences

- Native Android UI has clearer lifecycle, notification, permission, and accessibility behavior, at the cost of a separate presentation layer.
- Shared Rust domain/application policy limits cross-platform behavior drift without forcing a shared UI runtime.
- Compatibility-first engine evaluation reduces avoidable divergence from the reference ecosystem, but exact-version compliance and platform proof remain mandatory.
- Version 1 has a deliberate feature boundary; the project must not claim parity for unimplemented capabilities.
- Performance is a measured acceptance criterion, not a subjective claim.

## Alternatives considered

- One web UI on both platforms: rejected as the default because it adds a browser runtime to Android and weakens native lifecycle integration.
- Separate independent business logic per platform: rejected because profile rules, connection states, Smart Connect policy, and error classification would drift.
- Hard-code Aether Core as the only engine now: rejected pending exact-version audit and proof that required behavior is available on both platforms.
- Bundle multiple engines immediately: rejected until a concrete capability gap justifies the extra size, attack surface, maintenance, and test matrix.
- Reimplement VPN protocols inside OPHANUT: rejected as the default due security, maintenance, and performance cost.

## Revisit when

- Exact-version audits show that Aether Core/Xray cannot meet a required platform or protocol need.
- Android FFI prototype shows unacceptable complexity or overhead.
- Benchmarks demonstrate that a different UI/runtime architecture materially improves resource use.
- Real user/profile requirements require a broader Version 1 feature set.
