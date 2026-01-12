use std::fs;
use std::thread;
use std::time::{Duration, Instant};
use walkdir::WalkDir;
use chrono::Local;

// Configuration constants
const CHECK_INTERVAL_SECONDS: u64 = 60; // Check disk space every minute
const DRY_RUN: bool = false; // Set to true to see what would be deleted without deleting
const DELETION_BURST_SECONDS: u64 = 5; // Delete for max 5 seconds at a time
const TARGET_FREE_PERCENT: f64 = 50.0; // Stop deleting at 50% free
const BUFFER_GB: u64 = 100; // Additional 100GB buffer

fn main() {
    println!("Periodic File Cleaner started - Wolf Software Systems Ltd");
    println!("Check interval: {} seconds", CHECK_INTERVAL_SECONDS);
    println!("Deleting ANY files in subfolders (no age limit)");
    println!("Target: Keep {}% free + {}GB buffer", TARGET_FREE_PERCENT, BUFFER_GB);
    println!("Deletion burst: {} seconds", DELETION_BURST_SECONDS);
    println!("Dry run mode: {}", DRY_RUN);
    println!("Working directory: {:?}", std::env::current_dir().unwrap());
    println!("---");

    loop {
        let timestamp = Local::now();
        println!("\n[{}] Checking disk space...", timestamp.format("%Y-%m-%d %H:%M:%S"));
        
        match get_disk_usage() {
            Ok((total_gb, free_gb, free_percent)) => {
                println!("Disk: {:.2}GB total, {:.2}GB free ({:.1}%)", total_gb, free_gb, free_percent);
                
                let threshold_gb = (total_gb * TARGET_FREE_PERCENT / 100.0) + BUFFER_GB as f64;
                
                if free_gb < threshold_gb {
                    println!("Disk usage high (need {:.2}GB free). Starting cleanup...", threshold_gb);
                    
                    match cleanup_old_files() {
                        Ok((deleted, skipped)) => {
                            println!("Cleanup burst complete: {} files deleted, {} files skipped", deleted, skipped);
                            
                            // Show updated disk usage
                            if let Ok((_, free_gb, free_percent)) = get_disk_usage() {
                                println!("Updated disk space: {:.2}GB free ({:.1}%)", free_gb, free_percent);
                            }
                        }
                        Err(e) => {
                            eprintln!("Error during cleanup: {}", e);
                        }
                    }
                } else {
                    println!("Disk space OK (threshold: {:.2}GB). No cleanup needed.", threshold_gb);
                }
            }
            Err(e) => {
                eprintln!("Error checking disk space: {}", e);
            }
        }

        println!("Sleeping for {} seconds...", CHECK_INTERVAL_SECONDS);
        thread::sleep(Duration::from_secs(CHECK_INTERVAL_SECONDS));
    }
}

fn cleanup_old_files() -> Result<(usize, usize), Box<dyn std::error::Error>> {
    let current_dir = std::env::current_dir()?;
    let mut deleted_count = 0;
    let mut skipped_count = 0;
    let start_time = Instant::now();
    let max_duration = Duration::from_secs(DELETION_BURST_SECONDS);

    println!("  Scanning and deleting files in subfolders (min depth 2)...");
    
    let mut total_entries = 0;
    let mut total_size_deleted = 0u64;
    
    for entry in WalkDir::new(&current_dir).min_depth(2).into_iter().filter_map(|e| e.ok()) {
        total_entries += 1;

        // Check if we've exceeded time limit
        if start_time.elapsed() >= max_duration {
            println!("\n  Time limit reached ({}s), stopping this burst", DELETION_BURST_SECONDS);
            break;
        }

        // Periodically check if we've reached target free space (every 10 files to avoid overhead)
        if deleted_count % 10 == 0 {
            if let Ok((total_gb, free_gb, free_percent)) = get_disk_usage() {
                let threshold_gb = (total_gb * TARGET_FREE_PERCENT / 100.0) + BUFFER_GB as f64;
                if free_gb >= threshold_gb {
                    println!("\n  Target reached! {:.2}GB free ({:.1}%)", free_gb, free_percent);
                    break;
                }
            }
        }

        let path = entry.path();
        if path.is_file() {
            let in_target = path.starts_with(current_dir.join("target"));
            let in_src = path.starts_with(current_dir.join("src"));
            let is_cargo = path.file_name().map_or(false, |n| n == "Cargo.toml" || n == "Cargo.lock");
            let is_git = path.components().any(|c| c.as_os_str() == ".git");
            let is_script = path.extension().map_or(false, |ext| ext == "sh");

            if !in_target && !in_src && !is_cargo && !is_git && !is_script {
                let file_size = fs::metadata(&path).ok().map(|m| m.len()).unwrap_or(0);
                
                match fs::remove_file(&path) {
                    Ok(_) => {
                        deleted_count += 1;
                        total_size_deleted += file_size;
                        let total_mb = total_size_deleted as f64 / (1024.0 * 1024.0);
                        println!("  [{}] Deleted: {:?} ({:.2} MB freed)", deleted_count, path, total_mb);
                    }
                    Err(e) => {
                        eprintln!("  ✗ Failed to delete {:?}: {}", path, e);
                        skipped_count += 1;
                    }
                }
            }
        }

        if total_entries % 100 == 0 {
            print!("\r  Processed {} entries...", total_entries);
            std::io::Write::flush(&mut std::io::stdout()).ok();
        }
    }
    
    println!("\r  Burst complete: {} entries processed.", total_entries);

    Ok((deleted_count, skipped_count))
}

fn get_disk_usage() -> Result<(f64, f64, f64), Box<dyn std::error::Error>> {
    use std::process::Command;
    
    let current_dir = std::env::current_dir()?;
    let output = Command::new("df")
        .arg("-B1")  // Block size 1 byte
        .arg(current_dir.to_str().unwrap())
        .output()?;
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    // Parse df output (skip header line)
    let lines: Vec<&str> = stdout.lines().collect();
    if lines.len() < 2 {
        return Err("Failed to parse df output".into());
    }
    
    let parts: Vec<&str> = lines[1].split_whitespace().collect();
    if parts.len() < 4 {
        return Err("Invalid df output format".into());
    }
    
    let total_bytes: u64 = parts[1].parse()?;
    let available_bytes: u64 = parts[3].parse()?;
    
    let total_gb = total_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
    let free_gb = available_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
    let free_percent = (free_gb / total_gb) * 100.0;
    
    Ok((total_gb, free_gb, free_percent))
}
