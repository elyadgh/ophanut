# Networking engine evaluation — preliminary

Last reviewed: 2026-12-19  
Scope: Android + Windows client integration  
Decision: **No engine selected.** The owner approved a compatibility-first evaluation strategy: audit Aether Core and Xray first. This document remains a preliminary comparison, not a legal opinion, security audit, or proof of runtime compatibility.

## Decision constraints

OPHANUT must remain an independently authored product. An external engine may be integrated only behind an OPHANUT-owned adapter. Do not copy another client application's UI, assets, branding, package IDs, signing identity, update endpoints, or release process.

The owner intends personal/free use and accepts copyleft in principle. This removes a preference-level objection to copyleft but does not waive license conditions, source obligations, notices, naming restrictions, or redistribution requirements. The existing Apache-2.0 license for original OPHANUT code remains unchanged unless a reviewed ADR deliberately changes it.

## Evaluation order

1. **Aether Core:** first compatibility candidate because it is the engine family explicitly identified in the Aethon reference audit. Verify the exact version and immutable source used by the audited Aethon release before evaluating.
2. **Xray-core:** second priority and likely comparator/possible complementary adapter. Evaluate exact versions, platform lifecycle, protocol/security combinations, and whether a second engine is actually needed.
3. **Alternatives:** sing-box is the first fallback comparator if a mandatory protocol or platform requirement is not met. Mihomo remains conditional until its license discrepancy is resolved from exact tagged source and dependency inventory. WireGuard may be a dedicated protocol adapter, not a replacement for a multi-protocol engine.

“Compatible” means prioritizing interoperability with the Aethon-adjacent engine ecosystem and intended profiles. It does **not** mean automatically bundling Aether Core and Xray together, copying Aethon internals, or accepting unverified compatibility claims. Prefer the smallest engine set that satisfies the explicit requirements.

## Candidate comparison — first-pass signals only

| Candidate | Preliminary capability signal | Android integration signal | Windows integration signal | License signal requiring exact review | Current role |
|---|---|---|---|---|---|
| Aether Core | Identified by the Aethon audit as a core component; exact protocol matrix still needs source-backed verification | Exact VpnService/TUN bridge and lifecycle must be inspected | Exact TUN/process/route integration must be inspected | Audit exact tag, all source headers, transitive components, notices, and redistribution/source terms | First compatibility audit target; not selected |
| Xray-core | Current docs list VLESS, VMess, Shadowsocks, Trojan, WireGuard, Hysteria and MASQUE; verify exact release | TUN notes describe Android VpnService descriptor handoff and gomobile binding | TUN support documented through Wintun; route and DNS behavior require prototype | MPL-2.0 signal; audit exact tag and dependencies | Second audit target; not selected |
| sing-box | Broad documented protocols including VLESS, VMess, Shadowsocks, Trojan, WireGuard, Hysteria/Hysteria2, TUIC | Official Android VpnService client and TUN feature matrix | Official Windows desktop/TUN support documented | GPL-3.0-or-later plus upstream naming/association condition needs exact review | Fallback comparator only if a requirement gap is evidenced |
| Mihomo | Broad protocol feature set in public docs | Android-targeted artifacts exist; embedding and VpnService lifecycle need proof | TUN configuration documented | Conflicting MIT vs GPL-3.0 metadata; resolve from exact tag and dependency tree | Conditional alternative |
| WireGuard components | WireGuard only; not a general proxy engine | Official Android integration exists | Official Windows implementation exists | Component-specific licenses; review exact selected components | Optional dedicated adapter if required |

The table is a shortlist, not a support guarantee. Protocol names in upstream documentation do not establish end-to-end compatibility for a specific profile, transport, security mode, or platform.

## Evidence links

### Aether Core / Aethon reference
- [Aethon public repository](https://github.com/hamvex/AetherGUI)
- [Aethon releases](https://github.com/hamvex/AetherGUI/releases)

The exact Aether Core source/tag and dependency manifest corresponding to Aethon v2.2.0 must be resolved from immutable release metadata before claims are made about the engine's exact license, protocol support, or Android/Windows integration.

### Xray-core
- [Outbound protocol list](https://xtls.github.io/en/config/outbounds/)
- [Transport and security compatibility](https://xtls.github.io/en/config/transport.html)
- [TUN implementation — Android VpnService/gomobile](https://github.com/XTLS/Xray-core/blob/main/proxy/tun/README.md)
- [Upstream LICENSE](https://github.com/XTLS/Xray-core/blob/main/LICENSE)
- [Releases](https://github.com/XTLS/Xray-core/releases)

### sing-box
- [Official outbound protocol list](https://sing-box.sagernet.org/en/docs/configuration/outbound/)
- [Official Android client requirements](https://sing-box.sagernet.org/en/docs/clients/android/)
- [Android TUN/VpnService feature matrix](https://sing-box.sagernet.org/en/docs/clients/android/features/)
- [Official desktop client requirements](https://sing-box.sagernet.org/en/docs/clients/desktop/)
- [TUN configuration and platform notes](https://sing-box.sagernet.org/en/docs/configuration/inbound/tun/)
- [Upstream LICENSE](https://github.com/SagerNet/sing-box/blob/testing/LICENSE)

### Mihomo
- [Proxy protocol documentation](https://wiki.metacubex.one/en/config/proxies/)
- [TUN configuration](https://wiki.metacubex.one/en/config/inbound/tun/)
- [Upstream LICENSE file](https://github.com/MetaCubeX/mihomo/blob/main/LICENSE)
- [Go module metadata](https://pkg.go.dev/github.com/metacubex/mihomo)
- [Releases and Android-targeted artifacts](https://github.com/MetaCubeX/mihomo/releases)

### WireGuard
- [Official project and supported repositories](https://www.wireguard.com/repositories/)
- [Official Windows client README and license](https://github.com/WireGuard/wireguard-windows)
- [Official installation/support matrix](https://www.wireguard.com/install/)

## Mandatory audit and prototype gates

A candidate cannot be selected until it passes all relevant gates:

- Resolve exact immutable release tags/commits and the engine version actually used by the reference client.
- Inspect source headers, top-level and transitive licenses, native libraries, build scripts, notices, redistribution/source obligations, and any naming restrictions.
- Review provenance, reproducible build information, artifact hashes/signatures, upstream maintenance, and security advisories.
- Confirm the actual required profile formats and protocol/transport/security combinations from intended use cases.
- Android: prove VpnService consent, TUN descriptor ownership, start/readiness/stop/cancel, foreground-service lifecycle, network changes, and no descriptor/process leaks.
- Windows: prove TUN driver/interface availability, route/DNS transaction and rollback, privilege boundaries, process supervision, sleep/resume, and crash cleanup.
- Run interop tests for DNS, IPv4/IPv6, UDP, reconnect, network change, and repeated connect/disconnect.
- Record resource baselines and compare app/core/engine costs separately.

## Remaining gates before engine selection

- Complete the Aether Core exact-version audit.
- Complete the Xray exact-version audit.
- Confirm required protocol/transport combinations from intended profiles.
- Build the Android and Windows capability matrix.
- Decide whether one engine meets the requirements or a second adapter is justified by an evidenced gap.
- Write a separate engine-selection ADR before integrating or bundling any engine.

No engine is selected, downloaded, built, bundled, or integrated yet. Follow docs/NEXT_TASK.md for the exact sequence.
