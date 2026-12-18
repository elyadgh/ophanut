# ADR 0001: Independent OPHANUT implementation

- Status: accepted
- Date: 2026-12-18

## Context

The intended product is OPHANUT, an independently owned Windows and Android application. A public reference was reviewed to understand features and platform architecture. A direct fork or simple rebrand is not the requested outcome.

## Decision

Maintain a standalone OPHANUT repository and independently authored implementation. Do not copy reference-project source code, branding, UI assets, package identifiers, signing material, update endpoints, or release artifacts. Product requirements and high-level architectural lessons may inform independently written specifications.

Any future third-party code or engine must receive an individual review for license compatibility, redistribution rights, source obligations, trademark restrictions, security, provenance, and platform support.

## Alternatives

- Fork the reference repository: rejected.
- Rename/rebrand the reference source: rejected.
- Reimplement every protocol from scratch: not selected as a default because protocol implementations are security-sensitive and costly; engine selection will be evidence-based and license-reviewed.

## Consequences

- More initial engineering effort.
- Independent app identity, UI, release process, and architecture.
- Greater control over product direction.
- Third-party engines may still be used if properly reviewed and attributed; OPHANUT must not claim ownership of them.
