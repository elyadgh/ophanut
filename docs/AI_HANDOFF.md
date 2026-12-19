# OPHANUT — AI continuation handoff

> Operational handoff only. Always verify the live GitHub state before editing or making implementation claims.

## 1. Current snapshot

- Repository: https://github.com/elyadgh/ophanut
- Product: independent Android + Windows networking/VPN client.
- Main branch is the stable integration branch.
- Current work: documentation PR #5, branch `docs/aethon-inspired-architecture`, draft/open and not merged.
- PR: https://github.com/elyadgh/ophanut/pull/5
- Product is **not a usable VPN client yet**. No platform app, tunnel, or selected engine exists.
- At PR creation, base main SHA was `9d3f242a476d6af1ff52aa5ea4979f026a065a5b`; the original PR head was `d34d97bfedfce2e8d9bcaf32fb4f4b057c0c9a73`. Check live refs for current values.

## 2. Owner-approved decisions (2026-12-19)

- Android UI: native Kotlin + Jetpack Compose.
- Windows UI: Tauri v2 + small TypeScript frontend.
- Shared product/domain/application policy: Rust core.
- Engine strategy: **compatible** — audit Aether Core and Xray first, prioritizing compatibility with the Aethon-adjacent ecosystem and intended profiles. This is not a decision to bundle both engines; select the smallest engine set that passes the requirements.
- Version 1 priority: **balanced** — reliable core connectivity/profile workflows, minimal polished UI, and measured resource use; defer exhaustive parity until the base workflow is stable.
- JNI vs UniFFI: prototype and measure before choosing.
- Distribution: personal/free use, no commercial sale planned, copyleft acceptable in principle. This does not waive license obligations. Keep OPHANUT original code Apache-2.0 unless a reviewed ADR changes it.

Authoritative decision: `docs/decisions/0003-aethon-class-product-architecture.md`.

## 3. What exists now

### Rust core
- `core/Cargo.toml`: package `ophanut-core`, version 0.1.0, edition 2021, Apache-2.0.
- `core/src/lib.rs`: platform-neutral domain primitives:
  - Platform, Protocol, Transport, ConnectionState
  - guarded connection-state transitions
  - ConnectionProfile validation
  - latency and traffic counter structs
  - deterministic Smart Connect candidate ordering
  - seven unit tests
- `.github/workflows/core-ci.yml`: stable Rust fmt/test/Clippy workflow.

### Documentation
- System architecture, lifecycle, platform boundaries, data/configuration.
- Project status, roadmap, development, security, release checklist.
- Preliminary engine evaluation.
- ADR 0003 and Aethon behavior audit/target architecture in PR #5.
- Updated compatibility-first next task in PR #5.

### Historical CI evidence
Main SHA `6dd3a097cea1c4654afc59f406c1442ddd6331e7` passed workflow run `50341696167`:
- cargo fmt check
- 7 Rust unit tests
- Clippy with warnings denied

This is historical evidence for that Rust core snapshot only. Do not claim the current PR head or Android/Windows builds passed without fresh CI.

## 4. What does NOT exist

- Android Gradle project, manifest, Activity, or VpnService.
- Windows Tauri shell, Windows service, TUN integration, or route manager.
- VPN/TUN packet forwarding or working VPN connection.
- Selected, pinned, downloaded, built, or bundled networking engine.
- Profile persistence, secure import/export, subscription parser/refresh.
- Smart Connect probe scheduler, real latency probes, split tunneling.
- Updater, signed update manifest, signing-key management.
- Android/Windows build pipelines or APK/MSI/EXE artifacts.

## 5. Architecture constraints

- Keep `ophanut-core` free of OS APIs, UI frameworks, filesystem, network I/O, and concrete engine dependencies.
- Define typed engine/platform ports.
- One session owner controls cancellation, engine handles/processes, tunnel, route/DNS state, readiness, and cleanup.
- Process launch or interface creation is not proof of connectivity.
- Do not show Connected until tunnel readiness and bounded reachability succeed.
- Route/DNS changes must be transactional and restored after stop/failure.
- Secrets and subscription credentials must be redacted from logs.
- UI exposes only capabilities verified for the engine/platform combination.
- Keep OPHANUT branding, IDs, signing, update, and release infrastructure independent.
- Do not bundle multiple engines without an evidenced requirement gap.
- Profile and connection workflows precede Smart Connect and split tunneling.

## 6. Engine evaluation status

No engine is selected. Follow `docs/NEXT_TASK.md`:
1. Resolve exact Aether Core version/commit used by the audited Aethon release.
2. Audit Aether Core source, dependencies, licenses, provenance, security, Android VpnService/TUN, and Windows TUN/route/DNS lifecycle.
3. Repeat for Xray-core and compare exact required profile/protocol/transport/security combinations.
4. Use sing-box as a fallback comparator only if a mandatory gap is evidenced; keep Mihomo conditional pending license discrepancy resolution; WireGuard may be a dedicated adapter.
5. Write a separate engine-selection ADR.
6. Prototype start/readiness/stop/cancel/failure cleanup and route rollback before bundling any engine.

## 7. Git workflow

- Start every task by checking latest main SHA, open PRs, and relevant CI.
- Use focused feature branches and PRs; no direct main pushes, force pushes, or rewritten commits.
- Update status, roadmap, handoff, architecture docs, and ADRs together when decisions/status change.
- Review PR diffs and run applicable checks. Do not claim unrun tests passed.
- Do not merge this PR unless the owner explicitly approves the merge in the conversation.
- After merge, verify merged state, main SHA, and post-merge CI, then update this handoff.

## 8. Start-of-session checklist

- [ ] Read AGENTS.md, this handoff, PROJECT_STATUS.md, PROJECT_CONTEXT.md, ROADMAP.md, and relevant ADRs.
- [ ] Fetch latest main SHA and compare it with this snapshot.
- [ ] List open PRs and inspect in-progress work.
- [ ] Check CI for main and current PR head.
- [ ] Read exact files/code relevant to the next task.
- [ ] Distinguish implemented, documented, locally tested, CI-tested, and released functionality.
