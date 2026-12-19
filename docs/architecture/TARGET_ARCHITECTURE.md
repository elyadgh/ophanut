# OPHANUT target architecture

Status: owner-approved direction; detailed engine choice remains gated by audit.  
Date: 2026-12-19

## 1. Product objective

Build an independently implemented Windows and Android networking client with Aethon-class user-visible capabilities, a cleaner/minimal interface, and better measured resource efficiency.

The goal is behavior-level capability parity where technically and legally feasible, not source-code, UI, branding, or implementation parity.

## 2. Owner-approved architecture decisions

- Android UI: native Kotlin + Jetpack Compose.
- Windows UI: Tauri v2 + a small TypeScript frontend.
- Shared domain/application policy: existing Rust core, expanded behind stable typed APIs.
- Engine strategy: compatibility-first evaluation of Aether Core and Xray. Neither engine is selected yet; do not assume both will ship.
- Version 1 priority: balanced — reliable core connectivity and profile workflows, polished minimal UI, and measured resource efficiency before exhaustive feature parity.
- JNI versus UniFFI remains an implementation spike decision, not an assumed commitment.

## 3. Proposed high-level structure

```text
OPHANUT
├── Windows client
│   ├── Minimal desktop UI (Tauri v2 + small TypeScript frontend)
│   └── Windows platform adapter (Rust)
├── Android client
│   ├── Native UI (Kotlin + Jetpack Compose)
│   ├── Android VPN service (Kotlin VpnService)
│   └── Narrow typed bridge to shared Rust core
├── Shared Rust core
│   ├── Domain and capability model
│   ├── Application use cases
│   ├── Session coordinator
│   ├── Profile and subscription model
│   ├── Smart Connect policy
│   ├── Diagnostics/event model
│   └── Engine/platform ports
└── Adapters
    ├── Aether Core compatibility adapter (candidate; not selected)
    ├── Xray adapter (candidate; not selected)
    ├── Windows TUN/route/DNS adapter
    ├── Android VpnService/TUN adapter
    ├── Secure storage adapters
    └── Update/provenance verifier
```

The existing Rust core remains the shared domain/application foundation. Android should not embed a web UI solely to force visual code sharing. Windows can retain Tauri, but its frontend must remain small and communicate through a narrow typed command/event API.

The engine strategy is compatibility-first, not multi-engine-by-default. Select the smallest engine set that passes the agreed capability, platform, security, provenance, and license gates. A second engine is justified only by a documented requirement gap.

## 4. Layer responsibilities

### Presentation
- Render domain-derived state; never invent a second connection state.
- Submit user intent through typed commands.
- Subscribe to bounded events for state, progress, and diagnostics.
- Never spawn engines, edit routes, or access VPN descriptors directly.
- Keep primary connection action, profile, and connection status immediately accessible.
- Support Persian RTL and English LTR from the initial component system.

### Application
- Use cases: connect, disconnect, reconnect, import/export profile, refresh subscription, run diagnostics, update check.
- Validate profile and platform/engine capability before starting.
- Create one session ID and cancellation scope per attempt.
- Enforce deadlines, retry limits, and serialized session ownership.
- Expose structured, redacted errors rather than raw engine output.

### Domain
- Pure deterministic rules: profile validation, connection states, protocol capabilities, Smart Connect scoring, fallback policy, and error classification.
- No OS APIs, UI frameworks, filesystem I/O, engine SDKs, or network sockets.
- Treat protocol/transport combinations as capability tuples; enum presence is not proof of implementation.

### Engine ports and adapters

Define a narrow contract:
- validate configuration;
- prepare/start;
- report readiness and structured events;
- stop/cancel;
- collect bounded diagnostics;
- report exact version, provenance, and capabilities.

The selected engine may be a native library on Android or a child process on Windows. The abstraction must not force both platforms into the same process model. Pin exact versions and verify artifact integrity before execution.

### Platform adapters
- Windows: TUN lifecycle, route/DNS snapshot and rollback, process supervision, narrow elevation, crash recovery.
- Android: VPN consent, VpnService lifecycle, foreground notification, file-descriptor ownership, per-app routing, network callbacks, and service restart behavior.
- Platform adapters own OS resources; the shared core owns product policy and session intent.

### Infrastructure
- Versioned profile persistence and migrations.
- Platform secure storage.
- Subscription fetching with TLS validation, size/time limits, safe redirects, and last-known-good retention.
- Update metadata/artifact verification and platform-native installation handoff.

## 5. Connection lifecycle

```text
Idle
  → Validating
  → PreparingPlatform
  → StartingEngine
  → WaitingForTunnel
  → VerifyingReachability
  → Connected
  → Stopping
  → Idle

Any active state → Failed → Cleanup/Rollback → Idle or RecoveryRequired
Connected → Reconnecting (bounded) → VerifyingReachability
```

Connected is allowed only after:
1. Engine start succeeded.
2. Platform tunnel/interface is ready.
3. A bounded reachability probe through the intended route succeeds.
4. The session has not been cancelled or superseded.

Stop is idempotent. A new session cannot start until the previous session reaches a safe terminal state. Late callbacks from old sessions must be ignored. If rollback fails, report RecoveryRequired rather than claiming success.

## 6. Smart Connect

Smart Connect is a later Version 1 milestone after a stable manual connection path exists.

- Build candidates from the selected profile and platform/engine capability matrix.
- Reject unsupported or invalid candidates before probing.
- Use bounded concurrency (initial proposal: at most 3 probes concurrently; tune from measurements).
- Apply per-probe deadlines, global scan deadline, cancellation, and backoff.
- Cache results with expiry and invalidate relevant entries on network change.
- Score candidates using measured latency, success/failure history, and configured user preference; keep scoring deterministic and testable.
- Start only the winner by default. Do not launch multiple full VPN engines just to compare them.
- Make fallback explicit in UI and diagnostics, including actual topology selected.

## 7. Capability model

Each platform/engine combination must publish capabilities such as:
- supported protocols and transports;
- VPN tunnel vs local proxy;
- split tunneling mode;
- per-app routing;
- IPv4/IPv6 behavior;
- UDP support;
- DNS strategy;
- reconnect support;
- diagnostics available.

UI controls derive from this matrix. A protocol name in an enum is not proof of working support.

## 8. UI direction

### Desktop
- Primary screen: one clear connection state, one primary Connect/Disconnect action, selected profile, protocol/Smart Connect, and concise session metrics.
- Secondary navigation: Configurations, Diagnostics, Settings.
- Advanced controls stay in contextual settings, not the main dashboard.
- No decorative animations or continuously running visualizations.

### Android
- Native Compose screen with the same information hierarchy, adapted to mobile.
- Connection state and action remain immediately accessible.
- VPN consent and foreground-service status are explained clearly.
- Respect system back/navigation, battery restrictions, and accessibility.
- Use lifecycle-aware state collection; avoid polling and unnecessary background work.

### Shared design system
- Minimal typography, restrained color, clear state contrast, consistent spacing, accessible touch targets.
- Persian RTL and English LTR are first-class layouts, not post-release patches.
- UI state is derived from one domain state stream.

## 9. Proposed repository layout

```text
core/
  src/
    domain/
    application/
    ports/
    smart_connect/
    diagnostics/
    profile/
windows/
  src/
  src-tauri/
android/
  app/src/main/
    ui/
    vpn/
    bridge/
adapters/
  engines/
  storage/
  subscriptions/
  updates/
docs/
  architecture/
  decisions/
```

This is a target layout, not a request to move existing files immediately. Introduce folders incrementally when real implementations are ready.

## 10. Balanced delivery sequence

1. Lock product capability matrix and platform support baseline.
2. Complete exact-version compatibility, license, security, provenance, and lifecycle audits for Aether Core and Xray; compare alternatives only where needed.
3. Define typed engine/platform ports and profile compatibility rules in Rust.
4. Prototype the narrow Rust/Kotlin bridge and one end-to-end engine lifecycle on one platform.
5. Build the first native Android and Tauri Windows shells around the proven contracts; stage platform work according to available test hardware.
6. Add robust profile persistence/import and subscription handling.
7. Bring the second platform to the same verified connection baseline.
8. Add Smart Connect, diagnostics/history, reconnect, and split tunneling in capability-gated increments.
9. Complete update security, performance profiling, accessibility/localization, and real-device/OS release validation.

## 11. Non-goals

- Copying Aethon/AetherGUI source, UI, assets, brand, or release artifacts.
- Claiming every protocol is supported before an integration test exists.
- Running multiple engines continuously in the background.
- Building a backend/server account system unless a concrete product requirement appears.
- Collecting analytics by default.
- Shipping an engine before exact-version review and a working lifecycle prototype.
