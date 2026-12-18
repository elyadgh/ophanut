# OPHANUT architecture

Status: proposed foundation. Targets: Windows 10/11 x64 and Android; exact Android API/ABI matrix remains to be set.

## Boundary map
```text
        OPHANUT user experience
          /              \
    Windows UI         Android UI
        |                  |
    Desktop adapter   Android VPN adapter
          \              /
         Platform-neutral domain
                    |
          Networking engine adapter
                    |
           Protocol implementations
```
This describes intended boundaries, not completed functionality. No engine is selected in this milestone.

## Domain layer
Own profile identity and metadata, protocol/transport identifiers, legal connection-state transitions, Smart Connect inputs/results, latency/reachability models, session duration, traffic counters, and update verification outcomes. It must not call OS APIs, filesystem, or network directly.

## Windows adapter
Own desktop lifecycle, process supervision, TUN/network interface integration, transactional routes, firewall/DNS integration where supported, elevation boundary, crash recovery, notifications, and diagnostics. UI must never mutate routes or spawn privileged binaries directly.

## Android adapter
Own Android `VpnService`, consent flow, foreground notification, VPN descriptor lifecycle, native tunnel handoff, per-app routing, background restrictions, process-death recovery, package signing, and install/update handoff. Fix OPHANUT application ID and signing identity before first public release.

## Engine contract
Future engine adapter: validate configuration, start session, report readiness/diagnostics, stop/cancel, and export bounded redacted diagnostics. Engine selection requires a written comparison of platform support, protocols, license obligations, binary provenance, security history, and maintainability.

## Connection lifecycle
`idle → preparing → connecting → verifying → connected`

Failure/cancel paths:
- `preparing|connecting|verifying → stopping → idle`
- `preparing|connecting|verifying → failed`
- `connected → reconnecting → verifying → connected`
- `connected → stopping → idle`

Connected is valid only after a live tunnel and bounded reachability check. Process launch or interface creation alone is insufficient.

## Smart Connect
Deterministic and explainable candidate ordering using user priority, recent successful history, fresh latency/reachability, platform capability, and failure backoff. Unsupported candidates are never selected. Tests require timeouts and cancellation. Explicit user-selected mode overrides automatic selection.

## Profiles and subscriptions
Use a versioned profile format. Parsing/validation is separate from connection startup. Subscription refresh requires a user-supplied URL, TLS certificate validation, response size/time limits, redacted logs, last-known-good preservation, and no execution of downloaded content as code.

## Diagnostics and updates
Redact credentials, keys, tokens, and full URLs. Make sensitive diagnostics opt-in. Use OPHANUT-owned release metadata, signed manifests, verified digests, Android signature continuity, Windows installer signature verification, and explicit rollback/key rotation. Never embed private signing keys.

## Milestones
1. Independent domain model and repository conventions.
2. Windows and Android UI shells with separate identities.
3. Profile storage/import/export/validation and subscription refresh.
4. Engine selection and first end-to-end connection on one platform.
5. Second platform integration.
6. Smart Connect, diagnostics, statistics, split tunneling.
7. Signed updates, release automation, security review, staged rollout.
