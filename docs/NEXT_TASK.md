# Next task — compatibility-first engine audit

This file is the actionable queue for the next AI/developer session. Update it when the task changes; do not leave stale completed steps unchecked.

## Objective

Turn the owner's approved **compatible** engine strategy into an evidence-backed engine recommendation for OPHANUT Android + Windows. Audit Aether Core and Xray first because they are the closest relevant compatibility path to the Aethon behavior being studied. This is an evaluation priority, not an engine selection.

A new owner requirement must be included in the audit: OPHANUT should support an ordered upstream/first-hop → final VLESS egress chain, stable website-visible egress when the final server has a static public IP, and fail-closed leak protection.

## Owner decisions already settled

- Android UI: native Kotlin + Jetpack Compose.
- Windows UI: Tauri v2 + small TypeScript frontend.
- Engine strategy: compatibility-first; evaluate Aether Core and Xray first.
- Version 1 priority: balanced.
- Required feature: ordered first-hop tunnel/proxy → final VLESS egress mode.
- Required safety property: no silent direct-network fallback for chain-enabled sessions; DNS and IPv6 must be explicitly handled.
- Personal/free use; no commercial sale or monetization planned.
- Copyleft is acceptable in principle, but exact license obligations remain mandatory.
- Existing Apache-2.0 license for original OPHANUT core code remains unchanged unless a reviewed ADR deliberately changes it.
- Product remains independent; no copying another client application's source, UI, assets, or identity.

## Work sequence

1. **Refresh repository state**
   - Fetch latest main SHA, open PRs, and main CI.
   - Read AGENTS.md, AI_HANDOFF.md, PROJECT_STATUS.md, ROADMAP.md, and relevant ADRs.
2. **Resolve product capability requirements**
   - Inventory required protocols/transports from actual intended server/profile use cases.
   - Define the initial chain topology and threat model: what first hop is used, what the final VLESS server sees, and what failures must fail closed.
   - Build a capability matrix by platform, engine, protocol, transport, security mode, upstream chaining, DNS, IPv6, and kill-switch enforcement.
   - Do not infer that every enum in core is a supported feature.
3. **Deep audit Aether Core**
   - Identify the exact Aether Core release/commit used by the audited Aethon release; verify this from immutable upstream evidence.
   - Record exact tag and commit SHA.
   - Inspect license files and source headers, transitive dependencies, native libraries, build scripts, notices, redistribution/source obligations, and any restrictions relevant to redistribution.
   - Inspect Android API/ABI, gomobile/JNI or other bridge requirements, VpnService/TUN descriptor ownership, readiness, cancellation, cleanup, supported protocol combinations, upstream-socket routing, and chain composition.
   - Inspect Windows process model, TUN/driver strategy, route/DNS behavior, elevation, crash recovery, supported protocol combinations, and whether the final VLESS connection can be forced through the first hop.
   - Review upstream security advisories, release provenance, maintenance activity, signatures/hashes, and build reproducibility.
4. **Deep audit Xray-core**
   - Repeat the same exact-version source, license, dependency, security, provenance, maintenance, Android lifecycle, and Windows TUN/route/DNS review.
   - Verify VLESS outbound chaining, upstream socket routing, DNS strategy, IPv4/IPv6 behavior, and whether Android/Windows integration can enforce the intended topology without loops or bypass.
   - Explicitly compare required protocol/transport/security combinations against Aether Core.
5. **Use alternatives only to resolve evidenced gaps**
   - Keep sing-box as the first comparator if Aether Core/Xray fail a mandatory capability or platform gate.
   - Keep Mihomo conditional until its license discrepancy is resolved from exact tagged source and dependency inventory.
   - Treat WireGuard as a possible dedicated adapter, not a replacement for a multi-protocol engine.
   - Do not turn the compatibility-first choice into a multi-engine bundle by default.
6. **Write decision**
   - Compare candidates against required protocols, ordered chaining, upstream socket routing, Android and Windows lifecycle, fail-closed enforcement, DNS/IPv6, reliability, security, maintenance, packaging, resource use, and compliance.
   - Record recommendation, rejected alternatives, risks, and evidence in a separate engine-selection ADR.
   - Select the smallest engine set that satisfies mandatory requirements.
   - No engine source or binary is integrated before this decision.
7. **Prototype**
   - Use a separate, minimal adapter/prototype branch.
   - Prove first-hop → final VLESS connectivity and verify the final public egress IP.
   - Prove start/readiness/stop/cancel/failure cleanup and route/firewall rollback.
   - Test first-hop loss, VLESS loss, DNS failure, IPv4/IPv6, UDP, network change, sleep/resume, repeated connect/disconnect, crash, and direct-path leak behavior.
   - Do not expose Connected before full-chain and reachability verification.

## Acceptance criteria

- Exact upstream versions and immutable SHAs are recorded.
- License/dependency obligations are understood and compatible with the owner's preference.
- Android and Windows support claims are backed by source/docs or prototype evidence.
- Required profile/protocol combinations and chain topology are explicit.
- The final VLESS session is proven to traverse the configured first hop.
- No direct application traffic or DNS/IPv6 leaks occur in the tested fail-closed scenarios.
- External egress verification matches the configured final server; static-IP status is not assumed from VLESS.
- Engine-selection ADR exists and explains the chosen minimum engine set.
- No copied client UI/assets/branding or unpinned binaries.
- Relevant checks pass; docs/status/roadmap/handoff are updated.
- PR is reviewed before merge.

## Explicitly out of scope for this task

- Claiming a working VPN or zero-leak guarantee exists.
- Building full Android/Windows UI before engine and platform boundaries are proven.
- Bundling multiple engines without a documented capability gap.
- Adding analytics or collecting user data by default.
- Choosing an engine solely because it has the most protocol names.
