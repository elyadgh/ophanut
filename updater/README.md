# OPHANUT updater adapters

This crate contains the concrete implementation of the Alpha A2 adapter boundary. It is intentionally separate from `ophanut-core`, which remains free of networking, filesystem, and third-party runtime dependencies.

## Implemented

- `HttpIpdenySource`: blocking HTTPS client pinned to the two exact IPdeny Iran zone URLs. TLS is required, redirects are disabled, connect timeout is 10 seconds, total request timeout is 30 seconds, response bytes are capped while streaming, and at least 500 ms elapses between completed source requests.
- `RealSha256`: SHA-256 over the normalized canonical CIDR payload using the RustCrypto `sha2` implementation.
- `FileDatasetStore`: immutable version-named snapshots. It takes an inter-process file lock, rejects version regressions and conflicting same-version writes, verifies the digest and parser round-trip before publication, flushes the temporary file, then renames it to a previously absent final name. Older snapshots are retained.
- `refresh_once`: one explicit refresh operation, serialized across processes that share the same store directory by a dedicated refresh lock. The caller supplies a valid UTC timestamp and sortable dataset version. Scheduling, retries, and policy remain in the owning application.
- `ophanut-updater` CLI: explicit `refresh` and `status` commands, plus `--help` / `-h` usage output.

## CLI usage

Build the tool:

```bash
cargo build --release --manifest-path updater/Cargo.toml --bin ophanut-updater
```

Show usage:

```bash
cargo run --release --manifest-path updater/Cargo.toml --bin ophanut-updater -- --help
```

Inspect the current accepted snapshot:

```bash
cargo run --release --manifest-path updater/Cargo.toml --bin ophanut-updater -- status ./ophanut-data
```

Perform one explicit refresh (version must be sortable UTC form `YYYYMMDDTHHMMSSZ-NNNNNN`):

```bash
cargo run --release --manifest-path updater/Cargo.toml --bin ophanut-updater -- refresh ./ophanut-data 20261220T120000Z-000001 2026-12-20T12:00:00Z
```

The command downloads the two pinned IPdeny zone files, validates both as a single candidate, computes SHA-256, and publishes only after all checks pass. If validation or storage fails, the previous accepted snapshot remains in place. Choose the version and retrieval timestamp from the actual run; do not reuse the example values.

Argument parsing is covered by unit tests for help aliases, required arguments, extra arguments, and unknown commands. The refresh operation itself still depends on the live upstream service and is not exercised by these parser tests.

## Snapshot recovery model

The active snapshot is the highest-version valid immutable snapshot in the store directory. A crash before the final rename leaves only an ignored temporary file. A corrupt newest snapshot is skipped in favor of the previous valid snapshot. If snapshot files exist but none validate, `load_latest` returns a corruption error rather than treating the store as empty.

The store does not overwrite or delete the previous snapshot. Directory syncing is best-effort on Unix; portable directory fsync is not available through the standard library on Windows. Power-loss guarantees therefore remain filesystem/platform-specific and require platform testing.

## Tests

```bash
cargo test --manifest-path core/Cargo.toml
cargo test --manifest-path updater/Cargo.toml
cargo clippy --manifest-path updater/Cargo.toml --all-targets -- -D warnings
```

The CLI does not schedule refreshes or run automatically. A successful download is not proof that IPdeny's data is complete or current; review the printed prefix, duplicate, and overlap counts before promoting a dataset into routing policy. No OS routing, DNS enforcement, or usable VPN is claimed by this crate alone.
