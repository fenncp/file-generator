# File Generator Benchmarks

Compare three filesystem I/O approaches:

- `std_spawn` – std::fs + tokio::spawn
- `tokio_fs` – tokio::fs + tokio::spawn
- `spawn_blocking` – std::fs + spawn_blocking

## Run

```bash
cargo run --release -- files ./data/100MB 102400 100  // Uses spawn blocking by default

cargo run --release --bin std_spawn -- ./data/100MB 102400 100

cargo run --release --bin tokio_fs -- ./data/100MB 102400 100

cargo run --release --bin spawn_blocking -- ./data/100MB 102400 100
```

The default binary takes a subcommand: `files` (shown below) or `dirs`. The `--bin` variants take the file arguments directly, without `files`.

```bash
# 500 empty directories (directory_1 ... directory_500) inside an existing parent
cargo run --release -- dirs ./data/out 500
cargo run --release --bin dir_generator -- ./data/out 500
```

**File arguments:** `<output_dir> <file_size> <file_count | total_size>`

`file_size` is the size of each file, e.g. `512KB`, `1MB` or `2G`. A plain number is read as KB, so `1024` means 1 MB.

The last argument is either:

- **a file count**: a plain number, e.g. `100`
- **a total size**: a number with a unit, e.g. `500MB` or `10G`. The number of files is worked out for you (`total_size / file_size`, rounded up), so the total is approximate: you get at least the size you asked for, and go over by less than one file.

Units for both sizes: `B`, `K`/`KB`, `M`/`MB`, `G`/`GB`, `T`/`TB` (case-insensitive, 1 KB = 1024 bytes).

### Examples

```bash
# 100 files of 1 MB each (by count)
cargo run --release -- files ./data/out 1MB 100

# Same, with a plain file size in KB
cargo run --release -- files ./data/out 1024 100

# About 10 GB made of 1 MB files, so 10240 files (by total size)
cargo run --release -- files ./data/out 1MB 10GB

# About 500 MB made of 300 KB files, so 1707 files
cargo run --release -- files ./data/out 300KB 500MB

# 20 files of 100 MB each
cargo run --release -- files ./data/out 100MB 20

# About 10 GB of 1 MB files, using the tokio_fs variant
cargo run --release --bin tokio_fs -- ./data/out 1MB 10GB
```

Before writing, the program checks that at least 10% of the disk's total capacity will still be free afterwards, and refuses to run otherwise.