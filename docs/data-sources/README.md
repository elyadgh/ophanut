# Iranian CIDR data source

## Selected source

OPHANUT's first A2 source is IPdeny:

- IPv4: https://www.ipdeny.com/ipblocks/data/countries/ir.zone
- IPv6: https://www.ipdeny.com/ipv6/ipaddresses/blocks/ir.zone
- Country index: https://www.ipdeny.com/ipblocks/
- About: https://www.ipdeny.com/about.php
- Terms: https://www.ipdeny.com/tos.php
- Copyright notice: https://www.ipdeny.com/copyright.php
- Required accompanying notice file: [IPdeny-Copyrights.txt](IPdeny-Copyrights.txt)

The source publishes country CIDR zone files assembled from Regional Internet Registry allocation data. This is a practical routing dataset, not proof of the physical location of a server, user, CDN edge, or current traffic endpoint. Registration country and actual operational location can differ. OPHANUT must describe the result as a country-prefix classification, not guaranteed geolocation.

## Licensing and redistribution conditions

The current IPdeny Terms of Service state that commercial use of its zone/data files is allowed, while resale or redistribution of the website/service itself requires express written permission. IPdeny's copyright notice separately permits redistribution of IP zone files only if its Copyrights.txt notice is kept intact and distributed with the zone files or their archive. A web-based IP-to-country service using the files must link back to IPdeny.

Implementation requirements:

1. Keep the supplied Copyrights.txt file intact whenever IPdeny zone data is redistributed with OPHANUT.
2. Include an attribution/link to IPdeny in the data-source/about screen and relevant notices.
3. Do not redistribute unrelated IPdeny website content.
4. Respect IPdeny fair-use limits: no more than 5,000 zone downloads/day/IP, no more than five concurrent connections/IP, and leave 0.5–1 second between requests. OPHANUT should refresh on a conservative schedule and use conditional/cache-aware retrieval if supported.
5. Re-check the live Terms, Copyright notice, and usage limits before shipping or materially changing redistribution. The source terms can change.
6. Keep this third-party data notice separate from OPHANUT's Apache-2.0 license for original source code.

This is an engineering summary, not legal advice.

## Dataset envelope

The core parser accepts UTF-8 text in this format:

~~~text
OPHANUT-CIDR-DATASET v1
# version=20261219T130000Z-000002
# country=IR
# source_ipv4_url=https://www.ipdeny.com/ipblocks/data/countries/ir.zone
# source_ipv6_url=https://www.ipdeny.com/ipv6/ipaddresses/blocks/ir.zone
# source_license=IPdeny zone data; preserve IPdeny-Copyrights.txt
# retrieved_at=2026-12-19T13:00:00Z
# source_sha256=<64 hexadecimal characters>
<one IPv4 or IPv6 CIDR per line>
~~~

The IPv4 and IPv6 source files are fetched separately and combined into one envelope by the core refresh orchestrator through injected source and digest interfaces. The two exact source URLs are recorded separately. source_sha256 is computed over the normalized canonical CIDR lines in input order: IPv4 lines, one newline separator, then IPv6 lines, with no trailing newline. Duplicate lines are retained in this payload so the parser can report them. It is a content-identity/read-back integrity value, not an upstream signature or proof of origin: IPdeny does not provide a signed checksum in this workflow. The core checks the digest's representation; a platform adapter must provide a real, reviewed SHA-256 implementation and should verify the persisted bytes against the recorded digest when reading the dataset.

The parser:
- rejects unsupported schema versions, malformed metadata, invalid CIDRs, empty datasets, files over 8 MiB, and more than 100,000 prefix lines;
- canonicalizes host bits (for example, 192.0.2.17/24 becomes 192.0.2.0/24);
- deduplicates canonical prefixes and reports the duplicate count;
- reports overlapping prefixes with bounded examples;
- does not silently remove overlapping-but-not-identical ranges.

The parser and refresh orchestrator are platform-neutral. The concrete adapters now live in the separate `updater/` crate, keeping `ophanut-core` free of network and filesystem dependencies. `HttpIpdenySource` pins the two exact HTTPS URLs, disables redirects, uses 10-second connect and 30-second total request timeouts, enforces a streaming response cap, and waits at least 500 ms between completed downloads. `RealSha256` computes the canonical payload digest. `FileDatasetStore` writes immutable versioned snapshots under an inter-process lock, verifies the digest and parser round-trip before publication, and retains prior snapshots. The one-shot `refresh_once` entry point also serializes refresh attempts across processes sharing the same store directory. See `updater/README.md` for the exact recovery model and platform durability caveats.

## Refresh and last-known-good contract

A platform updater must:

1. Fetch both exact source URLs over HTTPS with strict timeouts and a 4 MiB per-file streaming cap.
2. Reject any redirect that changes the requested URL; do not silently accept another country path on the same host.
3. Require HTTP 200, text/plain content type, non-empty UTF-8 data, and only CIDRs from the expected address family.
4. Normalize each source line to canonical CIDR notation, preserve duplicates, concatenate IPv4 lines then one newline then IPv6 lines (no trailing newline), and compute SHA-256 over that payload. Record it for identity and later read-back integrity checks. This does not authenticate IPdeny's response.
5. Construct the v1 envelope with a lexicographically sortable monotonic dataset version (for example, 20261219T130000Z-000002) and UTC retrieval timestamp. Storage must reject version regressions.
6. Parse and validate the candidate fully before touching the active dataset.
7. Apply a policy for duplicate/overlap reports. Unexpected overlaps reject the candidate; duplicates are counted and surfaced.
8. Write candidate data to a new temporary file, flush it, and verify it can be read back and matches the recorded digest.
9. Atomically replace the active pointer/file only after all prior steps pass.
10. Retain the previous last-known-good dataset if any fetch, validation, or persistence step fails.
11. Never fall back to an empty or guessed list. If no valid dataset exists, routing must remain on the explicitly configured safe default (Proxy or Block), not Direct.

DatasetSource, Sha256Provider, and DatasetStore are the core boundaries for this contract. The concrete HTTP, SHA-256, and filesystem adapters are implemented in `updater/`; no live source-data run, scheduled updater, Android/Windows app integration, or OS routing is implemented yet.

## Data freshness and limitations

- Treat source files as mutable upstream data; never assume a prefix list is permanent.
- Record source URLs, version, retrieval timestamp, license/attribution, and source digest with every accepted snapshot.
- Use a conservative refresh cadence and preserve last-known-good data.
- A registered/allocated Iranian prefix can be announced elsewhere or used by a CDN; an unlisted Iranian service can use foreign hosting. Domain exceptions and user overrides will be needed in later rule-composition work.
- Do not claim perfect Iranian-vs-foreign classification or leak protection.
