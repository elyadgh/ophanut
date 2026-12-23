//! Concrete network, digest, and durable snapshot adapters for OPHANUT.
//!
//! Snapshots are immutable, version-named files. A fully written and verified
//! temporary file is atomically renamed into place; older snapshots are never
//! overwritten or deleted. The highest valid version is the active dataset.

use fs2::FileExt;
use ophanut_core::ip_dataset::{
    refresh_ipdeny_dataset, CidrDataset, DatasetBuildMetadata, DatasetRefreshError, DatasetSource,
    DatasetSourceResponse, DatasetStore, Sha256Provider, DATASET_HEADER, IPDENY_IPV4_URL,
    IPDENY_IPV6_URL, MAX_DATASET_BYTES,
};
use reqwest::blocking::Client;
use reqwest::header::{ACCEPT, CONTENT_TYPE};
use reqwest::redirect::Policy;
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const MIN_REQUEST_SPACING: Duration = Duration::from_millis(500);
const SNAPSHOT_PREFIX: &str = "snapshot-";
const SNAPSHOT_SUFFIX: &str = ".ophanut";
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
pub enum HttpSourceError {
    UnsupportedUrl,
    Client(reqwest::Error),
    BodyTooLarge,
    Read(io::Error),
}

impl HttpSourceError {
    fn from_response_read(error: io::Error) -> Self {
        if error.kind() == io::ErrorKind::InvalidData {
            Self::BodyTooLarge
        } else {
            Self::Read(error)
        }
    }
}

/// IPdeny-only HTTPS client. Redirects are disabled rather than followed, so
/// even same-host path changes cannot silently substitute another country.
pub struct HttpIpdenySource {
    client: Client,
    last_request_finished: Option<Instant>,
}

impl HttpIpdenySource {
    pub fn new() -> Result<Self, reqwest::Error> {
        let client = Client::builder()
            .https_only(true)
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(REQUEST_TIMEOUT)
            .redirect(Policy::none())
            .build()?;
        Ok(Self {
            client,
            last_request_finished: None,
        })
    }

    fn fetch_once(
        &self,
        url: &'static str,
        max_bytes: usize,
    ) -> Result<DatasetSourceResponse, HttpSourceError> {
        if url != IPDENY_IPV4_URL && url != IPDENY_IPV6_URL {
            return Err(HttpSourceError::UnsupportedUrl);
        }

        let mut response = self
            .client
            .get(url)
            .header(ACCEPT, "text/plain")
            .header("User-Agent", "OPHANUT-updater/0.1")
            .send()
            .map_err(HttpSourceError::Client)?;

        let status_code = response.status().as_u16();
        let final_url = response.url().as_str().to_owned();
        let content_type = response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_owned();

        if response
            .content_length()
            .is_some_and(|length| length > max_bytes as u64)
        {
            return Err(HttpSourceError::BodyTooLarge);
        }

        let body =
            read_limited(&mut response, max_bytes).map_err(HttpSourceError::from_response_read)?;

        Ok(DatasetSourceResponse {
            final_url,
            status_code,
            content_type,
            body,
        })
    }
}

impl DatasetSource for HttpIpdenySource {
    type Error = HttpSourceError;

    fn fetch(
        &mut self,
        url: &'static str,
        max_bytes: usize,
    ) -> Result<DatasetSourceResponse, Self::Error> {
        if let Some(last_finished) = self.last_request_finished {
            let elapsed = last_finished.elapsed();
            if elapsed < MIN_REQUEST_SPACING {
                thread::sleep(MIN_REQUEST_SPACING - elapsed);
            }
        }

        let result = self.fetch_once(url, max_bytes);
        self.last_request_finished = Some(Instant::now());
        result
    }
}

fn read_limited(reader: &mut impl Read, max_bytes: usize) -> io::Result<Vec<u8>> {
    let limit = u64::try_from(max_bytes)
        .unwrap_or(u64::MAX)
        .saturating_add(1);
    let mut body = Vec::with_capacity(max_bytes.min(64 * 1024));
    reader.take(limit).read_to_end(&mut body)?;
    if body.len() > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "response body exceeds limit",
        ));
    }
    Ok(body)
}

#[derive(Debug, Default, Clone, Copy)]
pub struct RealSha256;

impl Sha256Provider for RealSha256 {
    fn sha256_hex(&self, payload: &[u8]) -> String {
        format!("{:x}", Sha256::digest(payload))
    }
}

#[derive(Debug)]
pub enum FileStoreError {
    Io {
        operation: &'static str,
        source: io::Error,
    },
    InvalidCandidate,
    DigestMismatch,
    CorruptSnapshot,
    VersionRegression,
    VersionCollision,
    SnapshotTooLarge,
}

impl FileStoreError {
    fn io(operation: &'static str, source: io::Error) -> Self {
        Self::Io { operation, source }
    }
}

pub struct FileDatasetStore {
    root: PathBuf,
}

#[derive(Debug)]
pub enum RefreshOnceError {
    Setup(io::Error),
    Client(reqwest::Error),
    Refresh(DatasetRefreshError<HttpSourceError, FileStoreError>),
}

/// Run one explicit, cross-process-serialized refresh attempt using the
/// concrete HTTPS, SHA-256, and filesystem adapters. Scheduling and retries
/// belong to the owning application.
pub fn refresh_once(
    store_root: impl Into<PathBuf>,
    build: DatasetBuildMetadata,
) -> Result<CidrDataset, RefreshOnceError> {
    let store_root = store_root.into();
    fs::create_dir_all(&store_root).map_err(RefreshOnceError::Setup)?;
    let refresh_lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(store_root.join(".refresh.lock"))
        .map_err(RefreshOnceError::Setup)?;
    FileExt::lock_exclusive(&refresh_lock).map_err(RefreshOnceError::Setup)?;

    let mut source = HttpIpdenySource::new().map_err(RefreshOnceError::Client)?;
    let mut store = FileDatasetStore::new(store_root);
    let result = refresh_ipdeny_dataset(&mut source, &RealSha256, &mut store, build)
        .map_err(RefreshOnceError::Refresh);
    let _ = FileExt::unlock(&refresh_lock);
    result
}

impl FileDatasetStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Return the highest-version snapshot whose envelope parses and whose
    /// canonical source payload matches its recorded SHA-256 digest.
    pub fn load_latest(&self) -> Result<Option<CidrDataset>, FileStoreError> {
        fs::create_dir_all(&self.root)
            .map_err(|error| FileStoreError::io("create store directory", error))?;
        let lock = self.open_lock()?;
        FileExt::lock_shared(&lock)
            .map_err(|error| FileStoreError::io("lock dataset store for reading", error))?;
        let result = self.scan_latest_valid();
        let _ = FileExt::unlock(&lock);
        result
    }

    fn open_lock(&self) -> Result<File, FileStoreError> {
        OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(self.root.join(".store.lock"))
            .map_err(|error| FileStoreError::io("open dataset lock", error))
    }

    fn scan_latest_valid(&self) -> Result<Option<CidrDataset>, FileStoreError> {
        let entries = fs::read_dir(&self.root)
            .map_err(|error| FileStoreError::io("read store directory", error))?;
        let mut snapshots = Vec::new();

        for entry in entries {
            let entry = entry.map_err(|error| FileStoreError::io("read directory entry", error))?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if let Some(version) = snapshot_version(&name) {
                snapshots.push((version.to_owned(), entry.path()));
            }
        }

        snapshots.sort_by(|left, right| right.0.cmp(&left.0));
        let had_snapshots = !snapshots.is_empty();
        for (filename_version, path) in snapshots {
            if let Ok(dataset) = read_and_verify_snapshot(&path) {
                if dataset.metadata.version == filename_version {
                    return Ok(Some(dataset));
                }
            }
        }
        if had_snapshots {
            Err(FileStoreError::CorruptSnapshot)
        } else {
            Ok(None)
        }
    }

    fn highest_version_on_disk(&self) -> Result<Option<String>, FileStoreError> {
        let entries = fs::read_dir(&self.root)
            .map_err(|error| FileStoreError::io("read store directory", error))?;
        let mut highest: Option<String> = None;
        for entry in entries {
            let entry = entry.map_err(|error| FileStoreError::io("read directory entry", error))?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if let Some(version) = snapshot_version(&name) {
                if highest.as_deref().is_none_or(|current| version > current) {
                    highest = Some(version.to_owned());
                }
            }
        }
        Ok(highest)
    }
}

impl DatasetStore for FileDatasetStore {
    type Error = FileStoreError;

    fn replace_atomically(&mut self, candidate: CidrDataset) -> Result<(), Self::Error> {
        fs::create_dir_all(&self.root)
            .map_err(|error| FileStoreError::io("create store directory", error))?;
        let lock = self.open_lock()?;
        FileExt::lock_exclusive(&lock)
            .map_err(|error| FileStoreError::io("lock dataset store for writing", error))?;

        let result = self.replace_locked(candidate);
        let _ = FileExt::unlock(&lock);
        result
    }
}

impl FileDatasetStore {
    fn replace_locked(&self, candidate: CidrDataset) -> Result<(), FileStoreError> {
        verify_dataset(&candidate)?;
        let version = candidate.metadata.version.as_str();
        let target = self.root.join(snapshot_filename(version));

        if target.exists() {
            let existing =
                read_and_verify_snapshot(&target).map_err(|_| FileStoreError::CorruptSnapshot)?;
            if existing
                .metadata
                .source_sha256
                .eq_ignore_ascii_case(&candidate.metadata.source_sha256)
                && existing.source_payload == candidate.source_payload
            {
                return Ok(());
            }
            return Err(FileStoreError::VersionCollision);
        }

        if self
            .highest_version_on_disk()?
            .is_some_and(|highest| version <= highest.as_str())
        {
            return Err(FileStoreError::VersionRegression);
        }

        let envelope = render_envelope(&candidate)?;
        if envelope.len() > MAX_DATASET_BYTES {
            return Err(FileStoreError::SnapshotTooLarge);
        }

        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let temp_path = self
            .root
            .join(format!(".tmp-{version}-{}-{sequence}", std::process::id()));

        let write_result = (|| {
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temp_path)
                .map_err(|error| FileStoreError::io("create temporary snapshot", error))?;
            file.write_all(envelope.as_bytes())
                .map_err(|error| FileStoreError::io("write temporary snapshot", error))?;
            file.sync_all()
                .map_err(|error| FileStoreError::io("flush temporary snapshot", error))?;
            drop(file);

            let verified = read_and_verify_snapshot(&temp_path)?;
            if verified != candidate {
                return Err(FileStoreError::InvalidCandidate);
            }

            fs::rename(&temp_path, &target)
                .map_err(|error| FileStoreError::io("publish immutable snapshot", error))?;
            sync_directory_best_effort(&self.root);
            Ok(())
        })();

        if write_result.is_err() {
            let _ = fs::remove_file(&temp_path);
        }
        write_result
    }
}

fn snapshot_filename(version: &str) -> String {
    format!("{SNAPSHOT_PREFIX}{version}{SNAPSHOT_SUFFIX}")
}

fn snapshot_version(filename: &str) -> Option<&str> {
    let version = filename
        .strip_prefix(SNAPSHOT_PREFIX)?
        .strip_suffix(SNAPSHOT_SUFFIX)?;
    let bytes = version.as_bytes();
    if bytes.len() != 23
        || bytes[8] != b'T'
        || bytes[15] != b'Z'
        || bytes[16] != b'-'
        || !bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| matches!(index, 8 | 15 | 16) || byte.is_ascii_digit())
    {
        return None;
    }
    Some(version)
}

fn render_envelope(dataset: &CidrDataset) -> Result<String, FileStoreError> {
    let payload = std::str::from_utf8(&dataset.source_payload)
        .map_err(|_| FileStoreError::InvalidCandidate)?;
    let metadata = &dataset.metadata;
    Ok(format!(
        "{DATASET_HEADER}\n# version={}\n# country={}\n# source_ipv4_url={}\n# source_ipv6_url={}\n# source_license={}\n# retrieved_at={}\n# source_sha256={}\n{}\n",
        metadata.version,
        metadata.country_code,
        metadata.source_ipv4_url,
        metadata.source_ipv6_url,
        metadata.source_license,
        metadata.retrieved_at,
        metadata.source_sha256,
        payload
    ))
}

fn read_and_verify_snapshot(path: &Path) -> Result<CidrDataset, FileStoreError> {
    let file = File::open(path).map_err(|error| FileStoreError::io("open snapshot", error))?;
    let mut bytes = Vec::new();
    file.take((MAX_DATASET_BYTES as u64).saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|error| FileStoreError::io("read snapshot", error))?;
    if bytes.len() > MAX_DATASET_BYTES {
        return Err(FileStoreError::SnapshotTooLarge);
    }
    let text = std::str::from_utf8(&bytes).map_err(|_| FileStoreError::InvalidCandidate)?;
    let dataset = CidrDataset::parse(text).map_err(|_| FileStoreError::InvalidCandidate)?;
    verify_dataset(&dataset)?;
    Ok(dataset)
}

fn verify_dataset(dataset: &CidrDataset) -> Result<(), FileStoreError> {
    if dataset.overlap_report.overlapping_prefix_count > 0 {
        return Err(FileStoreError::InvalidCandidate);
    }
    let actual = RealSha256.sha256_hex(&dataset.source_payload);
    if !actual.eq_ignore_ascii_case(&dataset.metadata.source_sha256) {
        return Err(FileStoreError::DigestMismatch);
    }
    let envelope = render_envelope(dataset)?;
    let parsed = CidrDataset::parse(&envelope).map_err(|_| FileStoreError::InvalidCandidate)?;
    if parsed != *dataset {
        return Err(FileStoreError::InvalidCandidate);
    }
    Ok(())
}

#[cfg(unix)]
fn sync_directory_best_effort(path: &Path) {
    if let Ok(directory) = File::open(path) {
        let _ = directory.sync_all();
    }
}

#[cfg(not(unix))]
fn sync_directory_best_effort(_path: &Path) {
    // Windows does not expose portable directory fsync through std. Snapshot
    // publication still uses same-directory rename to a previously absent name.
}

#[cfg(test)]
mod tests {
    use super::*;
    use ophanut_core::ip_dataset::CidrDataset;
    use std::io::Cursor;

    #[test]
    fn sha256_matches_standard_known_vector() {
        assert_eq!(
            RealSha256.sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn bounded_reader_rejects_body_over_limit() {
        let mut input = Cursor::new(b"12345");
        assert_eq!(
            read_limited(&mut input, 4).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn source_rejects_any_url_except_the_two_pinned_ipdeny_files() {
        let source = HttpIpdenySource::new().unwrap();
        assert!(matches!(
            source.fetch_once("https://www.ipdeny.com/other.zone", 100),
            Err(HttpSourceError::UnsupportedUrl)
        ));
    }

    fn candidate(version: &str, payload: &str) -> CidrDataset {
        let digest = RealSha256.sha256_hex(payload.as_bytes());
        let envelope = format!(
            "{DATASET_HEADER}\n# version={version}\n# country=IR\n# source_ipv4_url={IPDENY_IPV4_URL}\n# source_ipv6_url={IPDENY_IPV6_URL}\n# source_license=IPdeny zone data; preserve IPdeny-Copyrights.txt\n# retrieved_at=2026-12-19T13:00:00Z\n# source_sha256={digest}\n{payload}\n"
        );
        CidrDataset::parse(&envelope).unwrap()
    }

    #[test]
    fn file_store_rejects_overlapping_candidate() {
        let directory = tempfile::tempdir().unwrap();
        let mut store = FileDatasetStore::new(directory.path());
        let overlapping = candidate(
            "20261219T130000Z-000001",
            "192.0.2.0/24\n192.0.2.0/25\n2001:db8::/32",
        );
        assert!(matches!(
            store.replace_atomically(overlapping),
            Err(FileStoreError::InvalidCandidate)
        ));
        assert_eq!(store.load_latest().unwrap(), None);
    }

    #[test]
    fn file_store_publishes_and_loads_verified_immutable_snapshot() {
        let directory = tempfile::tempdir().unwrap();
        let mut store = FileDatasetStore::new(directory.path());
        let first = candidate("20261219T130000Z-000001", "192.0.2.0/24\n2001:db8::/32");
        store.replace_atomically(first.clone()).unwrap();
        assert_eq!(store.load_latest().unwrap(), Some(first));
    }

    #[test]
    fn file_store_rejects_version_regression_and_keeps_last_good() {
        let directory = tempfile::tempdir().unwrap();
        let mut store = FileDatasetStore::new(directory.path());
        let first = candidate("20261219T130000Z-000002", "192.0.2.0/24\n2001:db8::/32");
        let older = candidate("20261219T130000Z-000001", "192.0.3.0/24\n2001:db9::/32");
        store.replace_atomically(first.clone()).unwrap();
        assert!(matches!(
            store.replace_atomically(older),
            Err(FileStoreError::VersionRegression)
        ));
        assert_eq!(store.load_latest().unwrap(), Some(first));
    }

    #[test]
    fn file_store_is_idempotent_for_same_version_and_digest() {
        let directory = tempfile::tempdir().unwrap();
        let mut store = FileDatasetStore::new(directory.path());
        let first = candidate("20261219T130000Z-000001", "192.0.2.0/24\n2001:db8::/32");
        store.replace_atomically(first.clone()).unwrap();
        store.replace_atomically(first.clone()).unwrap();
        assert_eq!(store.load_latest().unwrap(), Some(first));
    }

    #[test]
    fn file_store_reports_corruption_when_no_valid_snapshot_remains() {
        let directory = tempfile::tempdir().unwrap();
        let mut store = FileDatasetStore::new(directory.path());
        let first = candidate("20261219T130000Z-000001", "192.0.2.0/24\n2001:db8::/32");
        store.replace_atomically(first).unwrap();

        let path = directory
            .path()
            .join(snapshot_filename("20261219T130000Z-000001"));
        fs::write(path, b"corrupted").unwrap();

        assert!(matches!(
            store.load_latest(),
            Err(FileStoreError::CorruptSnapshot)
        ));
    }

    #[test]
    fn concurrent_writers_preserve_the_highest_valid_version() {
        use std::sync::{Arc, Barrier};

        let directory = tempfile::tempdir().unwrap();
        let versions = [
            ("20261219T130000Z-000001", "192.0.2.0/24\\n2001:db8::/32"),
            ("20261219T130000Z-000002", "192.0.3.0/24\\n2001:db9::/32"),
            ("20261219T130000Z-000003", "192.0.4.0/24\\n2001:db10::/32"),
            ("20261219T130000Z-000004", "192.0.5.0/24\\n2001:db11::/32"),
        ];
        let barrier = Arc::new(Barrier::new(versions.len()));
        let mut writers = Vec::new();

        for (version, payload) in versions {
            let root = directory.path().to_path_buf();
            let candidate = candidate(version, payload);
            let barrier = Arc::clone(&barrier);
            writers.push(std::thread::spawn(move || {
                let mut store = FileDatasetStore::new(root);
                barrier.wait();
                store.replace_atomically(candidate)
            }));
        }

        for writer in writers {
            match writer.join().unwrap() {
                Ok(()) | Err(FileStoreError::VersionRegression) => {}
                Err(error) => panic!("unexpected concurrent writer error: {error:?}"),
            }
        }

        let latest = FileDatasetStore::new(directory.path())
            .load_latest()
            .unwrap()
            .expect("at least one writer must publish a valid snapshot");
        assert_eq!(latest.metadata.version, versions[3].0);
        assert_eq!(latest.source_payload.as_slice(), versions[3].1.as_bytes());
    }

    #[test]
    fn file_store_falls_back_to_previous_valid_snapshot_if_latest_is_corrupt() {
        let directory = tempfile::tempdir().unwrap();
        let mut store = FileDatasetStore::new(directory.path());
        let first = candidate("20261219T130000Z-000001", "192.0.2.0/24\n2001:db8::/32");
        let second = candidate("20261219T130000Z-000002", "192.0.3.0/24\n2001:db9::/32");
        store.replace_atomically(first.clone()).unwrap();
        store.replace_atomically(second).unwrap();

        let latest_path = directory
            .path()
            .join(snapshot_filename("20261219T130000Z-000002"));
        fs::write(latest_path, b"corrupted").unwrap();

        assert_eq!(store.load_latest().unwrap(), Some(first));
    }
}
