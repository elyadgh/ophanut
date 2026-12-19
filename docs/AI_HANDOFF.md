# OPHANUT — AI continuation handoff

> Read this first when taking over the repository. This is an operational handoff, not a substitute for checking the live repository. Always verify GitHub state before editing.

## 1. Current snapshot

- Repository: https://github.com/elyadgh/ophanut
- Product: OPHANUT
- Platforms: Android and Windows
- Project type: independent VPN/networking client; not a fork.
- Smart Router policy core merged to main in PR #6 (squash commit `049f75f85f25d003301718dea12555b443a301d7`).
- Alpha A2 CIDR dataset parser/source foundation merged in PR #7 (squash commit `7d260e932277371dc0f75f91fc1ecf3504b8ceeb`).
- Current known state: Phase 1 — product requirements and networking-engine evaluation; Alpha A2 parser/source foundation and refresh orchestration are merged.
- Latest verified implementation main SHA: `66773dfdc3afbab5b6c98ba3033edca94a767482` (PR #9).
- Latest verified core CI for implementation SHA `66773df`: GitHub Actions run `50500734469`, completed successfully. Formatting, all 49 Rust tests, and Clippy all passed.
- PR #6 is merged. PR #7 (Iranian CIDR dataset foundation) is merged via `7d260e932277371dc0f75f91fc1ecf3504b8ceeb`; PR #9 (refresh orchestration) is merged via `66773dfdc3afbab5b6c98ba3033edca94a767482`. Post-merge CI run `50500734469` passed formatting, all 49 tests, and Clippy. PR #5 architecture documentation remains a separate draft PR.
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
- `core/src/lib.rs`: platform-neutral domain primitives and exported `smart_router` and `ip_dataset` modules:
  - `Platform`, `Protocol`, `Transport`, `ConnectionState`
  - guarded connection state transitions
  - `ConnectionProfile` and basic blank-ID/name validation
  - `LatencyMeasurement`, `TrafficCounters`, `CandidateScore`
  - deterministic `compare_candidates`
  - 7 original core tests
- `.github/workflows/core-ci.yml`: stable Rust CI for fmt, test, and Clippy.

### Documentation
- Architecture: system overview, lifecycle, platform boundaries, data/configuration.
- Project status, roadmap, development, security, release checklist.
- Preliminary engine comparison in `docs/ENGINE_EVALUATION.md`.
- Decisions in `docs/decisions/`.

### Verified quality gate
For Smart Router PR #6 head, workflow run `50484105110` completed successfully:
- `cargo fmt --manifest-path core/Cargo.toml -- --check`
- `cargo test --manifest-path core/Cargo.toml`
- `cargo clippy --manifest-path core/Cargo.toml --all-targets -- -D warnings`

PR #6 passed formatting, all 18 Rust tests (including 11 Smart Router tests), and Clippy. PR #7 and its merge to main passed formatting, all 33 tests, and Clippy with warnings denied (post-merge run `50498844276`). PR #9 and its merge to main passed formatting, all 49 tests, and Clippy (post-merge run `50500734469`). These checks validate the Rust core only; they do not mean Android/Windows builds or VPN integration have been tested.

### Smart Router policy core now present
- `core/src/smart_router.rs`: IPv4/IPv6 CIDR, domain suffix, app-ID rules, Direct/Proxy/Block actions, explicit defaults, deterministic priority, and validation.
- This is not a system router. OS route installation, TUN integration, DNS enforcement, fail-closed protection, and app UI remain unimplemented.

### CIDR dataset foundation merged in PR #7
- `core/src/ip_dataset.rs`: versioned v1 dataset envelope, separate IPv4/IPv6 source metadata, parsing/canonicalization, duplicate and overlap reporting, size/line limits, `DatasetStore`, injected `DatasetSource`/`Sha256Provider` interfaces, and `refresh_ipdeny_dataset` orchestration.
- `docs/data-sources/README.md` documents IPdeny IPv4/IPv6 sources, terms, attribution, redistribution notice, fair-use limits, and the updater contract; `IPdeny-Copyrights.txt` is preserved.
- The refresh pipeline checks HTTP status, text/plain content type, exact requested final URL, per-file size, UTF-8, expected address family, digest output shape, and overlap policy before storage. Concrete transport, SHA-256, and filesystem snapshot adapters are now authored in the `updater/` crate on the active feature branch; PR #11 CI run `50520975401` passed formatting, 49 core tests, 9 updater tests, and Clippy for both crates; merge is pending.
- No live data is bundled. Concrete downloader, SHA-256, and filesystem snapshot adapters are authored on the active `feat/alpha-a2-concrete-updater-adapters` branch but are not yet CI-validated or merged. No scheduler or actual OS routing exists.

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
2. Finish Alpha A2: merge the CI-validated `updater/` crate, perform a controlled live IPv4/IPv6 dataset validation, and test Windows/Android persistence behavior before claiming cross-platform durability. Then proceed to exact-version engine audits. Do not claim A2 complete from orchestration alone.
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
