# OPHANUT

**Independent Windows and Android networking client.**

OPHANUT is its own product, codebase, identity, and release process. This repository is not a fork of Aethon/AetherGUI. The reference project was reviewed only to understand product requirements, platform responsibilities, reliability concerns, and legal boundaries. Its source files, assets, identifiers, and branding are not copied here.

> **Status: early foundation; not production-ready.** The repository currently contains an initial Rust domain crate and engineering documentation. It does not yet contain a working VPN tunnel, protocol engine, Android VPN application, Windows desktop application, or installable release.

## Product direction

- Original Windows and Android user experiences.
- Connection profiles, import/export, and subscription management.
- Protocol and transport choices exposed only when genuinely supported.
- Smart Connect with explainable candidate selection and safe fallback.
- Latency and reachability diagnostics.
- Session history and traffic statistics with privacy-conscious defaults.
- Split tunneling where safely supported by the operating system.
- OPHANUT-owned update metadata, signing identity, and release channels.
- Persian localization and right-to-left layout.

These are goals, not claims that the features already work. See [AI handoff](docs/AI_HANDOFF.md), [Project status](docs/PROJECT_STATUS.md), [Next task](docs/NEXT_TASK.md), and [Roadmap](docs/ROADMAP.md).

## Repository structure

    ophanut/
    ├── AGENTS.md              # Instructions for AI coding agents and contributors
    ├── core/                 # Implemented: platform-neutral Rust domain foundation
    ├── docs/
    │   ├── architecture/     # System and platform architecture
    │   ├── decisions/        # Architecture Decision Records
    │   ├── AI_HANDOFF.md       # First-read handoff for future AI sessions
    │   ├── NEXT_TASK.md        # Exact next engineering task and acceptance criteria
    │   ├── SESSION_LOG.md      # Chronological verified work log
    │   ├── PROJECT_STATUS.md
    │   ├── ROADMAP.md
    │   ├── PROJECT_CONTEXT.md
    │   ├── DEVELOPMENT.md
    │   ├── SECURITY.md
    │   └── RELEASE_CHECKLIST.md
    ├── android/              # Planned: native Android application
    ├── desktop/              # Planned: Windows desktop application
    ├── CONTRIBUTING.md
    ├── LICENSE
    └── README.md

Directories marked planned are targets and may not exist until their implementation phase.

## Architecture at a glance

1. Presentation: independent Windows and Android interfaces.
2. Application orchestration: profiles, connection sessions, and update workflows.
3. Shared domain: profiles, protocol capabilities, connection state, diagnostics, and Smart Connect rules.
4. Platform and engine adapters: Windows networking, Android VPN service, and a separately selected networking engine.

Read the [architecture index](docs/architecture/README.md) for boundaries, lifecycle, data flow, and platform responsibilities.

## Continuing with an AI coding assistant

Start with [AGENTS.md](AGENTS.md), then read [docs/AI_HANDOFF.md](docs/AI_HANDOFF.md). The handoff records the last verified repository snapshot, owner decisions, implemented and missing features, engineering constraints, and the next task. Always verify the live main branch and CI before making changes.

## Development quick start

Requirements: Git and the stable Rust toolchain with Cargo.

Run the current domain tests from the repository root:

    cargo test --manifest-path core/Cargo.toml

This tests only the Rust domain crate. It does not build Android or Windows clients.

## Engineering principles

- Independent implementation; no copied Aethon/AetherGUI source files or visual assets.
- Never show Connected until tunnel readiness and bounded reachability are verified.
- Route changes must be transactional and restored after stop or failure.
- Privileged operations are isolated behind narrow platform adapters.
- Credentials, keys, subscription tokens, and private URLs never enter ordinary logs.
- Third-party engines and binaries require pinned versions, verified provenance, and license review.
- Significant architectural choices are recorded as ADRs.
- UI capabilities must reflect actual platform and engine support.

## License and third-party software

The existing root LICENSE is Apache-2.0 for original repository material covered by it. Third-party components retain their own licenses and notices. No networking engine has been selected or bundled at this foundation stage. Before adoption, review compatibility, redistribution rights, source obligations, security, maintenance, and binary provenance. See [Security policy](docs/SECURITY.md).

## Documentation index

| Document | Purpose |
|---|---|
| [Project status](docs/PROJECT_STATUS.md) | Implemented, missing, and verified state |
| [Roadmap](docs/ROADMAP.md) | Ordered milestones and acceptance criteria |
| [Project context](docs/PROJECT_CONTEXT.md) | Continuity handoff for future sessions |
| [Architecture](docs/architecture/README.md) | System design and platform boundaries |
| [Development guide](docs/DEVELOPMENT.md) | Setup, tests, workflow, conventions |
| [Security policy](docs/SECURITY.md) | Threat model and required controls |
| [Release checklist](docs/RELEASE_CHECKLIST.md) | Distribution gates |
| [Source audit](docs/source-audit.md) | Reference-project lessons and clean-room boundaries |
| [Engine evaluation](docs/ENGINE_EVALUATION.md) | Preliminary Android/Windows engine and license comparison |
| [Contributing](CONTRIBUTING.md) | Branch and PR conventions |

## Important disclaimer

OPHANUT is in development and is not currently a usable VPN client. Do not rely on it for privacy, censorship circumvention, or production connectivity until engine integration, platform testing, and security review are complete.
