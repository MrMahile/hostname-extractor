use clap::Parser;
use indicatif::{ProgressBar, ProgressStyle};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use xz2::read::XzDecoder;
use memchr::{memchr, memmem};

#[derive(Parser, Debug)]
#[command(name = "hostname-extractor")]
#[command(about = "Extract hostnames from compressed JSONL files", long_about = None)]
struct Args {
    /// Input compressed .xz file
    #[arg(short, long)]
    input: String,

    /// Output file for hostnames (one per line)
    #[arg(short, long, default_value = "hostnames.txt")]
    output: String,

    /// Show progress bar
    #[arg(short, long, default_value_t = true)]
    progress: bool,
}

// Ultra-fast hostname extraction from raw bytes
// Processes chunks directly without line-by-line overhead
#[inline(always)]
fn extract_hostnames_from_chunk(chunk: &[u8], writer: &mut BufWriter<File>) -> Result<usize, std::io::Error> {
    const PATTERN: &[u8] = b"\"hostname\":\"";
    let mut count = 0;
    let mut pos = 0;
    
    // Use memmem for fast pattern finding
    while let Some(offset) = memmem::find(&chunk[pos..], PATTERN) {
        let abs_start = pos + offset + PATTERN.len();
        
        // Find the closing quote
        if let Some(end_offset) = memchr(b'"', &chunk[abs_start..]) {
            let hostname = &chunk[abs_start..abs_start + end_offset];
            if !hostname.is_empty() {
                // Write hostname directly (we know it's valid UTF-8 from JSON)
                unsafe {
                    let hostname_str = std::str::from_utf8_unchecked(hostname);
                    writeln!(writer, "{}", hostname_str)?;
                }
                count += 1;
            }
            pos = abs_start + end_offset + 1;
        } else {
            // No closing quote found, might be at chunk boundary - return position for carryover
            break;
        }
    }
    
    Ok(count)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Open compressed file
    let file = File::open(&args.input)?;
    let file_size = file.metadata()?.len();
    
    // Create a wrapper to track compressed bytes read (atomic ops are very fast)
    struct TrackingReader<R> {
        inner: R,
        bytes_read: std::sync::Arc<std::sync::atomic::AtomicU64>,
    }
    
    impl<R: Read> Read for TrackingReader<R> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let n = self.inner.read(buf)?;
            self.bytes_read.fetch_add(n as u64, std::sync::atomic::Ordering::Relaxed);
            Ok(n)
        }
    }
    
    let bytes_read = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    let bytes_read_clone = bytes_read.clone();
    
    let tracking_file = TrackingReader {
        inner: file,
        bytes_read: bytes_read_clone,
    };
    
    // Create streaming XZ decompressor
    let decoder = XzDecoder::new(tracking_file);
    let mut reader = BufReader::with_capacity(16 * 1024 * 1024, decoder); // 16MB buffer for maximum throughput
    
    // Create output file with buffered writer
    let output_file = File::create(&args.output)?;
    let mut writer = BufWriter::with_capacity(2 * 1024 * 1024, output_file); // 2MB write buffer
    
    // Setup progress bar
    let pb = if args.progress {
        let progress_bar = ProgressBar::new(file_size);
        progress_bar.set_style(
            ProgressStyle::default_bar()
                .template("{spinner:.green} [{elapsed_precise}] [{wide_bar:.cyan/blue}] {bytes}/{total_bytes} ({percent}% | {bytes_per_sec}) ETA: {eta}")?
                .progress_chars("#>-"),
        );
        Some(progress_bar)
    } else {
        None
    };

    let mut hostname_count = 0u64;
    let mut total_bytes = 0u64;
    
    // Process in large chunks for maximum speed
    let mut buffer = vec![0u8; 32 * 1024 * 1024]; // 32MB chunk buffer
    let mut carryover = Vec::with_capacity(2048); // Handle cross-chunk boundaries
    
    loop {
        // Read a large chunk
        let bytes_read_this_iter = match reader.read(&mut buffer[..]) {
            Ok(0) => break, // EOF
            Ok(n) => n,
            Err(e) => return Err(e.into()),
        };
        
        total_bytes += bytes_read_this_iter as u64;
        
        // Process chunk: combine carryover with new data if needed
        if !carryover.is_empty() {
            // Append new data to carryover
            carryover.extend_from_slice(&buffer[..bytes_read_this_iter]);
            
            // Extract hostnames from combined chunk
            let count = extract_hostnames_from_chunk(&carryover, &mut writer)?;
            hostname_count += count as u64;
            
            // Keep last 2KB for potential cross-boundary patterns
            let keep_size = carryover.len().min(2048);
            let keep_start = carryover.len().saturating_sub(keep_size);
            let remaining = carryover[keep_start..].to_vec();
            carryover = remaining;
        } else {
            // No carryover, process buffer directly
            let count = extract_hostnames_from_chunk(&buffer[..bytes_read_this_iter], &mut writer)?;
            hostname_count += count as u64;
            
            // Keep last 2KB for potential cross-boundary patterns
            if bytes_read_this_iter > 2048 {
                let keep_start = bytes_read_this_iter.saturating_sub(2048);
                carryover = buffer[keep_start..bytes_read_this_iter].to_vec();
            } else {
                carryover = buffer[..bytes_read_this_iter].to_vec();
            }
        }
        
        // Update progress bar position frequently, message less frequently
        if let Some(ref pb) = pb {
            // Update position every iteration (atomic load is very fast)
            let compressed_bytes = bytes_read.load(std::sync::atomic::Ordering::Relaxed);
            pb.set_position(compressed_bytes);
            
            // Update detailed message every 10MB of decompressed data
            if total_bytes % (10 * 1024 * 1024) == 0 || total_bytes < 10 * 1024 * 1024 {
                // Calculate percentage
                let percent = if file_size > 0 {
                    (compressed_bytes as f64 / file_size as f64 * 100.0) as u64
                } else {
                    0
                };
                
                pb.set_message(format!(
                    "Progress: {}% | Compressed: {:.1}/{:.1} GB | Decompressed: {:.1} GB | Hostnames: {}",
                    percent,
                    compressed_bytes as f64 / 1_000_000_000.0,
                    file_size as f64 / 1_000_000_000.0,
                    total_bytes as f64 / 1_000_000_000.0,
                    hostname_count
                ));
            }
        }
    }
    
    // Process any remaining carryover
    if !carryover.is_empty() {
        let count = extract_hostnames_from_chunk(&carryover, &mut writer)?;
        hostname_count += count as u64;
    }

    // Flush output buffer
    writer.flush()?;

    // Finalize progress bar
    if let Some(pb) = pb {
        pb.finish_with_message("Complete");
    }

    println!("Extraction complete!");
    println!("  Hostnames extracted: {}", hostname_count);
    println!("  Decompressed bytes processed: {:.2} GB", total_bytes as f64 / 1_000_000_000.0);
    println!("  Output file: {}", args.output);

    Ok(())
}

