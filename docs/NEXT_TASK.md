# Next task — complete Alpha A2: Iranian CIDR data updater

## Objective

Finish the source-to-storage path for the Iranian IPv4 and IPv6 CIDR datasets. The parser/source foundation is merged in PR #7 and the refresh orchestration is merged in PR #9. Concrete adapters are authored in the active feature branch under `updater/`; PR #11 CI run `50520975401` passed formatting, 49 core tests, 9 updater tests, and Clippy for both crates. Merge and live-source/platform durability validation remain.

## Current foundation

- IPdeny IPv4: `https://www.ipdeny.com/ipblocks/data/countries/ir.zone`
- IPdeny IPv6: `https://www.ipdeny.com/ipv6/ipaddresses/blocks/ir.zone`
- Core parser and `DatasetStore` boundary: PR #7, squash `7d260e932277371dc0f75f91fc1ecf3504b8ceeb`.
- Refresh orchestration: PR #9, squash `66773dfdc3afbab5b6c98ba3033edca94a767482`.
- Latest main core CI after PR #9: run `50500734469`, 49 Rust tests, formatting, and Clippy passed.
- Active branch `feat/alpha-a2-concrete-updater-adapters` adds:
  - pinned HTTPS IPdeny fetcher with redirects disabled, connect/total timeouts, streaming byte cap, and 500 ms minimum spacing;
  - RustCrypto SHA-256 implementation;
  - immutable versioned filesystem snapshots with inter-process locking, read-back digest/parser verification, monotonic version checks, and retention of older snapshots;
  - corruption fallback and unit tests.
- No live IPdeny dataset has been fetched or accepted yet. No scheduled updater, Android/Windows app integration, OS routing, or working VPN exists.

## Work sequence

1. Merge PR #11 after final review; its CI run `50520975401` passed formatting, 49 core tests, 9 updater tests, and Clippy for both crates. Review the PR diff for URL pinning, redirect behavior, byte caps, locking, version monotonicity, and snapshot recovery.
2. Validate the full live IPv4 and IPv6 source lists in a controlled run. Respect IPdeny's 0.5–1 second spacing and download limits. Record raw line counts, accepted prefix counts, duplicates, canonicalization changes, and overlap details.
3. Compare the live result with the current accepted dataset (if any). Do not silently accept unexpected overlaps, empty data, or material count regressions.
4. Add Windows and Android persistence integration tests. The current generic filesystem adapter uses same-directory immutable-file rename; directory fsync is best-effort on Unix and not portable through the standard library on Windows. Do not claim power-loss durability parity until tested on target filesystems.
5. Add failure-injection coverage for transport timeout/redirect, oversized response, invalid content type/UTF-8, malformed CIDR, wrong family, unexpected overlaps, disk-full/write failure, corrupted snapshots, and interrupted publication.
6. Only after these acceptance checks, mark A2 complete and move to the exact-version networking-engine audit.

## Storage and digest invariants

- SHA-256 is calculated over normalized canonical CIDR lines in source order: IPv4 lines, one newline separator, then IPv6 lines, with no trailing newline.
- SHA-256 is a content-integrity identifier, not an upstream signature or source-authentication mechanism.
- Never replace a valid snapshot with an empty, guessed, partial, or unverified dataset.
- If no valid snapshot exists, routing must use the explicit safe default (Proxy or Block), never silently Direct.
- Older immutable snapshots are retained; a corrupt newest snapshot must not prevent loading the previous valid one.

## After A2

Resume the engine audit:
- sing-box and Xray-core first, using exact tags and immutable commit SHAs;
- exact-version license, dependency, provenance, security, and platform-lifecycle audit;
- Mihomo only after resolving its license metadata discrepancy;
- record the recommendation in an ADR before integrating any engine source or binary.

## Scope boundary

This work does not implement OS routing, TUN, DNS enforcement, fail-closed protection, or a usable VPN client.
