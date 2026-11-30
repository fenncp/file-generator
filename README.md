# File Generator Benchmarks

Compare three filesystem I/O approaches:

- `std_spawn` – std::fs + tokio::spawn
- `tokio_fs` – tokio::fs + tokio::spawn
- `spawn_blocking` – std::fs + spawn_blocking

## Run

```bash
cargo run --release -- ./data/100MB 102400 100  // Uses spawn blocking by default

cargo run --release --bin std_spawn -- ./data/100MB 102400 100

cargo run --release --bin tokio_fs -- ./data/100MB 102400 100

cargo run --release --bin spawn_blocking -- ./data/100MB 102400 100
```

**Arguments:** `<output_dir> <file_size_kb> <file_count>`