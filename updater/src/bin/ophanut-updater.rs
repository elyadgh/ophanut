//! Small operator-facing entry point for one-shot IPdeny dataset refreshes.
//!
//! This intentionally has no scheduler: an operator or owning application
//! chooses when to refresh and supplies a sortable UTC version.

use ophanut_core::ip_dataset::DatasetBuildMetadata;
use ophanut_updater::{refresh_once, FileDatasetStore};
use std::env;
use std::error::Error;
use std::io;
use std::net::IpAddr;
use std::path::PathBuf;
use std::process;

enum Command {
    Help,
    Refresh {
        store_root: PathBuf,
        version: String,
        retrieved_at: String,
    },
    Status {
        store_root: PathBuf,
    },
}

fn main() {
    if let Err(error) = run() {
        eprintln!("ophanut-updater: {error}");
        process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    match parse_args(env::args().skip(1))? {
        Command::Help => println!("{}", usage()),
        Command::Refresh {
            store_root,
            version,
            retrieved_at,
        } => {
            println!("Fetching the pinned IPdeny Iran IPv4 and IPv6 zone files...");
            let dataset = refresh_once(
                &store_root,
                DatasetBuildMetadata {
                    version,
                    retrieved_at,
                },
            )
            .map_err(|error| io::Error::other(format!("{error:?}")))?;

            println!("Dataset accepted and published.");
            print_dataset(&dataset);
        }
        Command::Status { store_root } => {
            let store = FileDatasetStore::new(store_root);
            match store
                .load_latest()
                .map_err(|error| io::Error::other(format!("{error:?}")))?
            {
                Some(dataset) => print_dataset(&dataset),
                None => println!("No accepted dataset is stored yet."),
            }
        }
    }

    Ok(())
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Command, io::Error> {
    let mut args = args.into_iter();
    let command = args.next().ok_or_else(usage_error)?;

    if matches!(command.as_str(), "help" | "-h" | "--help") {
        return if args.next().is_none() {
            Ok(Command::Help)
        } else {
            Err(usage_error())
        };
    }

    let store_root = args.next().map(PathBuf::from).ok_or_else(usage_error)?;
    match command.as_str() {
        "refresh" => {
            let version = args.next().ok_or_else(usage_error)?;
            let retrieved_at = args.next().ok_or_else(usage_error)?;
            if args.next().is_some() {
                return Err(usage_error());
            }
            Ok(Command::Refresh {
                store_root,
                version,
                retrieved_at,
            })
        }
        "status" => {
            if args.next().is_some() {
                return Err(usage_error());
            }
            Ok(Command::Status { store_root })
        }
        _ => Err(usage_error()),
    }
}

fn usage() -> &'static str {
    "Usage:
  ophanut-updater status <store-dir>
  ophanut-updater refresh <store-dir> <UTC-version> <UTC-timestamp>
  ophanut-updater --help

Version format: YYYYMMDDTHHMMSSZ-NNNNNN
Timestamp format: RFC3339 UTC, for example 2026-12-20T12:00:00Z"
}

fn print_dataset(dataset: &ophanut_core::ip_dataset::CidrDataset) {
    let ipv4_count = dataset
        .prefixes
        .iter()
        .filter(|prefix| matches!(prefix.network(), IpAddr::V4(_)))
        .count();
    let ipv6_count = dataset.prefixes.len() - ipv4_count;

    println!("Version: {}", dataset.metadata.version);
    println!("Retrieved at: {}", dataset.metadata.retrieved_at);
    println!("SHA-256: {}", dataset.metadata.source_sha256);
    println!("IPv4 prefixes: {ipv4_count}");
    println!("IPv6 prefixes: {ipv6_count}");
    println!("Duplicate source entries: {}", dataset.duplicate_count);
    println!(
        "Overlapping prefixes: {}",
        dataset.overlap_report.overlapping_prefix_count
    );
}

fn usage_error() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, usage())
}

#[cfg(test)]
mod tests {
    use super::{parse_args, Command};
    use std::path::PathBuf;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn help_is_available_without_a_store_directory() {
        for flag in ["help", "-h", "--help"] {
            assert!(matches!(
                parse_args(args(&[flag])).unwrap(),
                Command::Help
            ));
        }
    }

    #[test]
    fn status_requires_exactly_one_store_directory() {
        assert!(matches!(
            parse_args(args(&["status", "./data"])).unwrap(),
            Command::Status { store_root } if store_root == PathBuf::from("./data")
        ));
        assert!(parse_args(args(&["status"])).is_err());
        assert!(parse_args(args(&["status", "./data", "extra"])).is_err());
    }

    #[test]
    fn refresh_requires_store_version_and_timestamp() {
        assert!(matches!(
            parse_args(args(&[
                "refresh",
                "./data",
                "20261220T120000Z-000001",
                "2026-12-20T12:00:00Z"
            ]))
            .unwrap(),
            Command::Refresh { store_root, version, retrieved_at }
                if store_root == PathBuf::from("./data")
                    && version == "20261220T120000Z-000001"
                    && retrieved_at == "2026-12-20T12:00:00Z"
        ));
        assert!(parse_args(args(&["refresh", "./data"])).is_err());
        assert!(parse_args(args(&["refresh", "./data", "version"])).is_err());
        assert!(parse_args(args(&[
            "refresh",
            "./data",
            "version",
            "timestamp",
            "extra"
        ]))
        .is_err());
    }

    #[test]
    fn unknown_commands_and_extra_help_arguments_are_rejected() {
        assert!(parse_args(args(&["unknown", "./data"])).is_err());
        assert!(parse_args(args(&["--help", "unexpected"])).is_err());
        assert!(parse_args(Vec::<String>::new()).is_err());
    }
}
