# Next task — networking engine decision

This file is the actionable queue for the next AI/developer session. Update it when the task changes; do not leave stale completed steps unchecked.

## Objective

Choose an engine strategy for OPHANUT Android + Windows based on verified technical fit and compliance, then record the decision before integration.

## Owner constraints already settled

- Personal/free project; no commercial sale or monetization planned.
- Copyleft is acceptable in principle.
- Existing Apache-2.0 license for OPHANUT's original code remains unchanged unless a reviewed ADR deliberately changes it.
- Product must remain independent; no copying another client application's source, UI, assets, or identity.

## Work sequence

1. **Refresh repository state**
   - Fetch latest main SHA, open PRs, and main CI.
   - Read AGENTS.md and AI_HANDOFF.md.
2. **Resolve product capability requirements**
   - Inventory required protocols and transports from the owner's actual server/profile use cases.
   - Do not infer that every enum in core is a supported feature.
   - Record missing requirements as questions only if they block the engine choice.
3. **Deep audit candidate releases**
   - Start with sing-box and Xray-core.
   - Record exact release tag and immutable commit SHA.
   - Inspect top-level license, source headers, bundled components, dependency tree, native libraries, build scripts, notices, redistribution and source obligations.
   - Inspect supported architectures, Android API/ABI, Windows versions, TUN implementation, route/DNS behavior, process model, cancellation, readiness, cleanup, and update cadence.
   - Review security advisories and release provenance; record hashes/signatures for any artifacts examined.
   - Mihomo remains conditional until its conflicting license metadata is reconciled from exact tagged source.
   - Treat WireGuard as a possible dedicated adapter, not a replacement for a multi-protocol engine.
4. **Write decision**
   - Compare candidates against required protocols, platform lifecycle, reliability, security, maintenance, packaging, and compliance.
   - Record recommendation, rejected alternatives, risks, and verification evidence in a new ADR.
   - No engine source or binary is integrated before this decision.
5. **Prototype**
   - Use a separate, minimal adapter/prototype branch.
   - Prove start/readiness/stop/cancel/failure cleanup and route rollback.
   - Test DNS, IPv4/IPv6, UDP, network change, sleep/resume, and disconnect behavior.
   - Do not expose Connected before reachability verification.

## Acceptance criteria

- Exact upstream versions and immutable SHAs are recorded.
- License/dependency obligations are understood and compatible with the owner's preference.
- Android and Windows support claims are backed by source/docs or prototype evidence.
- Decision ADR exists and explains why the chosen engine is preferred.
- No copied client UI/assets/branding or unpinned binaries.
- Relevant checks pass; docs/status/roadmap/handoff are updated.
- PR is reviewed and merged only when green.

## Explicitly out of scope for this task

- Claiming a working VPN exists.
- Building full Android/Windows UI before the engine/platform boundaries are known.
- Adding analytics or collecting user data by default.
- Choosing an engine solely because it has the most protocol names.
