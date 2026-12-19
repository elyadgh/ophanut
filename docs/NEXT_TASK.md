# Next task — complete Alpha A2: Iranian CIDR data updater

This file is the actionable queue for the next AI/developer session. Update it when the task changes; do not leave stale completed steps unchecked.

## Objective

Finish the source-to-storage path for Iranian IPv4 and IPv6 CIDR datasets. The parser/source documentation are merged in PR #7; PR #9 adds platform-neutral refresh orchestration. The next work is a concrete HTTP adapter, real SHA-256 provider, durable atomic store, and full-source validation.

## Current verified foundation

- Source: IPdeny IPv4 and IPv6 Iran zone files.
- Source and redistribution terms are documented in `docs/data-sources/README.md`.
- The required upstream copyright notice is preserved in `docs/data-sources/IPdeny-Copyrights.txt`.
- Core parser and atomic-store boundary are in main via PR #7, squash commit `7d260e932277371dc0f75f91fc1ecf3504b8ceeb`.
- Post-merge CI run `50498844276` passed formatting, 33 tests, and Clippy.
- The parser validates the SHA-256 field format only; it does not compute or authenticate the digest.
- PR #9 adds injected source/digest/store ports and validates response metadata, address family, overlaps, and storage handoff; CI is pending.
- No actual live dataset is bundled, no concrete HTTP client or SHA-256 implementation exists, and no durable storage adapter exists yet.

## Work sequence

1. Refresh latest main, open PRs, PR #9, and CI before editing.
2. Review/merge PR #9 after its CI and code review pass.
3. Implement a concrete HTTP adapter outside `ophanut-core`:
   - HTTPS only; reject redirects that change either requested URL;
   - strict connect/read deadlines and streaming response caps;
   - fetch IPv4 and IPv6 source files independently;
   - compute SHA-256 over the deterministic combined source bytes and retain it for read-back integrity (not as upstream authentication);
   - UTC retrieval time, monotonic dataset version, and source attribution.
4. Implement concrete durable atomic storage and read-back digest verification.
5. Validate the full current source lists:
   - parse every IPv4 and IPv6 prefix;
   - record line/prefix counts, canonicalization changes, duplicates, and overlap report;
   - fail refresh on unexpected overlaps or material count regressions unless reviewed.
4. Implement platform-appropriate durable storage:
   - write to a new temporary file;
   - flush and read back;
   - atomically swap active snapshot only after validation;
   - preserve the last-known-good snapshot on every failure path.
7. Add failure-injection tests for HTTP errors, timeout, oversized response, bad digest output, malformed CIDR, wrong family, unexpected overlaps, disk-full/write failure, and interrupted replacement.
8. Update source metadata, project status, roadmap, and handoff; merge only after review and green CI.

## After A2

Resume the engine audit:
- sing-box and Xray-core first, exact tags and immutable commit SHAs;
- exact-version license/dependency/provenance/security/platform-lifecycle audit;
- Mihomo only after resolving its license metadata discrepancy;
- record the recommendation in an ADR before integrating any engine source or binary.

## Safety and scope boundaries

- The core parser performs no network I/O or filesystem writes.
- A syntactically valid SHA-256 string is not a verified digest.
- IP allocation country is not guaranteed physical or operational geolocation.
- Never replace a valid dataset with an empty, guessed, partially downloaded, or unverified dataset.
- If no valid dataset exists, routing must use the explicit safe default (Proxy or Block), never silently Direct.
- This work does not implement OS routing, TUN, DNS enforcement, fail-closed protection, or a usable VPN client.
