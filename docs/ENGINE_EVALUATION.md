# Networking engine evaluation — preliminary

Last reviewed: 2026-12-18  
Scope: Android + Windows client integration  
Decision: **No engine selected.** This document is a first-pass technical and licensing comparison, not a legal opinion, security audit, or proof of runtime compatibility.

## Decision constraints

OPHANUT must remain an independently authored product. An external engine may be integrated only behind an OPHANUT-owned adapter. Do not copy another client application's UI, assets, branding, package IDs, signing identity, update endpoints, or release process.

The repository's current root license is Apache-2.0. The final distribution model of OPHANUT has not yet been confirmed. Engine selection is blocked until the owner confirms whether the app must remain permissively licensed, may use copyleft licensing, or is intended to be proprietary.

## Candidate comparison

| Candidate | Protocol coverage observed in official docs | Android integration | Windows integration | License signal | First-pass assessment |
|---|---|---|---|---|---|
| sing-box | VLESS, VMess, Shadowsocks, Trojan, WireGuard, Hysteria/Hysteria2, TUIC and additional outbounds | Official Android client uses Android VpnService for unprivileged TUN; Android 5.0+ documented | Official desktop client supports Windows 10 2004+ x64/arm64 and TUN | GPL-3.0-or-later; upstream license also contains a name/association restriction | Strongest documented cross-platform feature coverage and official client maturity; potentially incompatible with a permissive/proprietary product strategy without a carefully reviewed distribution architecture and compliance plan |
| Xray-core | VLESS, VMess, Shadowsocks, Trojan, WireGuard, Hysteria and MASQUE are listed in current protocol docs | Official TUN notes describe passing Android VpnService file descriptor and gomobile binding | TUN support documented through Wintun; Windows routing and WFP leak-blocking options are documented | MPL-2.0 in the upstream LICENSE | Strong candidate if VLESS/VMess/Reality-style ecosystem coverage is the priority; current documented protocol list does not establish TUIC or Hysteria2 support |
| Mihomo | Official docs describe VLESS, VMess, Shadowsocks, Trojan, Hysteria2, TUIC and WireGuard | Android-targeted release binaries exist; app-level VpnService lifecycle and embedding contract need a dedicated prototype | Official TUN configuration includes Windows behavior | Conflicting evidence: repository LICENSE file says MIT, while pkg.go.dev currently labels the module GPL-3.0 | Technically broad, but license provenance must be resolved from the exact tag, source tree, and dependency inventory before it can be considered |
| WireGuard components | WireGuard protocol only; not a general VLESS/VMess/Trojan proxy engine | Official Android client/repository exists | Official Windows client uses WireGuardNT | WireGuard Windows repository is MIT; the wider WireGuard project has component-specific licenses, including GPLv2 kernel components | Suitable as a dedicated WireGuard adapter, not as the only engine for the desired multi-protocol client |

## Evidence links

### sing-box
- [Official outbound protocol list](https://sing-box.sagernet.org/en/docs/configuration/outbound/)
- [Official Android client requirements](https://sing-box.sagernet.org/en/docs/clients/android/)
- [Android TUN/VpnService feature matrix](https://sing-box.sagernet.org/en/docs/clients/android/features/)
- [Official desktop client requirements](https://sing-box.sagernet.org/en/docs/clients/desktop/)
- [TUN configuration and platform notes](https://sing-box.sagernet.org/en/docs/configuration/inbound/tun/)
- [Upstream LICENSE](https://github.com/SagerNet/sing-box/blob/testing/LICENSE)
- [Current changelog](https://sing-box.sagernet.org/en/docs/changelog/)

### Xray-core
- [Outbound protocol list](https://xtls.github.io/en/config/outbounds/)
- [Transport and security compatibility](https://xtls.github.io/en/config/transport.html)
- [TUN implementation — Android VpnService/gomobile](https://github.com/XTLS/Xray-core/blob/main/proxy/tun/README.md)
- [Upstream LICENSE](https://github.com/XTLS/Xray-core/blob/main/LICENSE)
- [Releases](https://github.com/XTLS/Xray-core/releases)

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

## Important engineering observations

1. **Protocol coverage is not the same as app integration.** A core that speaks a protocol still needs a stable lifecycle API, TUN handoff, process supervision, cancellation, readiness reporting, routing/DNS management, and crash cleanup.
2. **Android and Windows must be evaluated separately.** Android uses the system VpnService consent and descriptor lifecycle. Windows needs a TUN driver/interface strategy, route transaction/rollback, DNS handling, and leak prevention.
3. **A command-line executable is not automatically a safe integration.** If a subprocess is used, OPHANUT needs pinned artifacts, signature/hash verification, a narrow IPC/control API, bounded startup/shutdown, and process ownership.
4. **A protocol checkbox must not imply full compatibility.** Each protocol/transport/security combination needs fixture-based parsing tests and interop tests against supported server versions.
5. **License review must cover the exact release tag and transitive components.** A repository-level license label is not enough; inspect source headers, embedded components, native libraries, build scripts, redistribution terms, and notices.
6. **No third-party engine is to be copied into the repository yet.** First create a minimal isolated proof of concept and record the exact upstream commit/tag, artifact hashes, build flags, and license inventory.

## Proposed scoring gates

A candidate cannot be selected until it passes all mandatory gates:

- Android TUN integration can start, report readiness, stop, and recover from cancellation without descriptor/process leaks.
- Windows TUN integration can establish and remove routes transactionally, including failure rollback.
- Supported protocol and transport combinations match the product's agreed requirements.
- License and redistribution obligations are compatible with the confirmed OPHANUT distribution model.
- Upstream provenance, pinned release artifacts, hashes/signatures, maintenance activity, and security advisories are reviewed.
- A small prototype passes DNS, IPv4/IPv6, UDP, network-change, sleep/resume, and disconnect leak tests on both platforms.

## Owner's distribution preference (confirmed 2026-12-18)

The owner intends personal/free use, has no plan to sell or monetize OPHANUT, and accepts copyleft licensing in principle. Commercial/proprietary distribution is no longer a blocker for engine evaluation. This does not waive license obligations. The current Apache-2.0 license for original OPHANUT core code remains unchanged unless deliberately revised in a reviewed ADR.

## Remaining gates before engine selection

- Audit exact release tags/commits, source headers, transitive dependencies, native components, notices, redistribution and source obligations.
- Confirm actual required protocol/transport combinations from intended profiles rather than inferring them from enum names.
- Verify Android API/ABI, VpnService/TUN descriptor lifecycle, Windows TUN/route/DNS handling, readiness, cancellation, cleanup, packaging, and supported OS versions.
- Review upstream maintenance, security advisories, provenance, and artifact signatures/hashes.
- Write a separate engine-selection ADR before integrating or bundling any engine.

No engine is selected or integrated yet. Follow docs/NEXT_TASK.md for the exact sequence.
