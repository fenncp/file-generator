//! Command-line argument parsing shared by all benchmark binaries.
//!
//! Usage: <output_dir> <file_size> <file_count | total_size>
//!
//! `file_size` is a size such as `512KB`, `1MB` or `2G`. A plain number means KB.
//!
//! The last argument is either:
//!   - a plain number, e.g. `100`, meaning "create 100 files", or
//!   - a size with a unit, e.g. `500MB` or `10G`, meaning "create about this much data".
//!     The file count is then total_size / file_size, rounded up.

use std::env;
use std::process;

const KB: u64 = 1024;

pub struct Args {
    pub output_dir: String,
    pub file_size_bytes: u64,
    pub file_count: u64,
}

/// Parses the program's own command-line arguments. Prints the usage and exits if they are invalid.
/// Used by the standalone binaries (`--bin spawn_blocking` etc.).
#[allow(dead_code)] // main.rs uses `parse_from` instead.
pub fn parse() -> Args {
    let args: Vec<String> = env::args().skip(1).collect();
    parse_from(&args).unwrap_or_else(|| exit_with_usage())
}

/// Parses `[output_dir, file_size, file_count | total_size]`. Returns `None` if they are invalid.
pub fn parse_from(args: &[String]) -> Option<Args> {
    let [output_dir, file_size, count_or_total] = args else {
        return None;
    };

    let file_size_bytes = parse_file_size(file_size)?;
    let file_count = parse_file_count(count_or_total, file_size_bytes)?;

    if file_size_bytes == 0 || file_count == 0 {
        return None;
    }

    Some(Args { output_dir: output_dir.clone(), file_size_bytes, file_count })
}

/// Formats a byte count for printing, e.g. `1536` -> `"1.50 KB"`.
pub fn human_size(bytes: u64) -> String {
    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < units.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    format!("{:.2} {}", size, units[unit])
}

/// Turns the file size argument into bytes.
/// `"1MB"` -> 1048576. A plain number is in KB, so `"1024"` -> 1048576 too.
fn parse_file_size(value: &str) -> Option<u64> {
    let (number, unit) = split_number_and_unit(value)?;
    if unit.is_empty() {
        return number.checked_mul(KB);
    }
    number.checked_mul(unit_to_bytes(unit)?)
}

/// Turns the last argument into a file count.
/// `"100"` -> 100 files. `"10GB"` -> enough files to add up to about 10 GB.
fn parse_file_count(value: &str, file_size_bytes: u64) -> Option<u64> {
    let (number, unit) = split_number_and_unit(value)?;

    // No unit: the value is already a file count.
    if unit.is_empty() {
        return Some(number);
    }

    if file_size_bytes == 0 {
        return None;
    }
    let total_bytes = number.checked_mul(unit_to_bytes(unit)?)?;

    // Round up, so we create at least the requested amount of data.
    Some(total_bytes.div_ceil(file_size_bytes))
}

/// Splits `"10GB"` into `(10, "GB")`. Returns `None` if there is no leading number.
fn split_number_and_unit(value: &str) -> Option<(u64, &str)> {
    let value = value.trim();
    let digits_end = value.find(|c: char| !c.is_ascii_digit()).unwrap_or(value.len());
    let (number, unit) = value.split_at(digits_end);
    Some((number.parse().ok()?, unit))
}

/// How many bytes one of `unit` is, e.g. `"MB"` -> 1048576.
fn unit_to_bytes(unit: &str) -> Option<u64> {
    match unit.to_ascii_uppercase().as_str() {
        "B" => Some(1),
        "K" | "KB" => Some(KB),
        "M" | "MB" => Some(KB * KB),
        "G" | "GB" => Some(KB * KB * KB),
        "T" | "TB" => Some(KB * KB * KB * KB),
        _ => None,
    }
}

#[allow(dead_code)] // Only reached through `parse`.
fn exit_with_usage() -> ! {
    eprintln!("Usage: <output_dir> <file_size> <file_count | total_size>");
    eprintln!("  e.g. ./data/out 1MB 100     -> 100 files of 1 MB");
    eprintln!("       ./data/out 1MB 10GB    -> about 10 GB of 1 MB files");
    eprintln!("       ./data/out 1024 100    -> a plain file_size is in KB, so also 1 MB files");
    eprintln!("  Units: B, K/KB, M/MB, G/GB, T/TB");
    process::exit(1);
}
