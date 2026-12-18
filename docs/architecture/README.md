# Architecture documentation index

Read these documents before changing system boundaries:

- SYSTEM_OVERVIEW.md — layers, components, and data flow.
- CONNECTION_LIFECYCLE.md — state machine, ownership, cancellation, cleanup, and readiness.
- PLATFORM_BOUNDARIES.md — Windows and Android responsibilities.
- DATA_AND_CONFIGURATION.md — profile schema, persistence, subscriptions, and secrets.

## Non-negotiable architecture rules

1. Domain logic must not depend on Android, Windows, UI frameworks, filesystem, or a concrete networking engine.
2. Platform behavior belongs behind typed adapters.
3. Each active connection session has one lifecycle owner.
4. Asynchronous work must support timeout and cancellation.
5. Process launch or virtual-interface creation does not prove connectivity.
6. Every route change needs a rollback/cleanup path.
7. UI capability is derived from real platform and engine support.
8. Breaking schema/API changes require migration notes and an ADR.
9. No engine is selected until license, security, provenance, and platform support are reviewed.
