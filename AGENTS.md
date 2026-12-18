# Instructions for AI coding agents

This repository is OPHANUT, an independently authored Android + Windows networking/VPN client. These instructions apply to every automated coding assistant and human contributor.

## Mandatory reading order

Before planning or editing, read:

1. `docs/AI_HANDOFF.md` — authoritative current handoff and exact next action.
2. `docs/PROJECT_STATUS.md` — implemented vs. missing functionality and verified checks.
3. `docs/PROJECT_CONTEXT.md` — product intent, constraints, and prior decisions.
4. `docs/ROADMAP.md` — milestone dependencies and acceptance criteria.
5. Relevant architecture documents and ADRs under `docs/architecture/` and `docs/decisions/`.
6. `docs/ENGINE_EVALUATION.md` before touching any networking engine.

If these files disagree, do not guess: inspect the current `main` tree, CI, PRs, and commit history. Then reconcile the docs in the same PR.

## Non-negotiable product and repository rules

- Product name: OPHANUT. Target platforms: Android and Windows.
- This is an independent codebase, not a fork or rebrand of Aethon/AetherGUI. Never copy their source, assets, UI, names, package IDs, signing material, updater endpoints, or release metadata.
- Owner's current intent: personal/free use; no commercial sale or monetization is planned. Copyleft dependencies are acceptable in principle. This is not permission to ignore license terms. Keep the current Apache-2.0 license on original core code unless a reviewed ADR explicitly changes it. Audit exact versions, transitive dependencies, notices, and redistribution/source obligations before bundling anything.
- Do not ask again whether the product is intended to be proprietary or sold unless the owner changes this direction. Ask only for genuinely missing product requirements that block an engineering decision.
- Do not represent a planned, stubbed, or documented feature as implemented.
- Do not claim a build/test passed unless the relevant command or CI run actually completed successfully.
- Do not commit secrets, private subscription URLs, credentials, signing keys, or raw sensitive configuration.
- No VPN connection may be shown as Connected until tunnel readiness and bounded reachability are verified.
- Route and DNS changes require rollback/cleanup; every async operation needs bounded timeout and cancellation.
- Keep domain logic platform-neutral. Put OS-specific behavior behind typed adapters.
- Pin third-party engines and binaries to reviewed versions and verify provenance, hashes/signatures, and licenses.

## Git and review workflow

- Treat `main` as the stable integration branch.
- At the start of every task, inspect latest `main` SHA, open PRs, and relevant CI state. Never rely only on this file; it can become stale.
- Create a focused feature branch from the latest main. Never force-push, rewrite user commits, or push directly to main.
- Add tests for behavior changes. Run formatting, tests, lint, and platform builds that apply to the changed scope.
- Update status, roadmap, handoff, architecture docs, and ADRs in the same PR when project state or decisions change.
- Every change must be reviewed. The owner has authorized routine merge after review and all applicable required checks pass. Merge only green, reviewed PRs; otherwise fix or report the blocker. Never leave completed work accumulating in open PRs.
- After merge, verify merge state, main SHA, and post-merge CI. Update handoff metadata to the actual resulting main SHA in the same task or next small docs PR.
- Keep PRs small and independently reviewable. Include summary, risks, validation, and follow-up.

## Definition of done

A task is done only when code/docs exist in the repository, appropriate tests/checks have run and passed, limitations are recorded, the PR has been reviewed and merged when green, and the handoff/status documents accurately describe the resulting main branch.
