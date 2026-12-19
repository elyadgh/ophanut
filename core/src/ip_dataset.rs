//! Versioned, source-attributed IP prefix datasets.
//!
//! Parsing and validation are platform-neutral. Network fetching, digest
//! verification, durable storage, and atomic file replacement belong to the
//! platform/update adapter. A DatasetStore implementation MUST preserve its
//! previous last-known-good snapshot if replace_atomically returns an error.

use crate::smart_router::{CidrError, IpCidr};
use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

pub const DATASET_HEADER: &str = "OPHANUT-CIDR-DATASET v1";
pub const MAX_DATASET_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_SOURCE_FILE_BYTES: usize = 4 * 1024 * 1024;
pub const IPDENY_IPV4_URL: &str = "https://www.ipdeny.com/ipblocks/data/countries/ir.zone";
pub const IPDENY_IPV6_URL: &str = "https://www.ipdeny.com/ipv6/ipaddresses/blocks/ir.zone";
pub const MAX_PREFIX_LINES: usize = 100_000;
pub const MAX_OVERLAP_EXAMPLES: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetMetadata {
    pub version: String,
    pub country_code: String,
    pub source_ipv4_url: String,
    pub source_ipv6_url: String,
    pub source_license: String,
    pub retrieved_at: String,
    /// SHA-256 of canonical CIDR lines in input order, newline-separated
    /// without a trailing newline. It is a content identity/read-back
    /// integrity value, not a signature or proof of upstream origin.
    pub source_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrefixOverlap {
    pub earlier: String,
    pub later: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OverlapReport {
    /// Number of unique prefixes that overlap at least one earlier prefix.
    /// This is a prefix count, not the total number of overlapping pairs.
    pub overlapping_prefix_count: usize,
    pub examples: Vec<PrefixOverlap>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CidrDataset {
    pub metadata: DatasetMetadata,
    pub prefixes: Vec<IpCidr>,
    /// Canonical CIDR lines in input order, newline-separated without a
    /// trailing newline. source_sha256 identifies this normalized payload.
    pub source_payload: Vec<u8>,
    pub duplicate_count: usize,
    pub overlap_report: OverlapReport,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatasetParseError {
    TooLarge,
    TooManyPrefixLines,
    MissingOrInvalidHeader,
    UnsupportedMetadataKey(String),
    DuplicateMetadataKey(String),
    MissingMetadata(&'static str),
    InvalidVersion,
    InvalidCountryCode,
    InvalidSourceUrl,
    InvalidTimestamp,
    InvalidSha256,
    InvalidPrefix { line: usize },
    InvalidCidr { line: usize, error: CidrError },
    EmptyDataset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AddressFamily {
    V4,
    V6,
}

#[derive(Debug, Clone, Copy)]
struct Interval {
    family: AddressFamily,
    start: u128,
    end: u128,
    cidr_index: usize,
}

impl CidrDataset {
    /// Parse a complete v1 dataset envelope. Duplicate prefixes are
    /// canonicalized and counted; overlaps are reported rather than silently
    /// removed because an overlap can reveal conflicting upstream data.
    pub fn parse(input: &str) -> Result<Self, DatasetParseError> {
        if input.len() > MAX_DATASET_BYTES {
            return Err(DatasetParseError::TooLarge);
        }

        let mut lines = input.lines().enumerate();
        let header = lines
            .find(|(_, line)| !line.trim().is_empty())
            .map(|(_, line)| line.trim());
        if header != Some(DATASET_HEADER) {
            return Err(DatasetParseError::MissingOrInvalidHeader);
        }

        let mut version = None;
        let mut country_code = None;
        let mut source_ipv4_url = None;
        let mut source_ipv6_url = None;
        let mut source_license = None;
        let mut retrieved_at = None;
        let mut source_sha256 = None;
        let mut seen_metadata = BTreeSet::new();
        let mut prefixes = Vec::new();
        let mut source_lines = Vec::new();
        let mut unique = BTreeSet::new();
        let mut duplicate_count = 0usize;
        let mut prefix_line_count = 0usize;

        for (zero_based_line, raw_line) in lines {
            let line_number = zero_based_line + 1;
            let line = raw_line.trim();
            if line.is_empty() {
                continue;
            }

            if let Some(comment) = line.strip_prefix('#') {
                let comment = comment.trim();
                if let Some((key, value)) = comment.split_once('=') {
                    let value = value.trim().to_owned();
                    let key = key.trim();
                    if !seen_metadata.insert(key.to_owned()) {
                        return Err(DatasetParseError::DuplicateMetadataKey(key.to_owned()));
                    }
                    match key {
                        "version" => version = Some(value),
                        "country" => country_code = Some(value),
                        "source_ipv4_url" => source_ipv4_url = Some(value),
                        "source_ipv6_url" => source_ipv6_url = Some(value),
                        "source_license" => source_license = Some(value),
                        "retrieved_at" => retrieved_at = Some(value),
                        "source_sha256" => source_sha256 = Some(value),
                        other => {
                            return Err(DatasetParseError::UnsupportedMetadataKey(other.to_owned()))
                        }
                    }
                }
                continue;
            }

            prefix_line_count += 1;
            if prefix_line_count > MAX_PREFIX_LINES {
                return Err(DatasetParseError::TooManyPrefixLines);
            }

            let cidr = parse_canonical_cidr(line)
                .map_err(|error| match error {
                    CidrError::PrefixOutOfRange => DatasetParseError::InvalidCidr {
                        line: line_number,
                        error,
                    },
                })?
                .ok_or(DatasetParseError::InvalidPrefix { line: line_number })?;

            let canonical = format!("{}/{}", cidr.network(), cidr.prefix());
            source_lines.push(canonical.clone());
            if !unique.insert(canonical) {
                duplicate_count += 1;
            } else {
                prefixes.push(cidr);
            }
        }

        if prefixes.is_empty() {
            return Err(DatasetParseError::EmptyDataset);
        }

        let metadata = DatasetMetadata {
            version: required(version, "version")?,
            country_code: required(country_code, "country")?,
            source_ipv4_url: required(source_ipv4_url, "source_ipv4_url")?,
            source_ipv6_url: required(source_ipv6_url, "source_ipv6_url")?,
            source_license: required(source_license, "source_license")?,
            retrieved_at: required(retrieved_at, "retrieved_at")?,
            source_sha256: required(source_sha256, "source_sha256")?,
        };
        validate_metadata(&metadata)?;

        let overlap_report = find_overlaps(&prefixes);
        Ok(Self {
            metadata,
            prefixes,
            source_payload: source_lines.join("\n").into_bytes(),
            duplicate_count,
            overlap_report,
        })
    }
}

/// Persistence boundary for a platform adapter. Implementations must persist
/// candidate.source_payload and its metadata, recompute/verify source_sha256
/// on read-back, write to a temporary location, flush/validate, then atomically
/// swap the active snapshot. Versions must be lexicographically sortable;
/// implementations must reject a version regression (unless the exact same
/// version+digest is an idempotent retry). On any error, the previous
/// last-known-good snapshot MUST remain active and readable.
pub trait DatasetStore {
    type Error;

    fn replace_atomically(&mut self, candidate: CidrDataset) -> Result<(), Self::Error>;
}

/// A successful HTTP response returned by a platform-specific source adapter.
/// The adapter must enforce TLS, deadlines, response streaming limits, and
/// redirect restrictions before returning this value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetSourceResponse {
    pub final_url: String,
    pub status_code: u16,
    pub content_type: String,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceFileKind {
    Ipv4,
    Ipv6,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceResponseError {
    UnexpectedStatus(u16),
    InvalidFinalUrl,
    InvalidContentType,
    EmptyBody,
    TooLarge,
}

pub trait DatasetSource {
    type Error;

    /// Fetch one URL. Implementations must use HTTPS, apply connect/read
    /// timeouts, cap bytes while streaming (not after unbounded buffering),
    /// and reject redirects outside www.ipdeny.com.
    /// Fetch one URL. Implementations must use HTTPS, apply connect/read
    /// timeouts, cap bytes while streaming (not after unbounded buffering),
    /// reject any redirect that changes the requested URL, and wait at least
    /// 500 ms between successive IPdeny zone downloads.
    fn fetch(
        &mut self,
        url: &'static str,
        max_bytes: usize,
    ) -> Result<DatasetSourceResponse, Self::Error>;
}

/// Platform adapters provide a reviewed SHA-256 implementation. The core
/// orchestrator records the digest of the normalized canonical CIDR payload;
/// this is an integrity identifier, not a signature or proof of origin.
pub trait Sha256Provider {
    fn sha256_hex(&self, payload: &[u8]) -> String;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetBuildMetadata {
    pub version: String,
    pub retrieved_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoneFileError {
    Empty,
    InvalidPrefix { line: usize },
    InvalidCidr { line: usize, error: CidrError },
    WrongAddressFamily { line: usize },
}

#[derive(Debug, PartialEq, Eq)]
pub enum DatasetRefreshError<FetchError, StoreError> {
    Fetch {
        family: SourceFileKind,
        error: FetchError,
    },
    InvalidResponse {
        family: SourceFileKind,
        error: SourceResponseError,
    },
    InvalidUtf8 {
        family: SourceFileKind,
    },
    InvalidZoneFile {
        family: SourceFileKind,
        error: ZoneFileError,
    },
    InvalidBuildMetadata,
    CombinedPayloadTooLarge,
    InvalidDigestOutput,
    Parse(DatasetParseError),
    UnexpectedOverlaps(OverlapReport),
    Storage(StoreError),
}

/// Fetch both IPdeny zone files, build and validate one versioned candidate,
/// reject unexpected overlaps, and only then ask the store to atomically
/// replace the active snapshot. The core performs no network or file I/O.
pub fn refresh_ipdeny_dataset<S, H, T>(
    source: &mut S,
    hasher: &H,
    store: &mut T,
    build: DatasetBuildMetadata,
) -> Result<CidrDataset, DatasetRefreshError<S::Error, T::Error>>
where
    S: DatasetSource,
    H: Sha256Provider,
    T: DatasetStore,
{
    if !is_valid_dataset_version(&build.version) || !is_utc_timestamp(&build.retrieved_at) {
        return Err(DatasetRefreshError::InvalidBuildMetadata);
    }

    let ipv4 = source
        .fetch(IPDENY_IPV4_URL, MAX_SOURCE_FILE_BYTES)
        .map_err(|error| DatasetRefreshError::Fetch {
            family: SourceFileKind::Ipv4,
            error,
        })?;
    validate_source_response(&ipv4, IPDENY_IPV4_URL, MAX_SOURCE_FILE_BYTES).map_err(|error| {
        DatasetRefreshError::InvalidResponse {
            family: SourceFileKind::Ipv4,
            error,
        }
    })?;

    let ipv6 = source
        .fetch(IPDENY_IPV6_URL, MAX_SOURCE_FILE_BYTES)
        .map_err(|error| DatasetRefreshError::Fetch {
            family: SourceFileKind::Ipv6,
            error,
        })?;
    validate_source_response(&ipv6, IPDENY_IPV6_URL, MAX_SOURCE_FILE_BYTES).map_err(|error| {
        DatasetRefreshError::InvalidResponse {
            family: SourceFileKind::Ipv6,
            error,
        }
    })?;

    let ipv4_text =
        std::str::from_utf8(&ipv4.body).map_err(|_| DatasetRefreshError::InvalidUtf8 {
            family: SourceFileKind::Ipv4,
        })?;
    let ipv6_text =
        std::str::from_utf8(&ipv6.body).map_err(|_| DatasetRefreshError::InvalidUtf8 {
            family: SourceFileKind::Ipv6,
        })?;

    let ipv4_lines = validate_zone_family(ipv4_text, SourceFileKind::Ipv4).map_err(|error| {
        DatasetRefreshError::InvalidZoneFile {
            family: SourceFileKind::Ipv4,
            error,
        }
    })?;
    let ipv6_lines = validate_zone_family(ipv6_text, SourceFileKind::Ipv6).map_err(|error| {
        DatasetRefreshError::InvalidZoneFile {
            family: SourceFileKind::Ipv6,
            error,
        }
    })?;

    let source_payload = format!("{ipv4_lines}\n{ipv6_lines}").into_bytes();
    if source_payload.len() > MAX_DATASET_BYTES {
        return Err(DatasetRefreshError::CombinedPayloadTooLarge);
    }

    let source_sha256 = hasher.sha256_hex(&source_payload);
    if !is_sha256_hex(&source_sha256) {
        return Err(DatasetRefreshError::InvalidDigestOutput);
    }

    let envelope = format!(
        "{DATASET_HEADER}\n# version={}\n# country=IR\n# source_ipv4_url={}\n# source_ipv6_url={}\n# source_license=IPdeny zone data; preserve IPdeny-Copyrights.txt\n# retrieved_at={}\n# source_sha256={}\n{}\n{}\n",
        build.version,
        IPDENY_IPV4_URL,
        IPDENY_IPV6_URL,
        build.retrieved_at,
        source_sha256,
        ipv4_lines,
        ipv6_lines
    );

    let candidate = CidrDataset::parse(&envelope).map_err(DatasetRefreshError::Parse)?;
    if candidate.overlap_report.overlapping_prefix_count > 0 {
        return Err(DatasetRefreshError::UnexpectedOverlaps(
            candidate.overlap_report,
        ));
    }

    store
        .replace_atomically(candidate.clone())
        .map_err(DatasetRefreshError::Storage)?;
    Ok(candidate)
}

fn validate_zone_family(text: &str, expected: SourceFileKind) -> Result<String, ZoneFileError> {
    let mut prefixes = Vec::new();
    for (index, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line_number = index + 1;
        let cidr = parse_canonical_cidr(line)
            .map_err(|error| ZoneFileError::InvalidCidr {
                line: line_number,
                error,
            })?
            .ok_or(ZoneFileError::InvalidPrefix { line: line_number })?;
        let family_matches = matches!(
            (expected, cidr.network()),
            (SourceFileKind::Ipv4, IpAddr::V4(_)) | (SourceFileKind::Ipv6, IpAddr::V6(_))
        );
        if !family_matches {
            return Err(ZoneFileError::WrongAddressFamily { line: line_number });
        }
        prefixes.push(format!("{}/{}", cidr.network(), cidr.prefix()));
    }
    if prefixes.is_empty() {
        return Err(ZoneFileError::Empty);
    }
    Ok(prefixes.join("\n"))
}

fn validate_source_response(
    response: &DatasetSourceResponse,
    requested_url: &str,
    max_bytes: usize,
) -> Result<(), SourceResponseError> {
    if response.status_code != 200 {
        return Err(SourceResponseError::UnexpectedStatus(response.status_code));
    }
    if response.final_url != requested_url || !requested_url.starts_with("https://www.ipdeny.com/")
    {
        return Err(SourceResponseError::InvalidFinalUrl);
    }
    let media_type = response
        .content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim();
    if !media_type.eq_ignore_ascii_case("text/plain") {
        return Err(SourceResponseError::InvalidContentType);
    }
    if response.body.is_empty() {
        return Err(SourceResponseError::EmptyBody);
    }
    if response.body.len() > max_bytes {
        return Err(SourceResponseError::TooLarge);
    }
    Ok(())
}

fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Parse first, then request one atomic store operation. Parse or storage
/// failure never mutates the store through this API.
pub fn refresh_dataset<S: DatasetStore>(
    store: &mut S,
    input: &str,
) -> Result<CidrDataset, RefreshError<S::Error>> {
    let candidate = CidrDataset::parse(input).map_err(RefreshError::Parse)?;
    store
        .replace_atomically(candidate.clone())
        .map_err(RefreshError::Storage)?;
    Ok(candidate)
}

#[derive(Debug, PartialEq, Eq)]
pub enum RefreshError<E> {
    Parse(DatasetParseError),
    Storage(E),
}

fn required(value: Option<String>, key: &'static str) -> Result<String, DatasetParseError> {
    value
        .filter(|value| !value.trim().is_empty())
        .ok_or(DatasetParseError::MissingMetadata(key))
}

fn validate_metadata(metadata: &DatasetMetadata) -> Result<(), DatasetParseError> {
    if !is_valid_dataset_version(&metadata.version) {
        return Err(DatasetParseError::InvalidVersion);
    }

    if metadata.country_code != "IR" {
        return Err(DatasetParseError::InvalidCountryCode);
    }

    if metadata.source_ipv4_url != IPDENY_IPV4_URL || metadata.source_ipv6_url != IPDENY_IPV6_URL {
        return Err(DatasetParseError::InvalidSourceUrl);
    }

    if !is_utc_timestamp(&metadata.retrieved_at) {
        return Err(DatasetParseError::InvalidTimestamp);
    }

    if metadata.source_sha256.len() != 64
        || !metadata
            .source_sha256
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(DatasetParseError::InvalidSha256);
    }

    Ok(())
}

fn is_valid_dataset_version(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 23
        || bytes[8] != b'T'
        || bytes[15] != b'Z'
        || bytes[16] != b'-'
        || !bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| matches!(index, 8 | 15 | 16) || byte.is_ascii_digit())
    {
        return false;
    }

    let timestamp = format!(
        "{}-{}-{}T{}:{}:{}Z",
        &value[0..4],
        &value[4..6],
        &value[6..8],
        &value[9..11],
        &value[11..13],
        &value[13..15]
    );
    is_utc_timestamp(&timestamp)
}

fn is_utc_timestamp(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 20
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
        || bytes[19] != b'Z'
        || !bytes.iter().enumerate().all(|(index, byte)| {
            matches!(index, 4 | 7 | 10 | 13 | 16 | 19) || byte.is_ascii_digit()
        })
    {
        return false;
    }

    let Ok(year) = value[0..4].parse::<u32>() else {
        return false;
    };
    let Ok(month) = value[5..7].parse::<u32>() else {
        return false;
    };
    let Ok(day) = value[8..10].parse::<u32>() else {
        return false;
    };
    let Ok(hour) = value[11..13].parse::<u32>() else {
        return false;
    };
    let Ok(minute) = value[14..16].parse::<u32>() else {
        return false;
    };
    let Ok(second) = value[17..19].parse::<u32>() else {
        return false;
    };

    let leap_year = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap_year => 29,
        2 => 28,
        _ => return false,
    };

    year > 0 && (1..=days_in_month).contains(&day) && hour <= 23 && minute <= 59 && second <= 59
}

fn parse_canonical_cidr(value: &str) -> Result<Option<IpCidr>, CidrError> {
    let Some((address_text, prefix_text)) = value.split_once('/') else {
        return Ok(None);
    };
    if prefix_text.contains('/') || address_text.trim().is_empty() {
        return Ok(None);
    }

    let Ok(address) = address_text.parse::<IpAddr>() else {
        return Ok(None);
    };
    let Ok(prefix) = prefix_text.parse::<u8>() else {
        return Ok(None);
    };

    let (canonical, max_prefix) = match address {
        IpAddr::V4(address) => {
            let value = u32::from(address);
            let max = 32;
            if prefix > max {
                return Err(CidrError::PrefixOutOfRange);
            }
            let mask = if prefix == 0 {
                0
            } else {
                u32::MAX << (max - prefix)
            };
            (IpAddr::V4(Ipv4Addr::from(value & mask)), max)
        }
        IpAddr::V6(address) => {
            let value = u128::from(address);
            let max = 128;
            if prefix > max {
                return Err(CidrError::PrefixOutOfRange);
            }
            let mask = if prefix == 0 {
                0
            } else {
                u128::MAX << (max - prefix)
            };
            (IpAddr::V6(Ipv6Addr::from(value & mask)), max)
        }
    };
    debug_assert!(prefix <= max_prefix);
    IpCidr::new(canonical, prefix).map(Some)
}

fn find_overlaps(prefixes: &[IpCidr]) -> OverlapReport {
    let mut intervals = prefixes
        .iter()
        .enumerate()
        .map(|(index, cidr)| {
            let (family, start, bits) = match cidr.network() {
                IpAddr::V4(address) => (AddressFamily::V4, u32::from(address) as u128, 32u8),
                IpAddr::V6(address) => (AddressFamily::V6, u128::from(address), 128u8),
            };
            let host_bits = bits - cidr.prefix();
            let size = if host_bits == 128 {
                u128::MAX
            } else if host_bits == 0 {
                0
            } else {
                (1u128 << host_bits) - 1
            };
            Interval {
                family,
                start,
                end: start.saturating_add(size),
                cidr_index: index,
            }
        })
        .collect::<Vec<_>>();

    intervals.sort_by_key(|interval| (interval.family as u8, interval.start, interval.end));

    let mut report = OverlapReport::default();
    let mut active_family = None;
    let mut max_end = 0u128;
    let mut max_end_index = 0usize;

    for interval in intervals {
        if active_family != Some(interval.family) {
            active_family = Some(interval.family);
            max_end = interval.end;
            max_end_index = interval.cidr_index;
            continue;
        }

        if interval.start <= max_end {
            report.overlapping_prefix_count += 1;
            if report.examples.len() < MAX_OVERLAP_EXAMPLES {
                report.examples.push(PrefixOverlap {
                    earlier: format!(
                        "{}/{}",
                        prefixes[max_end_index].network(),
                        prefixes[max_end_index].prefix()
                    ),
                    later: format!(
                        "{}/{}",
                        prefixes[interval.cidr_index].network(),
                        prefixes[interval.cidr_index].prefix()
                    ),
                });
            }
        }

        if interval.end > max_end {
            max_end = interval.end;
            max_end_index = interval.cidr_index;
        }
    }

    report
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str = "OPHANUT-CIDR-DATASET v1
# version=20261219T120000Z-000001
# country=IR
# source_ipv4_url=https://www.ipdeny.com/ipblocks/data/countries/ir.zone
# source_ipv6_url=https://www.ipdeny.com/ipv6/ipaddresses/blocks/ir.zone
# source_license=IPdeny zone data; preserve Copyrights.txt
# retrieved_at=2026-12-19T12:00:00Z
# source_sha256=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
192.0.2.17/24
2001:db8:1::1/48
";

    use std::collections::VecDeque;

    struct FakeSource {
        responses: VecDeque<Result<DatasetSourceResponse, &'static str>>,
        requested_urls: Vec<&'static str>,
    }

    impl DatasetSource for FakeSource {
        type Error = &'static str;

        fn fetch(
            &mut self,
            url: &'static str,
            _max_bytes: usize,
        ) -> Result<DatasetSourceResponse, Self::Error> {
            self.requested_urls.push(url);
            self.responses
                .pop_front()
                .unwrap_or(Err("missing response"))
        }
    }

    struct FakeHasher {
        output: String,
    }

    impl Sha256Provider for FakeHasher {
        fn sha256_hex(&self, _payload: &[u8]) -> String {
            self.output.clone()
        }
    }

    #[derive(Default)]
    struct MemoryStore {
        current: Option<CidrDataset>,
        fail_writes: bool,
    }

    impl DatasetStore for MemoryStore {
        type Error = &'static str;

        fn replace_atomically(&mut self, candidate: CidrDataset) -> Result<(), Self::Error> {
            if self.fail_writes {
                return Err("storage failure");
            }
            self.current = Some(candidate);
            Ok(())
        }
    }

    fn source_response(url: &str, body: &[u8]) -> DatasetSourceResponse {
        DatasetSourceResponse {
            final_url: url.to_owned(),
            status_code: 200,
            content_type: "text/plain; charset=utf-8".into(),
            body: body.to_vec(),
        }
    }

    fn fake_source(ipv4: &[u8], ipv6: &[u8]) -> FakeSource {
        FakeSource {
            responses: VecDeque::from([
                Ok(source_response(IPDENY_IPV4_URL, ipv4)),
                Ok(source_response(IPDENY_IPV6_URL, ipv6)),
            ]),
            requested_urls: Vec::new(),
        }
    }

    fn build_metadata() -> DatasetBuildMetadata {
        DatasetBuildMetadata {
            version: "20261219T130000Z-000002".into(),
            retrieved_at: "2026-12-19T13:00:00Z".into(),
        }
    }

    fn fake_hasher() -> FakeHasher {
        FakeHasher {
            output: "b".repeat(64),
        }
    }

    #[test]
    fn parses_both_families_and_canonicalizes_host_bits() {
        let dataset = CidrDataset::parse(VALID).unwrap();
        assert_eq!(dataset.prefixes.len(), 2);
        assert_eq!(dataset.prefixes[0].network().to_string(), "192.0.2.0");
        assert_eq!(dataset.prefixes[1].network().to_string(), "2001:db8:1::");
        assert_eq!(dataset.metadata.country_code, "IR");
    }

    #[test]
    fn rejects_non_sortable_dataset_version() {
        let input = VALID.replace("20261219T120000Z-000001", "2026-12-19.1");
        assert_eq!(
            CidrDataset::parse(&input),
            Err(DatasetParseError::InvalidVersion)
        );
    }

    #[test]
    fn rejects_wrong_or_missing_header() {
        assert_eq!(
            CidrDataset::parse("192.0.2.0/24\n"),
            Err(DatasetParseError::MissingOrInvalidHeader)
        );
    }

    #[test]
    fn rejects_invalid_prefix_and_address() {
        let invalid = VALID.replace("192.0.2.17/24", "192.0.2.0/33");
        assert!(matches!(
            CidrDataset::parse(&invalid),
            Err(DatasetParseError::InvalidCidr { .. })
        ));
        let invalid = VALID.replace("192.0.2.17/24", "not-an-ip/24");
        assert!(matches!(
            CidrDataset::parse(&invalid),
            Err(DatasetParseError::InvalidPrefix { .. })
        ));
    }

    #[test]
    fn deduplicates_canonical_prefixes_and_reports_count() {
        let input = VALID.replace("192.0.2.17/24", "192.0.2.17/24\n192.0.2.99/24");
        let dataset = CidrDataset::parse(&input).unwrap();
        assert_eq!(dataset.prefixes.len(), 2);
        assert_eq!(dataset.duplicate_count, 1);
    }

    #[test]
    fn reports_overlapping_prefixes() {
        let input = VALID.replace("192.0.2.17/24", "192.0.2.0/24\n192.0.2.0/25");
        let dataset = CidrDataset::parse(&input).unwrap();
        assert_eq!(dataset.overlap_report.overlapping_prefix_count, 1);
        assert_eq!(dataset.overlap_report.examples.len(), 1);
    }

    #[test]
    fn rejects_non_ipdeny_source_url() {
        let input = VALID.replace(
            "https://www.ipdeny.com/ipblocks/data/countries/ir.zone",
            "https://example.com/ir.zone",
        );
        assert_eq!(
            CidrDataset::parse(&input),
            Err(DatasetParseError::InvalidSourceUrl)
        );
    }

    #[test]
    fn rejects_malformed_sha256() {
        let input = VALID.replace(
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "xyz",
        );
        assert_eq!(
            CidrDataset::parse(&input),
            Err(DatasetParseError::InvalidSha256)
        );
    }

    #[test]
    fn rejects_duplicate_metadata_keys() {
        let input = VALID.replace("# country=IR", "# country=IR\n# country=US");
        assert_eq!(
            CidrDataset::parse(&input),
            Err(DatasetParseError::DuplicateMetadataKey("country".into()))
        );
    }

    #[test]
    fn rejects_impossible_calendar_timestamp() {
        let input = VALID.replace("2026-12-19T12:00:00Z", "2026-19-44T12:00:00Z");
        assert_eq!(
            CidrDataset::parse(&input),
            Err(DatasetParseError::InvalidTimestamp)
        );
    }

    #[test]
    fn rejects_invalid_timestamp() {
        let input = VALID.replace("2026-12-19T12:00:00Z", "yesterday");
        assert_eq!(
            CidrDataset::parse(&input),
            Err(DatasetParseError::InvalidTimestamp)
        );
    }

    #[test]
    fn rejects_empty_dataset() {
        let input = VALID
            .lines()
            .filter(|line| line.starts_with("OPHANUT-") || line.starts_with('#'))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(
            CidrDataset::parse(&input),
            Err(DatasetParseError::EmptyDataset)
        );
    }

    #[test]
    fn rejects_dataset_over_byte_limit() {
        let input = format!("{}{}", VALID, " ".repeat(MAX_DATASET_BYTES));
        assert_eq!(CidrDataset::parse(&input), Err(DatasetParseError::TooLarge));
    }

    #[test]
    fn rejects_dataset_over_prefix_line_limit() {
        let mut input = VALID.lines().take(7).collect::<Vec<_>>().join("\n");
        input.push('\n');
        for _ in 0..=MAX_PREFIX_LINES {
            input.push_str("192.0.2.0/24\n");
        }
        assert_eq!(
            CidrDataset::parse(&input),
            Err(DatasetParseError::TooManyPrefixLines)
        );
    }

    #[test]
    fn refresh_preserves_last_known_good_when_atomic_store_fails() {
        struct MemoryStore {
            current: Option<CidrDataset>,
            fail_writes: bool,
        }
        impl DatasetStore for MemoryStore {
            type Error = ();
            fn replace_atomically(&mut self, candidate: CidrDataset) -> Result<(), Self::Error> {
                if self.fail_writes {
                    return Err(());
                }
                self.current = Some(candidate);
                Ok(())
            }
        }

        let previous = CidrDataset::parse(VALID).unwrap();
        let mut store = MemoryStore {
            current: Some(previous.clone()),
            fail_writes: true,
        };
        assert_eq!(
            refresh_dataset(&mut store, VALID),
            Err(RefreshError::Storage(()))
        );
        assert_eq!(store.current, Some(previous));
    }

    #[test]
    fn refresh_pipeline_fetches_both_families_and_commits_valid_candidate() {
        let mut source = fake_source(b"192.0.2.17/24\n", b"2001:db8::1/32\n");
        let mut store = MemoryStore::default();
        let dataset =
            refresh_ipdeny_dataset(&mut source, &fake_hasher(), &mut store, build_metadata())
                .unwrap();

        assert_eq!(dataset.prefixes.len(), 2);
        assert_eq!(dataset.metadata.source_ipv4_url, IPDENY_IPV4_URL);
        assert_eq!(dataset.metadata.source_ipv6_url, IPDENY_IPV6_URL);
        let expected_payload = b"192.0.2.0/24\n2001:db8::/32".to_vec();
        assert_eq!(dataset.source_payload, expected_payload);
        assert_eq!(
            source.requested_urls,
            vec![IPDENY_IPV4_URL, IPDENY_IPV6_URL]
        );
        assert_eq!(store.current, Some(dataset));
    }

    #[test]
    fn refresh_pipeline_rejects_wrong_address_family_in_source_file() {
        let mut source = fake_source(b"2001:db8::/32\n", b"2001:db8:1::/48\n");
        let mut store = MemoryStore::default();

        assert_eq!(
            refresh_ipdeny_dataset(&mut source, &fake_hasher(), &mut store, build_metadata()),
            Err(DatasetRefreshError::InvalidZoneFile {
                family: SourceFileKind::Ipv4,
                error: ZoneFileError::WrongAddressFamily { line: 1 }
            })
        );
        assert!(store.current.is_none());
    }

    #[test]
    fn refresh_pipeline_rejects_empty_family_file() {
        let mut source = fake_source(b"\n# no IPv4 prefixes\n", b"2001:db8::/32\n");
        let mut store = MemoryStore::default();

        assert_eq!(
            refresh_ipdeny_dataset(&mut source, &fake_hasher(), &mut store, build_metadata()),
            Err(DatasetRefreshError::InvalidZoneFile {
                family: SourceFileKind::Ipv4,
                error: ZoneFileError::Empty
            })
        );
    }

    #[test]
    fn refresh_pipeline_rejects_wrong_content_type() {
        let mut source = fake_source(b"192.0.2.0/24\n", b"2001:db8::/32\n");
        source.responses[0].as_mut().unwrap().content_type = "application/json".into();
        let mut store = MemoryStore::default();

        assert_eq!(
            refresh_ipdeny_dataset(&mut source, &fake_hasher(), &mut store, build_metadata()),
            Err(DatasetRefreshError::InvalidResponse {
                family: SourceFileKind::Ipv4,
                error: SourceResponseError::InvalidContentType
            })
        );
    }

    #[test]
    fn refresh_pipeline_rejects_cross_host_redirect() {
        let mut source = fake_source(b"192.0.2.0/24\n", b"2001:db8::/32\n");
        source.responses[0].as_mut().unwrap().final_url = "https://evil.example/ir.zone".into();
        let mut store = MemoryStore::default();

        assert_eq!(
            refresh_ipdeny_dataset(&mut source, &fake_hasher(), &mut store, build_metadata()),
            Err(DatasetRefreshError::InvalidResponse {
                family: SourceFileKind::Ipv4,
                error: SourceResponseError::InvalidFinalUrl
            })
        );
        assert!(store.current.is_none());
    }

    #[test]
    fn refresh_pipeline_rejects_same_host_redirect_to_different_zone() {
        let mut source = fake_source(b"192.0.2.0/24\n", b"2001:db8::/32\n");
        source.responses[0].as_mut().unwrap().final_url =
            "https://www.ipdeny.com/ipblocks/data/countries/us.zone".into();
        let mut store = MemoryStore::default();

        assert_eq!(
            refresh_ipdeny_dataset(&mut source, &fake_hasher(), &mut store, build_metadata()),
            Err(DatasetRefreshError::InvalidResponse {
                family: SourceFileKind::Ipv4,
                error: SourceResponseError::InvalidFinalUrl
            })
        );
    }

    #[test]
    fn refresh_pipeline_preserves_store_when_ipv6_fetch_fails() {
        let previous = CidrDataset::parse(VALID).unwrap();
        let mut store = MemoryStore {
            current: Some(previous.clone()),
            fail_writes: false,
        };
        let mut source = FakeSource {
            responses: VecDeque::from([
                Ok(source_response(IPDENY_IPV4_URL, b"192.0.2.0/24\n")),
                Err("IPv6 source unavailable"),
            ]),
            requested_urls: Vec::new(),
        };

        assert_eq!(
            refresh_ipdeny_dataset(&mut source, &fake_hasher(), &mut store, build_metadata()),
            Err(DatasetRefreshError::Fetch {
                family: SourceFileKind::Ipv6,
                error: "IPv6 source unavailable"
            })
        );
        assert_eq!(store.current, Some(previous));
    }

    #[test]
    fn refresh_pipeline_preserves_store_when_atomic_replace_fails() {
        let previous = CidrDataset::parse(VALID).unwrap();
        let mut store = MemoryStore {
            current: Some(previous.clone()),
            fail_writes: true,
        };
        let mut source = fake_source(b"192.0.2.0/24\n", b"2001:db8::/32\n");

        assert_eq!(
            refresh_ipdeny_dataset(&mut source, &fake_hasher(), &mut store, build_metadata()),
            Err(DatasetRefreshError::Storage("storage failure"))
        );
        assert_eq!(store.current, Some(previous));
    }

    #[test]
    fn refresh_pipeline_rejects_non_success_http_status() {
        let mut source = fake_source(b"192.0.2.0/24\n", b"2001:db8::/32\n");
        source.responses[0].as_mut().unwrap().status_code = 503;
        let mut store = MemoryStore::default();

        assert_eq!(
            refresh_ipdeny_dataset(&mut source, &fake_hasher(), &mut store, build_metadata()),
            Err(DatasetRefreshError::InvalidResponse {
                family: SourceFileKind::Ipv4,
                error: SourceResponseError::UnexpectedStatus(503)
            })
        );
    }

    #[test]
    fn refresh_pipeline_rejects_oversized_response() {
        let oversized = vec![b'0'; MAX_SOURCE_FILE_BYTES + 1];
        let mut source = fake_source(&oversized, b"2001:db8::/32\n");
        let mut store = MemoryStore::default();

        assert_eq!(
            refresh_ipdeny_dataset(&mut source, &fake_hasher(), &mut store, build_metadata()),
            Err(DatasetRefreshError::InvalidResponse {
                family: SourceFileKind::Ipv4,
                error: SourceResponseError::TooLarge
            })
        );
    }

    #[test]
    fn refresh_pipeline_rejects_invalid_utf8() {
        let mut source = fake_source(&[0xff, 0xfe], b"2001:db8::/32\n");
        let mut store = MemoryStore::default();

        assert_eq!(
            refresh_ipdeny_dataset(&mut source, &fake_hasher(), &mut store, build_metadata()),
            Err(DatasetRefreshError::InvalidUtf8 {
                family: SourceFileKind::Ipv4
            })
        );
    }

    #[test]
    fn refresh_pipeline_rejects_bad_digest_provider_output() {
        let mut source = fake_source(b"192.0.2.0/24\n", b"2001:db8::/32\n");
        let hasher = FakeHasher {
            output: "not-a-sha256".into(),
        };
        let mut store = MemoryStore::default();

        assert_eq!(
            refresh_ipdeny_dataset(&mut source, &hasher, &mut store, build_metadata()),
            Err(DatasetRefreshError::InvalidDigestOutput)
        );
        assert!(store.current.is_none());
    }

    #[test]
    fn refresh_pipeline_rejects_overlaps_before_storage() {
        let mut source = fake_source(b"192.0.2.0/24\n192.0.2.0/25\n", b"2001:db8::/32\n");
        let mut store = MemoryStore::default();

        assert!(matches!(
            refresh_ipdeny_dataset(&mut source, &fake_hasher(), &mut store, build_metadata()),
            Err(DatasetRefreshError::UnexpectedOverlaps(_))
        ));
        assert!(store.current.is_none());
    }

    #[test]
    fn refresh_pipeline_preserves_store_when_fetch_fails() {
        let previous = CidrDataset::parse(VALID).unwrap();
        let mut store = MemoryStore {
            current: Some(previous.clone()),
            fail_writes: false,
        };
        let mut source = FakeSource {
            responses: VecDeque::from([Err("network timeout")]),
            requested_urls: Vec::new(),
        };

        assert_eq!(
            refresh_ipdeny_dataset(&mut source, &fake_hasher(), &mut store, build_metadata()),
            Err(DatasetRefreshError::Fetch {
                family: SourceFileKind::Ipv4,
                error: "network timeout"
            })
        );
        assert_eq!(store.current, Some(previous));
    }

    #[test]
    fn refresh_pipeline_rejects_invalid_build_metadata() {
        let mut source = fake_source(b"192.0.2.0/24\n", b"2001:db8::/32\n");
        let mut store = MemoryStore::default();
        let invalid = DatasetBuildMetadata {
            version: "bad version".into(),
            retrieved_at: "2026-12-19T13:00:00Z".into(),
        };

        assert_eq!(
            refresh_ipdeny_dataset(&mut source, &fake_hasher(), &mut store, invalid),
            Err(DatasetRefreshError::InvalidBuildMetadata)
        );
        assert!(source.requested_urls.is_empty());
    }

    #[test]
    fn refresh_does_not_touch_store_when_parsing_fails() {
        struct MemoryStore {
            current: Option<CidrDataset>,
        }
        impl DatasetStore for MemoryStore {
            type Error = ();
            fn replace_atomically(&mut self, candidate: CidrDataset) -> Result<(), Self::Error> {
                self.current = Some(candidate);
                Ok(())
            }
        }

        let mut store = MemoryStore {
            current: Some(CidrDataset::parse(VALID).unwrap()),
        };
        let before = store.current.clone();
        assert!(matches!(
            refresh_dataset(&mut store, "invalid"),
            Err(RefreshError::Parse(
                DatasetParseError::MissingOrInvalidHeader
            ))
        ));
        assert_eq!(store.current, before);
    }
}
