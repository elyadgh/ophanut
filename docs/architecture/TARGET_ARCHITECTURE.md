# OPHANUT target architecture

Status: proposed — review required before implementation.  
Date: 2026-12-19

## 1. Product objective

Build an independently implemented Windows and Android networking client with Aethon-class user-visible capabilities, a cleaner/minimal interface, and measurable resource efficiency.

The goal is behavioral capability parity where technically and legally feasible, not source-code, UI, branding, or implementation parity.

## 2. Architectural principles

- One domain model and one connection-session contract across platforms.
- Native platform adapters own OS-specific VPN and routing behavior.
- Networking engines are replaceable adapters, not dependencies of the domain model.
- No protocol implementation is written from scratch unless there is a compelling, reviewed reason.
- Every advertised feature maps to a tested capability on that platform.
- A single active session coordinator owns engine processes, tunnel handles, routes, DNS changes, and cancellation.
- Event-driven UI updates; no aggressive polling.
- Security, cleanup, and rollback are part of the feature contract, not later hardening.

## 3. Proposed high-level structure

```text
OPHANUT
├── Windows client
│   ├── Minimal desktop UI (Tauri v2 + small TypeScript frontend)
│   └── Windows platform adapter (Rust)
├── Android client
│   ├── Native UI (Kotlin + Jetpack Compose)
│   └── Android VPN adapter (Kotlin VpnService + JNI boundary)
├── Shared Rust core
│   ├── Domain
│   ├── Application use cases
│   ├── Session coordinator
│   ├── Smart Connect policy
│   ├── Profile and subscription model
│   ├── Diagnostics/event model
│   └── Engine/platform ports
└── Adapters
    ├── Aether-compatible engine adapter (candidate; not selected)
    ├── Xray adapter (candidate)
    ├── Other engine adapters only when justified
    ├── Windows TUN/route/DNS adapter
    ├── Android VpnService adapter
    ├── Secure storage adapters
    └── Update/provenance verifier
```

The existing Rust core remains the shared domain/application foundation. Android should not embed a web UI solely to force visual code sharing; a native Compose UI avoids shipping a second browser runtime and gives Android lifecycle control. Windows can retain Tauri, but its frontend must remain small and communicate through a narrow typed command/event API.

The exact Rust-to-Kotlin boundary (JNI or UniFFI) is a prototype decision. Do not introduce FFI complexity until the shared API is stable.

## 4. Layer responsibilities

### Presentation
- Render domain-derived state; never invent a second connection state.
- Submit user intent through typed commands.
- Subscribe to bounded events for state, progress, and diagnostics.
- Never spawn engines, edit routes, or access VPN descriptors directly.

### Application
- Use cases: connect, disconnect, reconnect, import/export profile, refresh subscription, run diagnostics, update check.
- Validate capability before starting.
- Create one session ID and cancellation scope per attempt.
- Enforce deadlines, retry limits, and serialized session ownership.

### Domain
- Pure deterministic rules: profile validation, connection states, protocol capabilities, Smart Connect scoring, fallback policy, and error classification.
- No OS APIs, UI frameworks, filesystem I/O, engine SDKs, or network sockets.

### Engine ports and adapters
Define a narrow contract such as:
- validate configuration;
- prepare/start;
- report readiness and structured events;
- stop/cancel;
- collect bounded diagnostics;
- report version and capabilities.

The selected engine may be a native library on Android or a child process on Windows. The abstraction must not force both platforms into the same process model.

### Platform adapters
- Windows: TUN lifecycle, route/DNS snapshot and rollback, process supervision, narrow elevation, crash recovery.
- Android: VPN consent, VpnService lifecycle, foreground notification, file-descriptor ownership, per-app routing, network callbacks, and service restart behavior.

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

Smart Connect is an application policy over declared engine/protocol capabilities.

- Build a candidate set from the selected profile and platform capabilities.
- Reject unsupported or invalid candidates before probing.
- Use bounded concurrency (initial proposal: at most 3 probes concurrently; tune from measurements).
- Apply per-probe deadlines, global scan deadline, cancellation, and backoff.
- Cache results with expiry and invalidate relevant entries on network change.
- Score candidates using measured latency, success/failure history, and configured user preference; keep scoring deterministic and testable.
- Start only the winner by default. Do not launch multiple full VPN engines just to compare them.
- Make fallback explicit in UI and diagnostics, including the actual topology selected.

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

## 10. Delivery sequence

1. Confirm required Aethon behaviors and platform support matrix.
2. Audit Aether Core, Xray, and alternatives at exact immutable versions.
3. Define engine and platform port contracts in Rust.
4. Prototype one end-to-end connection on one platform, including cleanup and rollback.
5. Add profile persistence and subscription refresh.
6. Add the second platform.
7. Implement Smart Connect, split tunneling, diagnostics, and updates.
8. Build the final UI and performance tune from measured profiles.
9. Run real device/OS validation and release security review.

## 11. Non-goals

- Copying Aethon/AetherGUI source, UI, assets, brand, or release artifacts.
- Claiming every protocol is supported before an integration test exists.
- Running multiple engines continuously in the background.
- Building a backend/server account system unless a concrete product requirement appears.
- Collecting analytics by default.
