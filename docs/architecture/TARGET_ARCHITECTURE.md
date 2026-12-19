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
- Additional owner requirement: support an optional chained egress mode in which an upstream/first-hop tunnel or proxy carries traffic to a final VLESS egress server. Websites should see the final server's stable public egress IP, provided that server actually has a static/dedicated IP.
- Additional owner requirement: provide strict leak protection so application traffic cannot silently fall back to the device's direct network path when the chain is incomplete or fails.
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
│   ├── Egress-chain planner and policy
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
- Expose chain mode, selected final egress, and effective egress-IP verification status without claiming an IP is static unless independently verified.

### Application
- Use cases: connect, disconnect, reconnect, import/export profile, refresh subscription, run diagnostics, update check, validate/activate egress chain.
- Validate profile and platform/engine capability before starting.
- Create one session ID and cancellation scope per attempt.
- Enforce deadlines, retry limits, and serialized session ownership.
- Expose structured, redacted errors rather than raw engine output.
- Treat chain activation as a transaction: all required hops and routes must be ready before declaring the session connected.

### Domain
- Pure deterministic rules: profile validation, connection states, protocol capabilities, egress-chain topology, route policy, Smart Connect scoring, fallback policy, and error classification.
- No OS APIs, UI frameworks, filesystem I/O, engine SDKs, or network sockets.
- Treat protocol/transport combinations as capability tuples; enum presence is not proof of implementation.
- Represent a chain explicitly as ordered hops and an exit policy; never infer a chain from two independently enabled profiles.

### Engine ports and adapters

Define a narrow contract:
- validate configuration;
- prepare/start;
- report readiness and structured events;
- stop/cancel;
- collect bounded diagnostics;
- report exact version, provenance, and capabilities;
- expose whether the adapter can route its upstream connection through a specified prior hop.

The selected engine may be a native library on Android or a child process on Windows. The abstraction must not force both platforms into the same process model. Pin exact versions and verify artifact integrity before execution.

### Platform adapters
- Windows: TUN lifecycle, route/DNS snapshot and rollback, process supervision, narrow elevation, crash recovery, firewall/kill-switch policy where supported.
- Android: VPN consent, VpnService lifecycle, foreground notification, file-descriptor ownership, per-app routing, network callbacks, service restart behavior, and lockdown/always-on integration where the OS permits.
- Platform adapters own OS resources; the shared core owns product policy and session intent.
- Platform-specific guarantees must be described honestly; an app-level kill switch is not equivalent to an OS-enforced lockdown if the user or OS disables it.

### Infrastructure
- Versioned profile persistence and migrations.
- Platform secure storage.
- Subscription fetching with TLS validation, size/time limits, safe redirects, and last-known-good retention.
- Update metadata/artifact verification and platform-native installation handoff.

## 5. Fixed egress and proxy chaining

### Intended topology

The owner-requested mode is an ordered path, not two unrelated active connections:

```text
Device applications
  → OPHANUT system VPN / TUN
  → first-hop tunnel or proxy (when configured)
  → final VLESS egress server
  → public Internet
```

The first hop must carry the connection that establishes the VLESS session to the final server. If the device connects directly to the VLESS server, that VLESS server sees the device's public source IP; merely labelling the configuration as a chain does not create a first hop.

The final VLESS server's outbound public address is what destination websites normally observe. A stable website-visible IP requires a stable public egress address on the final server (static/dedicated IP or equivalent provider guarantee). VLESS itself does not allocate or guarantee a static IP.

### Functional requirements

- Support an explicit ordered chain profile with one or more supported upstream hops and a designated final egress.
- V1 target: first-hop tunnel/proxy → final VLESS egress, subject to engine/platform compatibility audit. Keep the topology extensible, but do not promise arbitrary N-hop chaining until tested.
- Make the final egress server—not the first hop—the selected identity for the website-facing IP.
- Validate hop order, protocol/transport compatibility, DNS behavior, and routing before activation.
- Prevent recursive routing: the engine's own upstream socket must be bound/routed through the intended previous hop or excluded from the TUN to avoid loops.
- Preserve original-destination/application traffic inside the chain; do not let app traffic bypass to the physical interface.
- Show the configured final endpoint and last verified egress IP, with timestamp and verification state. A previous IP observation is not proof that the address remains static.

### Fail-closed leak protection

- Default to fail-closed behavior for a chain-enabled session: if any required hop, route, DNS path, or tunnel readiness check fails, do not silently fall back to direct Internet.
- Install the platform's protective routing/firewall policy before exposing application traffic to the tunnel; remove it only after safe teardown or explicit user action.
- On disconnect, engine crash, network switch, sleep/resume, timeout, or partial chain failure, block or contain traffic until route state is known safe.
- Route DNS through the selected chain; prevent resolver fallback to the physical network. Test system DNS, app-specific DNS behavior, and encrypted DNS separately.
- Handle IPv4 and IPv6 explicitly. If IPv6 cannot be carried safely by the active chain, block IPv6 for the protected session rather than allowing direct IPv6 egress.
- Protect engine bootstrap traffic with an explicit, minimal exception: only the connection needed to reach the first hop may use the physical interface. The final VLESS upstream socket must follow the configured chain. Never create broad process-wide bypasses.
- On Android, use VpnService routing and OS lockdown/always-on support where available and user-enabled; document platform/version limits.
- On Windows, use an OS firewall/route enforcement design with rollback and crash-recovery tests; route-table manipulation alone is not an adequate leak-protection guarantee.
- Treat browser WebRTC, user-installed proxies, apps excluded by per-app rules, and traffic outside the VPN's OS coverage as separate threat surfaces; document and test them rather than claiming universal anonymity.

### Verification and acceptance tests

A chain is not Connected until:
1. The first hop is ready (if configured).
2. The final VLESS session is established through the intended first hop.
3. The system TUN/VPN and required routes are ready.
4. DNS and bounded reachability checks succeed through the final egress.
5. An external egress-IP check confirms the expected final server address.
6. No direct-path fallback is active and the session has not been cancelled.

Required fault-injection tests include:
- first-hop unreachable;
- final VLESS server unreachable or authentication failure;
- first hop drops while VLESS is active;
- VLESS drops while device remains online;
- DNS timeout or resolver fallback attempt;
- IPv6-only/dual-stack network and UDP failure;
- Wi-Fi/mobile/Ethernet transition;
- sleep/resume and process crash;
- repeated connect/disconnect and app restart;
- verify no application traffic escapes directly during each failure.

The product must distinguish “tunnel connected”, “chain connected”, and “egress IP verified”. Do not collapse them into one optimistic status.

## 6. Connection lifecycle

```text
Idle
  → Validating
  → PreparingPlatform
  → InstallingLeakProtection
  → StartingFirstHop (when configured)
  → StartingFinalEgress
  → WaitingForTunnel
  → VerifyingDNSAndReachability
  → VerifyingEgressIP
  → Connected
  → Stopping
  → Cleanup/Rollback
  → Idle

Any active state → Failed → KeepTrafficBlocked → Cleanup/Rollback → Idle or RecoveryRequired
Connected → Reconnecting (bounded, fail-closed) → Verification
```

Connected is allowed only after:
1. Every required engine start succeeded in the intended order.
2. Platform tunnel/interface is ready.
3. DNS and a bounded reachability probe through the intended route succeed.
4. The expected final egress is verified when egress verification is enabled.
5. The session has not been cancelled or superseded.

Stop is idempotent. A new session cannot start until the previous session reaches a safe terminal state. Late callbacks from old sessions must be ignored. If rollback fails, report RecoveryRequired rather than claiming success. During a chain failure, do not silently switch to direct egress.

## 7. Smart Connect

Smart Connect is a later Version 1 milestone after a stable manual connection path exists.

- Build candidates from the selected profile and platform/engine capability matrix.
- Reject unsupported or invalid candidates before probing.
- Use bounded concurrency (initial proposal: at most 3 probes concurrently; tune from measurements).
- Apply per-probe deadlines, global scan deadline, cancellation, and backoff.
- Cache results with expiry and invalidate relevant entries on network change.
- Score candidates using measured latency, success/failure history, and configured user preference; keep scoring deterministic and testable.
- Start only the winner by default. Do not launch multiple full VPN engines just to compare them.
- Make fallback explicit in UI and diagnostics, including actual topology selected.
- In chain mode, score complete end-to-end paths and never select a candidate that violates the configured final-egress or fail-closed policy.

## 8. Capability model

Each platform/engine combination must publish capabilities such as:
- supported protocols and transports;
- VPN tunnel vs local proxy;
- split tunneling mode;
- per-app routing;
- IPv4/IPv6 behavior;
- UDP support;
- DNS strategy;
- reconnect support;
- ordered upstream chaining and upstream-socket routing;
- kill-switch/firewall enforcement level;
- diagnostics available.

UI controls derive from this matrix. A protocol name in an enum is not proof of working support.

## 9. UI direction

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

## 10. Proposed repository layout

```text
core/
  src/
    domain/
    application/
    ports/
    smart_connect/
    diagnostics/
    profile/
    egress_chain/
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
  platform/
  storage/
  subscriptions/
  updates/
docs/
  architecture/
  decisions/
```

This is a target layout, not a request to move existing files immediately. Introduce folders incrementally when real implementations are ready.

## 11. Balanced delivery sequence

1. Lock product capability matrix, chain topology, threat model, and platform support baseline.
2. Complete exact-version compatibility, license, security, provenance, and lifecycle audits for Aether Core and Xray; explicitly audit upstream-socket chaining, DNS, IPv6, and fail-closed support.
3. Define typed engine/platform ports, ordered egress-chain model, route policy, and profile compatibility rules in Rust.
4. Prototype the narrow Rust/Kotlin bridge and one end-to-end chained engine lifecycle on one platform.
5. Prove fail-closed route/firewall behavior under hop failure before presenting the chain as protected.
6. Build the first native Android and Tauri Windows shells around the proven contracts; stage platform work according to available test hardware.
7. Add robust profile persistence/import and subscription handling.
8. Bring the second platform to the same verified connection baseline.
9. Add Smart Connect, diagnostics/history, reconnect, and split tunneling in capability-gated increments.
10. Complete update security, performance profiling, accessibility/localization, and real-device/OS release validation.

## 12. Non-goals

- Copying Aethon/AetherGUI source, UI, assets, brand, or release artifacts.
- Claiming every protocol is supported before an integration test exists.
- Running multiple engines continuously in the background.
- Building a backend/server account system unless a concrete product requirement appears.
- Collecting analytics by default.
- Shipping an engine before exact-version review and a working lifecycle prototype.
- Claiming a static IP solely because a profile uses VLESS.
- Claiming zero leaks or anonymity without defined threat model and platform-specific evidence.
