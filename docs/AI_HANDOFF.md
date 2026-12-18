# OPHANUT — AI continuation handoff

> Read this first when taking over the repository. This is an operational handoff, not a substitute for checking the live repository. Always verify GitHub state before editing.

## 1. Current snapshot

- Repository: https://github.com/elyadgh/ophanut
- Product: OPHANUT
- Platforms: Android and Windows
- Project type: independent VPN/networking client; not a fork.
- Last verified main commit when this handoff was authored: `6dd3a097cea1c4654afc59f406c1442ddd6331e7`
- Current known state: Phase 1 — product requirements and networking-engine evaluation.
- Latest verified main CI for that SHA: GitHub Actions run `50341696167`, completed successfully. Formatting, Rust unit tests, and Clippy all passed.
- Open PRs at snapshot time: none.
- Product is **not a usable VPN client yet**. No tunnel or platform app exists.

This snapshot is historical once main advances. Start every session by checking the actual latest main SHA, open PRs, and CI.

## 2. Owner intent and product requirements

The owner wants a high-quality, advanced, original application for Android and Windows, with:
- Profile management and import/export.
- Subscription management.
- Protocol/transport selection based only on real engine/platform capability.
- Smart Connect and explainable candidate ranking.
- Latency/reachability diagnostics.
- Connection state, traffic statistics, and history.
- Split tunneling where the OS safely supports it.
- Independent branding, application IDs, signing identities, update metadata, and release process.
- Persian localization and RTL support.

Distribution preference clarified by the owner:
- Personal/free use; no commercial sale or monetization is planned.
- Copyleft licensing is acceptable in principle.
- This does not waive any license obligations. Keep OPHANUT's existing Apache-2.0 license for original code unless a deliberate, documented decision changes it. Review exact upstream tags, transitive dependencies, notices, and distribution/source obligations before integration.
- Do not ask the owner again to choose between commercial/proprietary and open-source distribution unless the owner changes this preference.

## 3. What exists now

### Rust core
- `core/Cargo.toml`: package `ophanut-core`, version `0.1.0`, edition 2021, Apache-2.0.
- `core/src/lib.rs`: platform-neutral domain primitives:
  - `Platform`, `Protocol`, `Transport`, `ConnectionState`
  - guarded connection state transitions
  - `ConnectionProfile` and basic blank-ID/name validation
  - `LatencyMeasurement`, `TrafficCounters`, `CandidateScore`
  - deterministic `compare_candidates`
  - 7 unit tests
- `.github/workflows/core-ci.yml`: stable Rust CI for fmt, test, and Clippy.

### Documentation
- Architecture: system overview, lifecycle, platform boundaries, data/configuration.
- Project status, roadmap, development, security, release checklist.
- Preliminary engine comparison in `docs/ENGINE_EVALUATION.md`.
- Decisions in `docs/decisions/`.

### Verified quality gate
For main SHA `6dd3a097cea1c4654afc59f406c1442ddd6331e7`, workflow run `50341696167` completed successfully:
- `cargo fmt --manifest-path core/Cargo.toml -- --check`
- `cargo test --manifest-path core/Cargo.toml`
- `cargo clippy --manifest-path core/Cargo.toml --all-targets -- -D warnings`

The CI result confirms the current small Rust core only. It does not mean Android/Windows builds or VPN integration have been tested.

## 4. What does NOT exist

Do not imply any of these have been implemented:
- Android Gradle project, manifest, Activity, or `VpnService`.
- Windows desktop shell, Tauri project, Windows service, TUN driver integration, or route manager.
- VPN/TUN packet forwarding or any working connection.
- Selected, pinned, downloaded, built, or bundled networking engine.
- Profile persistence, encryption at rest, import/export, or subscription parser.
- Smart Connect probe scheduler or real latency test.
- Split tunneling.
- Updater, signed update manifest, signing-key management, telemetry pipeline.
- Android/Windows build pipelines or APK/MSI/EXE artifacts.

## 5. Architecture constraints

- Keep `ophanut-core` free of OS APIs, UI frameworks, filesystem, network I/O, and concrete engine dependencies.
- Define typed adapter boundaries for platform and engine operations.
- A single owner controls each connection session lifecycle.
- Support timeout, cancellation, readiness checks, and deterministic cleanup.
- Process launch/TUN creation alone is not proof of connectivity.
- Route/DNS changes must be transactional and rolled back on failure or stop.
- Secrets and subscription credentials must be redacted from logs.
- UI must expose only capabilities genuinely supported by the selected engine and platform.
- Keep all identifiers, branding, package IDs, signing, update and release infrastructure OPHANUT-owned.

## 6. Engine evaluation state

Candidates in the preliminary comparison:
- sing-box — broad documented multi-protocol and Android/Windows client coverage; GPL-3.0-or-later and upstream naming restrictions need exact review.
- Xray-core — MPL-2.0; Android VpnService/gomobile and Windows TUN notes exist; protocol coverage differs.
- Mihomo — broad protocol feature set, but license metadata conflict must be resolved from exact source/tag and dependency inventory.
- WireGuard — mature dedicated protocol implementation, not a general multi-protocol engine.

No engine has been selected or integrated. The owner's non-commercial intent means copyleft is acceptable in principle, so the previous commercial/proprietary distribution question is no longer a blocker. Technical fit, exact-version license compliance, security, provenance, maintenance, and real platform lifecycle proof remain mandatory.

## 7. Exact next work

Follow `docs/NEXT_TASK.md`. In short:

1. Inspect latest main, PRs, workflow runs, and repository tree.
2. Complete a source-backed, exact-version audit of sing-box and Xray-core first (Mihomo only after resolving its license discrepancy). Do not rely on repository badges or the preliminary comparison alone.
3. Check supported protocol/transport requirements against the owner's intended server profiles; record unknowns instead of guessing.
4. Compare engine lifecycle interfaces, Android VpnService/TUN handoff, Windows TUN/route handling, process supervision, readiness, cancellation, cleanup, and packaging.
5. Create/update an ADR with a justified engine recommendation. Do not bundle or copy engine source before the ADR and compliance review.
6. After the engine decision, prototype the smallest isolated lifecycle integration on one platform with tests for start, readiness, stop, cancellation, failure rollback, DNS, IPv4/IPv6, UDP, sleep/resume, and network changes.
7. Continue with small PRs; review and merge only after all applicable CI checks pass.

## 8. Git workflow and owner authorization

- Use feature branches from latest main; no direct main pushes and no force pushes.
- Open focused PRs and include tests, risks, and limitations.
- Owner explicitly requested that every addition be reviewed and merged instead of accumulating.
- Routine merge is authorized after a real review and green applicable CI. Do not merge red, unreviewed, or uncertain changes.
- After merge, verify PR merged state and post-merge CI; update this handoff with the new main SHA and actual status.

## 9. Start-of-session checklist

- [ ] Read `AGENTS.md`, this file, `PROJECT_STATUS.md`, `PROJECT_CONTEXT.md`, `ROADMAP.md`, and relevant ADRs.
- [ ] Fetch latest main SHA and compare it to the snapshot above.
- [ ] List open PRs and inspect any in-progress work before creating a branch.
- [ ] Check latest CI result for main.
- [ ] Read the exact files/code relevant to the next task.
- [ ] State what is implemented versus planned; do not overclaim.
