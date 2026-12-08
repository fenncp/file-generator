#[path = "bin/spawn_blocking.rs"]
mod spawn_blocking;

#[path = "bin/std_spawn.rs"]
mod std_spawn;

#[path = "bin/tokio_fs.rs"]
mod tokio_fs;

#[path = "bin/dir_generator.rs"]
mod dir_generator;

// Pick which file-writing strategy `files` uses.
use spawn_blocking as file_generator;
// use std_spawn as file_generator;
// use tokio_fs as file_generator;

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    // The first argument picks the generator; the rest are passed on to it.
    match args.first().map(String::as_str) {
        Some("files") => match file_generator::args::parse_from(&args[1..]) {
            Some(file_args) => file_generator::run(file_args).await,
            None => exit_with_usage(),
        },
        Some("dirs") => match dir_generator::parse_args(&args[1..]) {
            Some((parent, count)) => dir_generator::run(&parent, count),
            None => exit_with_usage(),
        },
        _ => exit_with_usage(),
    }
}

fn exit_with_usage() -> ! {
    eprintln!("Usage:");
    eprintln!("  files <output_dir> <file_size> <file_count | total_size>");
    eprintln!("  dirs  <parent_dir> <dir_count>");
    eprintln!();
    eprintln!("Examples:");
    eprintln!("  files ./data/out 1MB 100     -> 100 files of 1 MB");
    eprintln!("  files ./data/out 1MB 10GB    -> about 10 GB of 1 MB files");
    eprintln!("  dirs  ./data/out 500         -> 500 empty directories");
    eprintln!("  Units: B, K/KB, M/MB, G/GB, T/TB (a plain file_size is in KB)");
    std::process::exit(1);
}
