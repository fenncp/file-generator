
use std::{
    fs,
    io,
    path::Path,
};

const MAX_DISK_USAGE: u64 = 5 * 1024 * 1024 * 1024; // 5 GB
const ESTIMATED_DIR_SIZE: u64 = 4096; // 4 KB per directory

fn create_directories(
    parent: &Path,
    count: usize,
) -> io::Result<()> {
    // 1. Validate parent directory
    if !parent.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Parent directory does not exist",
        ));
    }

    if !parent.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Provided path is not a directory",
        ));
    }

    // 2. Validate directory count
    if count == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Directory count must be greater than zero",
        ));
    }

    // 3. Calculate estimated disk usage
    let required_space = (count as u64)
        .checked_mul(ESTIMATED_DIR_SIZE)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "Disk usage calculation overflow",
            )
        })?;

    // 4. Validate against configured disk limit
    if required_space > MAX_DISK_USAGE {
        return Err(io::Error::new(
            io::ErrorKind::Other,
            format!(
                "Disk limit exceeded. Required: {} MB, Limit: {} MB",
                required_space / (1024 * 1024),
                MAX_DISK_USAGE / (1024 * 1024),
            ),
        ));
    }

    // 5. Create directories
    for i in 0..count {
        let dir_path = parent.join(format!("directory_{}", i + 1));

        fs::create_dir(dir_path)?;
    }

    Ok(())
}

/// Creates `count` empty directories named `directory_1`, `directory_2`, ... inside `parent`.
pub fn run(parent: &str, count: usize) {
    let start = std::time::Instant::now();

    println!("Generating Directories - Parent Dir - {}, Dirs Count: {}", parent, count);

    if let Err(err) = create_directories(Path::new(parent), count) {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }

    println!("Time taken for directory generation: {:?}", start.elapsed());
}

/// Parses `<parent_dir> <dir_count>`. Returns `None` if they are invalid.
pub fn parse_args(args: &[String]) -> Option<(String, usize)> {
    let [parent, count] = args else {
        return None;
    };
    Some((parent.clone(), count.parse().ok()?))
}

#[allow(dead_code)] // Unused when this file is included as a module by main.rs.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((parent, count)) = parse_args(&args) else {
        eprintln!("Usage: <parent_dir> <dir_count>");
        std::process::exit(1);
    };
    run(&parent, count);
}
