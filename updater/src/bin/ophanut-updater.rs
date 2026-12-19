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

fn main() {
    if let Err(error) = run() {
        eprintln!("ophanut-updater: {error}");
        process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_default();
    let store_root = args.next().map(PathBuf::from).ok_or_else(usage_error)?;

    match command.as_str() {
        "refresh" => {
            let version = args.next().ok_or_else(usage_error)?;
            let retrieved_at = args.next().ok_or_else(usage_error)?;
            if args.next().is_some() {
                return Err(usage_error().into());
            }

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
        "status" => {
            if args.next().is_some() {
                return Err(usage_error().into());
            }
            let store = FileDatasetStore::new(store_root);
            match store
                .load_latest()
                .map_err(|error| io::Error::other(format!("{error:?}")))?
            {
                Some(dataset) => print_dataset(&dataset),
                None => println!("No accepted dataset is stored yet."),
            }
        }
        _ => return Err(usage_error().into()),
    }

    Ok(())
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
    io::Error::new(
        io::ErrorKind::InvalidInput,
        "usage: ophanut-updater refresh <store-dir> <UTC-version> <UTC-timestamp> | status <store-dir>",
    )
}
