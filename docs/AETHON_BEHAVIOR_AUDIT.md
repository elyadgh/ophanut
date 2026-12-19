# Aethon behavior audit

Audit date: 2026-12-19  
Reference: `hamvex/AetherGUI` (product name Aethon), public README, release notes, NOTICE, SBOM, and build-history material.  
Purpose: derive product behavior and architectural requirements. This is not a source-code port or a claim that every feature has been independently runtime-verified.

## 1. Product boundary

Aethon is a Windows + Android client, not the networking protocol implementation itself. It coordinates one or more upstream networking components, platform VPN facilities, configuration, session lifecycle, diagnostics, and updates.

The published v2.2.0 release identifies:
- Aether Core v2.3.0 on Windows and Android.
- Xray 26.3.27 as a TUN/SOCKS5 routing component in system-wide VPN mode.
- Platform-specific Windows and Android applications.
- Windows 10/11 x64 and Android 8.0+ (ARMv7, ARM64, x86_64).
- VPN routing and local proxy modes on Windows; Android VPN permission and VpnService lifecycle.

Exact engine topology is platform- and mode-dependent. Do not assume that Windows and Android use identical adapters merely because they share protocol choices.

## 2. User-visible behavior

### Connection
- User chooses VPN mode or local proxy mode where supported.
- User chooses a protocol or Smart Connect.
- Connect begins a managed session; the UI exposes progress, state, and diagnostics.
- Disconnect must stop the active session and restore networking state.
- Windows may need elevation for TUN adapter and protected-route configuration.
- Android must obtain user VPN consent and run through Android's VpnService/foreground-service model.

### Profiles and configuration
- Multiple configurations can be stored and selected.
- Protocol-specific options are exposed only when relevant.
- Scan Mode and transport settings are distinct concepts; historical release notes explicitly mention avoiding confusion between MASQUE transport settings and scan mode.
- The selected topology is remembered where applicable.
- Fallbacks must be explicit and reported. The v2.2.0 release notes describe a single logged Gool topology fallback rather than silently changing the selected route.

### Smart Connect and diagnostics
- Smart Connect is a first-class choice, not a protocol implementation by itself.
- It evaluates eligible candidates and chooses based on bounded probes/scoring.
- Diagnostics include connection tests, live logs, and network recovery.
- Failure classes should distinguish causes such as TLS, timeout, configuration, engine startup, and routing failures.
- Location/endpoint lookup caches use rate-limit backoff and invalidate on network changes.

### Advanced routing
- Split tunneling is supported as a product capability, but platform implementations differ.
- Windows uses a TUN/routing stack and protected routes.
- Android uses VpnService and Android-supported per-app routing controls.
- A local SOCKS5 listener is available in Windows proxy mode (documented default: 127.0.0.1:1819).

### Updates
- Startup, periodic, and manual update checks.
- Optional automatic download.
- Progress reporting and release notes.
- SHA-256 verification before install; Android additionally checks that the downloaded APK certificate matches the installed app.
- Platform-native installation handoff.
- Update source is restricted to the project's official release repository.

## 3. Published engine and supply-chain facts

The release and repository documents identify Aether Core, Xray, Wintun, and helper components. They describe official upstream artifacts, version pins, hashes, and integrity checks before execution. Aethon also documents third-party licenses and attribution.

Important lesson: the app is an orchestrator. It should not reimplement cryptographic protocols or silently trust arbitrary downloaded executables.

## 4. Architectural lessons to adopt

1. Keep UI, product orchestration, domain policy, engine adapters, and OS networking adapters separate.
2. Model connection as an owned session with cancellation, deadlines, readiness verification, and idempotent cleanup.
3. Treat a running process or created interface as insufficient proof of connectivity.
4. Make route/DNS/firewall changes transactional and rollback them after partial failure.
5. Use capability declarations so unsupported platform features are hidden or clearly disabled.
6. Keep Smart Connect bounded, cancellable, cache-aware, and explicit about fallback.
7. Pin engine versions and verify artifact integrity before execution.
8. Bound diagnostics and redact credentials, tokens, private keys, and subscription URLs.
9. Keep update verification separate from update installation.
10. Measure app, engine, and OS adapter resource use separately.

## 5. What not to copy

OPHANUT must not copy Aethon's source files, UI assets, icons, branding, package identifiers, signing material, update endpoints, release artifacts, or proprietary configuration. Reproduce product behavior through independently authored code and documented upstream interfaces. Any reused third-party engine must pass its own exact-version license, provenance, security, and platform review.

## 6. Audit limitations

This is a documentation/release-level behavior audit. It is not a complete line-by-line audit of Aethon, a dynamic packet trace, or an independent test of every protocol/mode. Before claiming parity, OPHANUT must validate each required capability against upstream source and controlled runtime tests.
