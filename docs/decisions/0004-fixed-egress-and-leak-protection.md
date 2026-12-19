# ADR 0004: Fixed egress chaining and fail-closed leak protection

- Status: Accepted product requirement; implementation and platform guarantees pending proof
- Date: 2026-12-19

## Context

The owner requires OPHANUT to support a mode where traffic first traverses a configured upstream tunnel/proxy and then reaches a final VLESS server. The purpose is to make destination websites observe the final server's stable public egress address and to prevent direct-IP fallback/leaks when the connection chain fails.

## Decision

1. Model the connection as one ordered egress chain, not as two independent VPN toggles.
2. The initial target topology is device → OPHANUT VPN/TUN → first-hop upstream tunnel/proxy → final VLESS egress → Internet.
3. The first hop must carry the connection that establishes the final VLESS session. If the device dials VLESS directly, VLESS sees the device's public source IP; the UI must not represent that as a two-hop chain.
4. The final server's public outbound IP is the website-visible egress. VLESS does not itself guarantee that IP is static; static/dedicated addressing is a property of the server/provider/network configuration.
5. Use fail-closed behavior for chain-enabled sessions. A failed or incomplete chain must not silently route application traffic directly.
6. Route DNS through the selected chain, explicitly control IPv4/IPv6, and protect against recursive routing and upstream-socket leaks.
7. Distinguish tunnel readiness, complete chain readiness, and external egress-IP verification as separate states.
8. Implement platform enforcement separately: Android VpnService plus OS lockdown/always-on where available; Windows route plus firewall enforcement and crash recovery. Never claim equivalent guarantees without tests.
9. Keep the feature capability-gated by the selected engine/platform adapter. Compatibility-first engine evaluation must include chain topology, upstream socket routing, DNS, IPv6, and fail-closed support.

## Acceptance criteria

- The final VLESS connection is demonstrably established through the configured first hop.
- Websites observe the final server's expected public egress IP during verification.
- No app traffic bypasses the chain when either hop fails, the device changes networks, or the engine crashes.
- DNS and IPv6 cannot silently escape through the physical interface.
- Route/firewall changes are installed before traffic is admitted and restored safely on teardown.
- The app accurately reports unverified/static-IP claims and platform limitations.
- Fault-injection tests cover first-hop failure, final-hop failure, DNS failure, IPv6, UDP, network changes, sleep/resume, process crash, and repeated reconnects.

## Consequences

- This adds real complexity to the engine audit and vertical-slice prototype; it is not merely a UI option.
- It can improve consistency of the website-visible IP, but does not guarantee account reputation, eliminate CAPTCHA, prevent all browser fingerprinting, or make the user anonymous.
- A static/dedicated public address may require a server/provider that explicitly offers one.
- The feature should be shown as “Chain + verified egress” only after end-to-end verification; unsupported platform/engine combinations must disable it or clearly mark it unavailable.

## Alternatives rejected

- **Direct VLESS connection described as chained:** rejected because it does not hide the client's source IP from the VLESS server and is not a two-hop path.
- **Automatic direct fallback after failure:** rejected because it defeats the leak-protection requirement.
- **Assume VLESS means static IP:** rejected because address stability is determined by the final server's network/provider.
- **Claim zero leaks without platform tests:** rejected as technically indefensible.
