# OPHANUT

An independently developed Windows and Android networking client. This repository is OPHANUT's canonical source of original application code, product identity, architecture, tests, and release process. It is not a fork of Aethon or AetherGUI.

## Scope
- Original premium cross-platform UI.
- Profiles and subscription management.
- Capability-aware protocols and transports.
- Smart Connect, latency diagnostics, session history, and traffic statistics.
- Split tunneling after platform-specific safety and permission models are implemented.
- Independent, integrity-verified update channels.

## Status
This is the independent foundation milestone. It provides architecture documentation and a platform-neutral Rust domain model. It does **not** yet implement a working VPN tunnel, packet forwarding, protocol engine, Android VPN service, or Windows installer.

## Layout
- `core/`: platform-neutral domain model and state rules.
- `docs/`: architecture and source-audit notes.
- `android/`: planned native Android application.
- `desktop/`: planned Windows desktop application.

## Test
```sh
cargo test --manifest-path core/Cargo.toml
```

## Principles
1. Original OPHANUT code; no copied Aethon/AetherGUI source files.
2. Explicit third-party dependency provenance and license notices.
3. Never report Connected until tunnel readiness and reachability are verified.
4. Transactional routing and reliable cleanup on cancellation/failure.
5. No embedded signing keys, credentials, or private subscription URLs.
6. Platform capabilities appear only when implemented and tested.

## Licensing
The root LICENSE currently applies Apache-2.0 to original repository contents. Future third-party components retain their own licenses and notices. Every engine/library/binary must pass license, redistribution, provenance, security, and update-policy review before adoption.
