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
# version=2026-12-19.1
# country=IR
# source_url=https://www.ipdeny.com/ipblocks/
# source_license=IPdeny zone data; distribute Copyrights.txt intact
# retrieved_at=2026-12-19T12:00:00Z
# source_sha256=<64 hexadecimal characters>
<one IPv4 or IPv6 CIDR per line>
~~~

The IPv4 and IPv6 source files are fetched separately and combined into one envelope by the updater. source_sha256 identifies the combined source payload. The downloader must compute and verify this digest before handing the payload to the core parser; the core parser checks only the field's shape and does not implement cryptographic hashing.

The parser:
- rejects unsupported schema versions, malformed metadata, invalid CIDRs, empty datasets, files over 8 MiB, and more than 100,000 prefix lines;
- canonicalizes host bits (for example, 192.0.2.17/24 becomes 192.0.2.0/24);
- deduplicates canonical prefixes and reports the duplicate count;
- reports overlapping prefixes with bounded examples;
- does not silently remove overlapping-but-not-identical ranges.

The parser is platform-neutral. It performs no network request and writes no files.

## Refresh and last-known-good contract

A platform updater must:

1. Fetch both source files over HTTPS with strict timeouts and response-size limits.
2. Reject redirects outside the approved IPdeny HTTPS host.
3. Verify response status, content type/format, and SHA-256 of the exact combined source payload.
4. Construct the v1 envelope with a monotonic dataset version and UTC retrieval timestamp.
5. Parse and validate the candidate fully before touching the active dataset.
6. Apply a policy for duplicate/overlap reports. Unexpected overlaps should reject the candidate unless explicitly reviewed.
7. Write candidate data to a new temporary file, flush it, and verify it can be read back.
8. Atomically replace the active pointer/file only after all prior steps pass.
9. Retain the previous last-known-good dataset if any fetch, validation, or persistence step fails.
10. Never fall back to an empty or guessed list. If no valid dataset exists, routing must remain on the explicitly configured safe default (Proxy or Block), not Direct.

DatasetStore::replace_atomically is the core boundary for this contract. A concrete filesystem/Android/Windows implementation and scheduled updater are not yet implemented.

## Data freshness and limitations

- Treat source files as mutable upstream data; never assume a prefix list is permanent.
- Record source URLs, version, retrieval timestamp, license/attribution, and source digest with every accepted snapshot.
- Use a conservative refresh cadence and preserve last-known-good data.
- A registered/allocated Iranian prefix can be announced elsewhere or used by a CDN; an unlisted Iranian service can use foreign hosting. Domain exceptions and user overrides will be needed in later rule-composition work.
- Do not claim perfect Iranian-vs-foreign classification or leak protection.
