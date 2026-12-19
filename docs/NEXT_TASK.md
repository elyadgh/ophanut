# Next task — complete Alpha A2: Iranian CIDR data updater

This file is the actionable queue for the next AI/developer session. Update it when the task changes; do not leave stale completed steps unchecked.

## Objective

Finish the source-to-storage path for Iranian IPv4 and IPv6 CIDR datasets. The parser/source documentation are merged in PR #7, and refresh orchestration is merged in PR #9 (squash commit `66773dfdc3afbab5b6c98ba3033edca94a767482`). The concrete HTTP adapter, SHA-256 provider, and immutable filesystem snapshot store are now implemented in the separate `updater/` crate on the current feature branch; CI and live full-source validation remain.

## Current verified foundation

- Source: IPdeny IPv4 and IPv6 Iran zone files.
- Source and redistribution terms are documented in `docs/data-sources/README.md`.
- The required upstream copyright notice is preserved in `docs/data-sources/IPdeny-Copyrights.txt`.
- Core parser and atomic-store boundary are in main via PR #7, squash commit `7d260e932277371dc0f75f91fc1ecf3504b8ceeb`.
- Post-merge CI run `50498844276` passed formatting, 33 tests, and Clippy.
- The parser validates the SHA-256 field format only. The refresh orchestrator computes a digest through an injected provider over normalized canonical CIDR lines; there is no concrete SHA-256 implementation yet, and this is not an upstream signature or source-authentication mechanism.
- PR #9 merged source/digest/store ports and validates response metadata, exact requested URLs, address family, overlaps, and storage handoff; post-merge CI run `50500734469` passed formatting, 49 tests, and Clippy.
- No actual live dataset is bundled, no concrete HTTP client or SHA-256 implementation exists, and no durable storage adapter exists yet.

## Work sequence

1. Refresh latest main, open PRs, and CI before editing.
2. Review and validate the new `updater/` crate; do not move network or filesystem dependencies into `ophanut-core`.
3. Validate the full current source lists:
   - HTTPS only; reject redirects that change either requested URL.
   - Strict connect/read deadlines and streaming response caps (4 MiB per source file).
   - Fetch IPv4 and IPv6 source files independently and enforce HTTP 200 plus text/plain.
   - Normalize each source prefix to canonical CIDR notation, preserve duplicates, concatenate IPv4 lines then one newline then IPv6 lines (no trailing newline), and compute SHA-256 over this normalized payload. Store the payload and digest for read-back integrity; do not describe it as upstream authentication.
   - Supply UTC retrieval time, a monotonic dataset version, and source attribution.
4. Test recovery and persistence on Windows and Android adapters before claiming cross-platform durability. The current filesystem store uses immutable snapshots and best-effort directory syncing.
   - Write a candidate to a new temporary file.
   - Flush and read it back; verify the stored bytes against the recorded digest.
   - Atomically swap the active snapshot only after validation.
   - Preserve the previous last-known-good snapshot on every failure path.
5. Add a controlled live-source validation run:
   - Parse every IPv4 and IPv6 prefix.
   - Record line/prefix counts, canonicalization changes, duplicates, and overlap report.
   - Reject unexpected overlaps or material count regressions unless reviewed.
6. Add failure-injection tests for transport timeout/redirect, oversized response, invalid content type/UTF-8, malformed CIDR, wrong family, unexpected overlaps, disk-full/write failure, corruption recovery, and interrupted publication.
7. Update source metadata, project status, roadmap, and handoff; merge only after review and green CI.

## After A2

Resume the engine audit:
- sing-box and Xray-core first, exact tags and immutable commit SHAs;
- exact-version license/dependency/provenance/security/platform-lifecycle audit;
- Mihomo only after resolving its license metadata discrepancy;
- record the recommendation in an ADR before integrating any engine source or binary.

## Safety and scope boundaries

- The core parser is pure. The refresh orchestrator uses injected ports; it does not own a concrete HTTP client or filesystem implementation.
- A syntactically valid SHA-256 string is not a verified digest; a computed digest is not an upstream signature.
- IP allocation country is not guaranteed physical or operational geolocation.
- Never replace a valid dataset with an empty, guessed, partially downloaded, or unverified dataset.
- If no valid dataset exists, routing must use the explicit safe default (Proxy or Block), never silently Direct.
- This work does not implement OS routing, TUN, DNS enforcement, fail-closed protection, or a usable VPN client.
