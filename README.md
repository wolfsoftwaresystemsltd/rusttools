# Periodic File Cleaner

A Rust program that periodically deletes old files from subfolders.

## Features

- Runs continuously and checks for old files at regular intervals
- Deletes files older than a specified age from all subfolders
- Configurable check interval and file age threshold
- Dry run mode to preview what would be deleted
- Skips the `target` directory (Rust build artifacts)

## Configuration

Edit the constants in `src/main.rs`:

- `CHECK_INTERVAL_SECONDS`: How often to check for old files (default: 300 = 5 minutes)
- `FILE_AGE_DAYS`: Delete files older than this many days (default: 7)
- `DRY_RUN`: Set to `true` to see what would be deleted without actually deleting (default: false)

## Building

```bash
cargo build --release
```

## Running

```bash
cargo run
```

Or run the compiled binary:

```bash
./target/release/periodic-file-cleaner
```

## Safety

- The program only deletes files in **subfolders**, not in the root directory where it's running
- It skips directories themselves (only deletes files)
- Dry run mode allows you to test before actually deleting files
- Logs all operations with timestamps

## Example Output

```
Periodic File Cleaner started
Check interval: 300 seconds
Deleting files older than 7 days
Dry run mode: false
Working directory: "/home/user/project"
---

[2026-01-11 10:30:00] Running cleanup check...
  Deleting: "backups_opensimngc/20260111/old_file.txt"
Cleanup complete: 1 files deleted, 15 files skipped
Sleeping for 300 seconds...
```

## Warning

⚠️ This program **permanently deletes files**. Make sure to:
1. Test with `DRY_RUN = true` first
2. Verify the `FILE_AGE_DAYS` setting is appropriate
3. Keep backups of important data
