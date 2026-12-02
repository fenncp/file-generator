//! Disk-space pre-flight check shared by all benchmark binaries.

use std::io;
use std::path::Path;

use thiserror::Error;

/// Fraction of the disk's total capacity that must remain free after generation.
const MIN_FREE_FRACTION: f64 = 0.10;

#[derive(Debug, Error)]
pub enum DiskSpaceError {
    #[error("Failed to query disk space: {0}")]
    Query(#[from] io::Error),

    #[error(
        "Not enough disk space: need {required} bytes and must keep {reserve} bytes (10% of {total}) free, \
         but only {available} bytes are available"
    )]
    Insufficient {
        required: u64,
        reserve: u64,
        available: u64,
        total: u64,
    },
}

/// Ensures that writing `file_count` files of up to `bytes_per_file` bytes into `dir`
/// still leaves at least 10% of the disk's total capacity free.
pub fn ensure_space(dir: impl AsRef<Path>, bytes_per_file: u64, file_count: u64) -> Result<(), DiskSpaceError> {
    let stats = fs4::statvfs(dir)?;
    let total = stats.total_space();
    let available = stats.available_space();
    let reserve = (total as f64 * MIN_FREE_FRACTION).ceil() as u64;

    // Treat an overflowing request as "more than any disk can hold".
    let required = bytes_per_file.saturating_mul(file_count);

    if required > available || available - required < reserve {
        return Err(DiskSpaceError::Insufficient { required, reserve, available, total });
    }

    Ok(())
}

