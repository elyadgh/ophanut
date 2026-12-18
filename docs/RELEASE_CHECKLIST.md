# Release checklist

Do not publish a release until applicable checks are complete and evidence is linked.

## Product and versioning
- [ ] Version and release notes reviewed.
- [ ] Supported OS/API/ABI matrix documented.
- [ ] Only implemented capabilities advertised.
- [ ] Known limitations and upgrade notes published.

## Build and tests
- [ ] Clean build from a tagged commit.
- [ ] Formatting and lint pass.
- [ ] Unit and integration tests pass.
- [ ] Android install and VPN service lifecycle tested on supported devices.
- [ ] Windows install, upgrade, and uninstall tested.
- [ ] Connect/disconnect/reconnect, sleep/resume, network change, and crash recovery tested.

## Networking safety
- [ ] No false Connected state.
- [ ] Route/DNS/firewall rollback tested.
- [ ] Stop and cancellation bounded and idempotent.
- [ ] No leaked engine processes, descriptors, or temporary files.
- [ ] Unsupported capabilities are not exposed as working.

## Supply chain and legal
- [ ] Dependency inventory and notices current.
- [ ] Engine binaries pinned and provenance verified.
- [ ] Artifact hashes recorded.
- [ ] No unauthorized reference-project branding/assets.
- [ ] Required source and license obligations satisfied.

## Security and privacy
- [ ] Secrets absent from repository and artifacts.
- [ ] Logs and diagnostics redacted.
- [ ] Telemetry documented and consented.
- [ ] Update signature and artifact verification tested.
- [ ] Rollback and key rotation documented.
- [ ] Threat review and open risks published.

## Distribution
- [ ] Android signing identity matches prior release.
- [ ] Windows installer signing verified where configured.
- [ ] Artifacts uploaded and independently downloaded/verified.
- [ ] Checksums and release notes published.
- [ ] Staged rollout and rollback owner identified.
