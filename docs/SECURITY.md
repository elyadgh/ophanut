# Security policy and engineering requirements

## Current security status

OPHANUT is an early-stage project and has not had an independent security audit. It is not a production-ready VPN or privacy product. This document is an engineering target, not proof that controls have been implemented.

## Threat areas

- Malicious or malformed imported profiles/subscriptions.
- Compromised or replaced networking engine binaries.
- Credential and subscription-token leakage.
- Unsafe route, DNS, or firewall changes.
- Privilege escalation or excessive permissions.
- Update-manifest or artifact tampering.
- Stale processes, leaked descriptors, and incomplete cleanup.
- Dependency compromise and license/provenance uncertainty.
- Diagnostics exposing endpoint or network metadata.

## Required controls

1. Validate untrusted configuration with strict size/time/depth limits.
2. Verify engine provenance and cryptographic integrity before execution.
3. Pin dependency versions and review transitive dependencies.
4. Keep signing keys and credentials out of Git and build logs.
5. Use platform key stores for sensitive local material; do not invent cryptography.
6. Redact secrets in logs, crash reports, and support bundles.
7. Apply least privilege and narrow elevation.
8. Make routing changes transactional with rollback.
9. Bound process startup, shutdown, probes, and retries.
10. Verify signed update metadata and artifact hashes before installation.
11. Document data collection and obtain consent before telemetry.
12. Preserve third-party license notices and obligations.

## Dependency intake record

Before adding a library, engine, binary, or SDK, record its upstream, exact version/commit, license, redistribution/source obligations, platform support, provenance/checksum/signature, security history, maintenance, required notices, and update/rollback strategy.

## Vulnerability reporting

Until a dedicated security contact is published, do not put exploit details, credentials, or private user configuration in public issues. Report suspected issues privately to the repository owner through an appropriate private channel.

## Release gate

Do not label a release secure, anonymous, or production-ready without threat review, dependency review, platform testing, and appropriate independent assessment.
