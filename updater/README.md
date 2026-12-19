# OPHANUT updater adapters

This crate contains the first concrete implementation of the Alpha A2 adapter boundary. It is intentionally separate from `ophanut-core`, which remains free of networking, filesystem, and third-party runtime dependencies.

## Implemented

- `HttpIpdenySource`: blocking HTTPS client pinned to the two exact IPdeny Iran zone URLs. TLS is required, redirects are disabled, connect timeout is 10 seconds, total request timeout is 30 seconds, response bytes are capped while streaming, and at least 500 ms elapses between completed source requests.
- `RealSha256`: SHA-256 over the normalized canonical CIDR payload using the RustCrypto `sha2` implementation.
- `FileDatasetStore`: immutable version-named snapshots. It takes an inter-process file lock, rejects version regressions and conflicting same-version writes, verifies the digest and parser round-trip before publication, flushes the temporary file, then renames it to a previously absent final name. Older snapshots are retained.
- `refresh_once`: one explicit refresh operation, serialized across processes that share the same store directory by a dedicated refresh lock. The caller supplies a valid UTC timestamp and sortable dataset version. Scheduling, retries, and policy remain in the owning application.

## Snapshot recovery model

The active snapshot is the highest-version valid immutable snapshot in the store directory. A crash before the final rename leaves only an ignored temporary file. A corrupt newest snapshot is skipped in favor of the previous valid snapshot. If snapshot files exist but none validate, `load_latest` returns a corruption error rather than treating the store as empty.

The store does not overwrite or delete the previous snapshot. Directory syncing is best-effort on Unix; portable directory fsync is not available through the standard library on Windows. Power-loss guarantees therefore remain filesystem/platform-specific and require platform testing.

## Run

```bash
cargo test --manifest-path core/Cargo.toml
cargo test --manifest-path updater/Cargo.toml
cargo clippy --manifest-path updater/Cargo.toml --all-targets -- -D warnings
```

The updater library does not schedule refreshes or run automatically. No live IPdeny fetch, Windows/Android integration, OS routing, DNS enforcement, or usable VPN is claimed by this crate alone.
