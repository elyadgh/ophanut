# Aethon / AetherGUI source audit

Audit date: 2026-12-18. Repository reviewed: `hamvex/AetherGUI`, branch `main`. Its README identifies client version 2.2.0 and Aether Core 2.3.0.

## Boundary
This is a product and architecture audit, not a source port. No Aethon/AetherGUI source file, asset, icon, package identifier, signing material, or build artifact is copied into OPHANUT.

## Observed Windows architecture
The project uses Tauri v2, a JavaScript frontend, and a Rust backend. The backend handles process supervision, routing lifecycle, configuration, diagnostics, update handling, and Windows network operations. External networking executables and Windows-specific resources are bundled.

**OPHANUT implication:** separate UI from privileged networking operations. Use a narrow typed command boundary. Process launch, route/firewall changes, and cleanup need isolation, auditability, and failure-path tests.

## Observed Android architecture
The client is native Java built around Android `VpnService`. The project separates connection-intent construction, VPN service lifecycle, configuration, core integrity, and update handling. The manifest declares foreground VPN service behavior; Gradle verifies native payload architecture and SHA-256 pins.

**OPHANUT implication:** use an OPHANUT-owned application ID, signing key, permission flow, notification channel, update identity, and storage model. Do not start the VPN service before user consent. Correctly own and clean up the VPN descriptor and native processes.

## Capability requirements identified
- VPN and local proxy modes.
- Protocol and transport selection.
- Smart Connect / scan policy.
- Profile and subscription management.
- Split tunneling / per-app routing.
- Latency and reachability diagnostics.
- Session duration and traffic telemetry.
- Reconnect and stale-session recovery.
- Update checks, artifact verification, and install handoff.
- Persian localization and RTL support.

These are product requirements, not implementation details to copy.

## Reliability and security lessons
1. Verify native payload provenance, architecture, version, and digest before execution.
2. Give each session one lifecycle owner for startup, readiness, cancellation, termination, and cleanup.
3. A spawned process is not proof of a working tunnel; verify real reachability.
4. Make routing transactional and restore previous network state after stop or partial failure.
5. Use OPHANUT-owned update endpoints and signing identity.
6. Request elevated privileges only for operations that need them.
7. Redact credentials, private keys, subscription tokens, and full URLs from logs.

## License and trademark
The inspected AetherGUI repository declares AGPL-3.0. Its trademark policy says Aether names, logos, and confusingly similar identity assets are not granted by the source license and require prior written permission. Its notices identify separate third-party components and licenses, including Aether, Xray, HEV Socks5 Tunnel, and helper assets.

OPHANUT does not reuse Aether/Aethon names, logos, branding, or source files. Any future dependency must receive an individual license/provenance review, with required notices and corresponding-source obligations honored. OPHANUT must not claim ownership of third-party protocols, libraries, or engines.

## Open decisions
- Select networking engine(s) after platform, protocol, license, security, and maintenance evaluation.
- Decide shared Rust domain/core vs separate Android native adapter.
- Version profile format and define migration before persistence.
- Define update signing, key rotation, rollback protection, and channels before distribution.
- Define privacy policy before collecting telemetry.

## Audit limitations
First-pass review of documentation, build configuration, manifests, and selected lifecycle/integrity files. Not a complete line-by-line security audit, dependency vulnerability scan, or runtime verification.
