use std::{
    env, 
    io, 
    time::Instant, 
    sync::Arc,
    path::PathBuf,
};

use tokio::{sync::Semaphore, task::JoinHandle};
use tokio::{
    fs::{self, OpenOptions},
    io::{AsyncWriteExt, BufWriter},
};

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

pub async fn run() {
    let start = Instant::now();

    let args: Vec<String> = env::args().collect();

    if args.len() != 4 {
        eprintln!("Usage: <output_dir> <file_size_kb> <file_count>");
        std::process::exit(1);
    }

    let output_dir = &args[1];
    let file_size: u64 = args[2].parse().expect("Invalid File Size");
    let file_count: u64 = args[3].parse().expect("Invalid File Count");

    if file_size == 0 || file_count == 0 {
        eprintln!("Invalid Args");
        std::process::exit(1);
    }

    if let Err(err) = generate_files(output_dir, file_size, file_count).await {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }

    println!("Time taken for tokio::fs + tokio::spawn: {:?}", start.elapsed());
}

async fn generate_files(
    output_dir: &str,
    file_size: u64,
    file_count: u64,
) -> Result<(), FileGenError> {
    let threads_count = 16; // Seems ideal based on testing with different numbers

    let semaphore = Arc::new(Semaphore::new(threads_count));
    
    // Create output directory if it does not exist
    fs::create_dir_all(output_dir).await?;

    let file_size_bytes = 1024 * file_size; // Convert from KB to Bytes
    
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
    let mut handles: Vec<JoinHandle<Result<(), FileGenError>>> = vec![];

    for i in 0..file_count {
        let file_name = format!("file_{i}");
        let output_dir = output_dir.to_string();
        let semaphore = Arc::clone(&semaphore);
        let words = Arc::clone(&words);
        let path = PathBuf::from(output_dir).join(file_name);

        handles.push(tokio::spawn(async move {
            let _permit = match semaphore.acquire().await {
                Ok(permit) => permit,
                Err(err) => {
                    eprintln!("Failed to acquire semaphore permit: {}", err);
                    std::process::exit(1);
                }
            };
            write_to_file(&path, file_size_bytes, &words).await?;
            Ok(())
        }));
    }

    for handle in handles {
        handle.await
            .map_err(|e| io::Error::other(e.to_string()))??;
    }

    Ok(())
}

async fn write_to_file(path: &PathBuf, file_size_bytes: u64, words: &[&str]) -> Result<(), FileGenError> {
    let mut remaining_bytes = file_size_bytes;

    let file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(path)
        .await?;

    let mut writer = BufWriter::new(file);

    while remaining_bytes != 0 {
        let num = rand::random_range(0..words.len());
        let word = words[num];

        writer.write_all(word.as_bytes()).await?;

        remaining_bytes = remaining_bytes.saturating_sub(word.as_bytes().len() as u64);
    }

    writer.flush().await?;

    Ok(())
}


#[tokio::main]
async fn main() {
    run().await;
}
