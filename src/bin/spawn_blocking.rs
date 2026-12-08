use std::fs;
use std::fs::OpenOptions;
use std::io::{BufWriter, Write};
use std::io;
use std::time::Instant;

use tokio::sync::Semaphore;
use tokio::task::spawn_blocking;

use std::sync::Arc;

#[path = "../args.rs"]
pub mod args;

#[path = "../disk.rs"]
mod disk;

use thiserror::Error;


#[derive(Debug, Error)]
pub enum FileGenError {
    #[error("File operation failed: {0}")]
    FileError(#[from] io::Error),

    #[error(transparent)]
    DiskSpace(#[from] disk::DiskSpaceError),
}


pub async fn run(args: args::Args) {
    let start = Instant::now();

    let output_dir = &args.output_dir;
    let file_size_bytes = args.file_size_bytes;
    let file_count = args.file_count;

    println!(
        "Generating Files - Output Dir - {}, File Size: {}, Files Count: {}, Total: ~{}",
        output_dir,
        args::human_size(file_size_bytes),
        file_count,
        args::human_size(file_size_bytes.saturating_mul(file_count))
    );

    if let Err(err) = generate_files(output_dir, file_size_bytes, file_count).await {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }

    println!("Time taken for std::fs + spawn_blocking: {:?}", start.elapsed());
}

async fn generate_files(
    output_dir: &str,
    file_size_bytes: u64,
    file_count: u64,
) -> Result<(), FileGenError> {
    let threads_count = 16; // Seems ideal based on testing with different numbers

    let semaphore = Arc::new(Semaphore::new(threads_count));
    
    // Create output directory if it does not exist
    fs::create_dir_all(output_dir)?;
    
    let words: Arc<Vec<&str>> = Arc::new(vec![
        "apple", "breeze", "candle", "dolphin", "eclipse", "feather", "galaxy", "harbor", "island", "jungle",
        "kettle", "lantern", "mountain", "nebula", "ocean", "pebble", "quartz", "river", "shadow", "thunder",
        "umbrella", "valley", "whisper", "xenon", "yellow", "zephyr", "anchor", "beacon", "canyon", "desert",
        "emerald", "forest", "glacier", "horizon", "icicle", "jasmine", "kingdom", "labyrinth", "meadow", "nectar",
        "oasis", "panther", "quiver", "rainbow", "sapphire", "tempest", "universe", "volcano", "waterfall", "xylophone",
        "yonder", "zenith", "acorn", "blossom", "compass", "diamond", "echo", "falcon", "granite", "harmony",
        "ivory", "journey", "kestrel", "lagoon", "mirage", "nightfall", "orchid", "phoenix", "quicksand", "ripple",
        "solstice", "twilight", "utopia", "vortex", "wilderness", "xylem", "yearning", "zodiac", "albatross", "bamboo",
        "cascade", "driftwood", "ember", "firefly", "gossamer", "hurricane", "indigo", "juniper", "kaleidoscope", "lighthouse",
        "monsoon", "obsidian", "prism", "resonance", "silhouette", "tapestry", "undertow", "velvet", "wanderlust", "cypress"
    ]);

    // Each file may overshoot its size by up to one word, so budget for the longest one.
    let max_word_len = words.iter().map(|w| w.len() as u64).max().unwrap_or(0);
    disk::ensure_space(output_dir, file_size_bytes + max_word_len, file_count)?;
        
        // File generation logic goes here
    let mut handles: Vec<tokio::task::JoinHandle<Result<(), FileGenError>>> = vec![];

    for i in 0..file_count {
        let output_dir = output_dir.to_string();
        let semaphore = Arc::clone(&semaphore);
        let words = Arc::clone(&words);
        let permit = match semaphore.clone().acquire_owned().await {
            Ok(permit) => permit,
            Err(err) => {
                eprintln!("Failed to acquire semaphore permit: {}", err);
                std::process::exit(1);
            }
        };

        handles.push(spawn_blocking(move || {
            let _permit = permit;
            write_to_file(&output_dir, file_size_bytes, &words, format!("file_{file_size_bytes}_{i}").as_str())?;
            Ok(())
        }));
    }

    for handle in handles {
        handle.await
            .map_err(|e| io::Error::other(e.to_string()))??;
    }

    Ok(())
}

fn write_to_file(output_dir: &str, file_size_bytes: u64, words: &[&str], file_name: &str) -> Result<(), FileGenError> {
    let mut remaining_bytes = file_size_bytes;
    let path = format!("{}/{}", output_dir, file_name);

    let file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(path)?;

    let mut writer = BufWriter::new(file);

    while remaining_bytes != 0 {
        let num = rand::random_range(0..words.len());
        let word = words[num];

        writer.write_all(word.as_bytes())?;

        remaining_bytes = remaining_bytes.saturating_sub(word.as_bytes().len() as u64);
    }

    writer.flush()?;

    Ok(())
}

#[tokio::main]
async fn main() {
    run(args::parse()).await;
}
