# Data and configuration

Status: design requirements; no persistent profile store exists yet.

## Profile schema

- Use an explicit schema version.
- Separate user-facing metadata from engine-specific payload.
- Validate required fields and allowed values before use.
- Apply input size, nesting-depth, and item-count limits.
- Reject malformed or unsupported configuration safely.
- Preserve unknown optional fields only when intentionally supported.
- Add migration tests before changing a released schema.

## Import and export

- Treat import as untrusted input.
- Never execute imported content as code.
- Preview profile names and counts before bulk import.
- Define duplicate handling explicitly.
- Warn when export contains credentials or subscription tokens.
- Never include signing keys or local encryption keys in exports.

## Subscription refresh

- User explicitly supplies the subscription URL.
- Use normal TLS certificate validation.
- Enforce connect/read timeouts and response-size limits.
- Validate redirect destinations and reject unsafe schemes.
- Parse downloaded content as data only.
- Preserve last-known-good profiles when refresh fails.
- Redact URL tokens and credentials in logs and errors.

## Persistence and secrets

Before selecting storage, decide which data is sensitive, whether payloads need encryption at rest, how platform key stores protect keys, how backup/restore behaves, and how secrets are removed. Do not implement custom cryptography; use vetted platform facilities and reviewed libraries.
