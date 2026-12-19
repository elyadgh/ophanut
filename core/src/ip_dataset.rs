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
pub const MAX_PREFIX_LINES: usize = 100_000;
pub const MAX_OVERLAP_EXAMPLES: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetMetadata {
    pub version: String,
    pub country_code: String,
    pub source_url: String,
    pub source_license: String,
    pub retrieved_at: String,
    /// SHA-256 of the normalized source payload, verified by the downloader
    /// before parsing. This module validates its representation, not digest
    /// authenticity; do not treat a syntactically valid hash as verified.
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
        let mut source_url = None;
        let mut source_license = None;
        let mut retrieved_at = None;
        let mut source_sha256 = None;
        let mut seen_metadata = BTreeSet::new();
        let mut prefixes = Vec::new();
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
                        "source_url" => source_url = Some(value),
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
            source_url: required(source_url, "source_url")?,
            source_license: required(source_license, "source_license")?,
            retrieved_at: required(retrieved_at, "retrieved_at")?,
            source_sha256: required(source_sha256, "source_sha256")?,
        };
        validate_metadata(&metadata)?;

        let overlap_report = find_overlaps(&prefixes);
        Ok(Self {
            metadata,
            prefixes,
            duplicate_count,
            overlap_report,
        })
    }
}

/// Persistence boundary for a platform adapter. Implementations must write a
/// candidate to a temporary location, flush/validate it, then atomically swap
/// the active snapshot. On any error, the old last-known-good snapshot MUST
/// remain readable. Never truncate the active dataset before the candidate is
/// fully validated and durable.
pub trait DatasetStore {
    type Error;

    fn replace_atomically(&mut self, candidate: CidrDataset) -> Result<(), Self::Error>;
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
    if metadata.country_code.len() != 2
        || !metadata
            .country_code
            .bytes()
            .all(|byte| byte.is_ascii_uppercase())
    {
        return Err(DatasetParseError::InvalidCountryCode);
    }

    if !metadata.source_url.starts_with("https://www.ipdeny.com/") {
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
# version=2026-12-19.1
# country=IR
# source_url=https://www.ipdeny.com/ipblocks/data/countries/ir.zone
# source_license=IPdeny zone data; preserve Copyrights.txt
# retrieved_at=2026-12-19T12:00:00Z
# source_sha256=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
192.0.2.17/24
2001:db8:1::1/48
";

    #[test]
    fn parses_both_families_and_canonicalizes_host_bits() {
        let dataset = CidrDataset::parse(VALID).unwrap();
        assert_eq!(dataset.prefixes.len(), 2);
        assert_eq!(dataset.prefixes[0].network().to_string(), "192.0.2.0");
        assert_eq!(dataset.prefixes[1].network().to_string(), "2001:db8:1::");
        assert_eq!(dataset.metadata.country_code, "IR");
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
        assert_eq!(
            CidrDataset::parse(&input),
            Err(DatasetParseError::TooLarge)
        );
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
        assert_eq!(refresh_dataset(&mut store, VALID), Err(RefreshError::Storage(())));
        assert_eq!(store.current, Some(previous));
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
