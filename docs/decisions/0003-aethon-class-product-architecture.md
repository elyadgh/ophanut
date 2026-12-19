# ADR 0003: Aethon-class behavior with independent architecture

- Status: Proposed — owner review required
- Date: 2026-12-19

## Context

The owner clarified that OPHANUT should work like Aethon, while having a cleaner and more minimal interface and, most importantly, better resource efficiency. A documentation-level audit of Aethon v2.2.0 shows a client orchestrating Aether Core, Xray routing, platform VPN APIs, configuration, session lifecycle, Smart Connect, split tunneling, diagnostics, and verified updates.

The existing OPHANUT architecture is a preliminary generic cross-platform design. It does not yet fully express this product-level parity goal.

## Decision proposal

1. Define product parity in terms of user-visible behaviors and verified platform capabilities, not copied implementation.
2. Keep the existing shared Rust core as the domain/application source of truth.
3. Use a small Tauri v2 desktop frontend for Windows and a native Kotlin/Compose Android UI.
4. Keep Windows networking operations in a Rust platform adapter and Android VPN lifecycle in Android VpnService, connected to the shared core through a narrow typed bridge.
5. Keep networking engines behind replaceable adapters. Aether Core and Xray are candidates to audit, not selected dependencies.
6. Implement one owned session lifecycle with readiness verification, cancellation, deterministic cleanup, and route rollback.
7. Make Smart Connect bounded, cancellable, cache-aware, and explicit about fallback.
8. Treat performance as a measured release criterion, separating UI/app cost from engine and OS networking cost.
9. Preserve independent code, UI, assets, identity, signing, update infrastructure, and release process.

## Consequences

- The Windows and Android interfaces can be optimized for their native platforms without duplicating domain policy.
- Android avoids carrying a WebView solely for UI reuse.
- Engine selection remains open until exact-version license, provenance, security, protocol, and platform audits are complete.
- The initial implementation is more deliberate than a single shared UI, but platform lifecycle behavior is clearer.
- Numeric performance budgets must be established from repeatable baselines rather than guesses.

## Alternatives considered

- One web UI on both platforms: rejected as the default because it adds a browser runtime to Android and weakens native lifecycle integration.
- Separate independent business logic per platform: rejected because profile rules, connection states, Smart Connect policy, and error classification would drift.
- Hard-code Aether Core as the only engine now: deferred pending exact-version audit and proof that required behaviors are available on both platforms.
- Reimplement VPN protocols inside OPHANUT: rejected as the default due security, maintenance, and performance cost.

## Revisit when

- Engine audits identify a better-supported engine strategy.
- Android FFI prototype shows unacceptable complexity or overhead.
- Benchmarks demonstrate that a different UI/runtime architecture materially improves resource use.
- The owner changes the target platforms or required feature set.
