# Hostname Extractor

A high-performance Rust command-line tool for extracting hostnames from compressed JSONL files. This tool efficiently processes large `.xz` compressed files (40GB+) by streaming decompression in memory, never writing the decompressed file to disk.

## Features

- **Pure streaming decompression** - Decompresses only in memory, never creates a decompressed file on disk
- **Ultra-high performance** - Optimized for processing large files in minutes (40GB compressed / 400GB uncompressed)
- **Memory efficient** - Uses < 1GB memory even for very large files
- **Chunk-based processing** - Processes data in 32MB chunks for maximum throughput
- **Byte-level extraction** - Uses memchr for ultra-fast pattern matching
- **Real-time progress tracking** - Shows percentage, speed, ETA, and detailed statistics
- **Error handling** - Gracefully handles malformed JSON lines

## Requirements

- **Rust 1.70 or later** (includes Cargo package manager)
- **Operating System**: Linux, macOS, or Windows (with WSL recommended for Windows)
- **Disk Space**: Enough space for the output file (typically much smaller than input)
- **Memory**: At least 1GB RAM (tool uses < 1GB)

## Installation

### Linux Installation Guide

This guide provides step-by-step instructions for installing the hostname extractor on Linux systems.

#### Prerequisites

Before installing, ensure you have the following system dependencies:

**For Debian/Ubuntu-based distributions:**
```bash
sudo apt update
sudo apt install -y build-essential curl pkg-config liblzma-dev
```

**For Fedora/RHEL/CentOS:**
```bash
sudo dnf install -y gcc curl pkg-config xz-devel
# Or for older systems using yum:
# sudo yum install -y gcc curl pkgconfig xz-devel
```

**For Arch Linux:**
```bash
sudo pacman -S base-devel curl pkgconf xz
```

**For openSUSE:**
```bash
sudo zypper install -y gcc curl pkg-config liblzma-devel
```

#### Step 1: Install Rust

If Rust is not already installed on your system, install it using rustup (the official Rust installer):

```bash
# Download and run the rustup installer
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Follow the on-screen prompts. The default installation is recommended for most users.

After installation, reload your shell configuration:
```bash
source $HOME/.cargo/env
```

Or restart your terminal session.

**Verify Rust installation:**
```bash
rustc --version
cargo --version
```

You should see version numbers (Rust 1.70 or later is required). If you see "command not found", make sure `$HOME/.cargo/bin` is in your PATH.

**Add Rust to PATH permanently (if not already done):**
```bash
# Add to ~/.bashrc (for bash)
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc

# Or add to ~/.zshrc (for zsh)
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.zshrc
source ~/.zshrc
```

#### Step 2: Get the Source Code

**Option A: Clone with Git (recommended)**
```bash
# Clone the repository
git clone <repository-url>
cd hostname-extractor
```

**Option B: Download and Extract**
```bash
# Download the ZIP file and extract it
wget <repository-url>/archive/main.zip
unzip main.zip
cd hostname-extractor-main
```

#### Step 3: Build the Project

Build the project in release mode for optimal performance:

```bash
# Build in release mode (optimized, takes a few minutes)
cargo build --release
```

**Note**: 
- The first build will download and compile dependencies, which may take 5-10 minutes depending on your internet connection and CPU speed.
- Subsequent builds are much faster (usually under a minute).
- The build process requires approximately 500MB of disk space.

**If the build fails**, ensure all prerequisites are installed (see Prerequisites section above).

#### Step 4: Verify the Binary

The compiled binary will be located at `target/release/hostname-extractor`.

**Test the installation:**
```bash
./target/release/hostname-extractor --help
```

You should see the help message with available command-line options.

**Make the binary executable (if needed):**
```bash
chmod +x target/release/hostname-extractor
```

#### Step 5: Install System-Wide (Optional)

To use `hostname-extractor` from anywhere without specifying the full path:

**Option A: Install to `/usr/local/bin` (recommended)**
```bash
sudo cp target/release/hostname-extractor /usr/local/bin/
sudo chmod +x /usr/local/bin/hostname-extractor
```

**Option B: Create a symlink**
```bash
sudo ln -s $(pwd)/target/release/hostname-extractor /usr/local/bin/hostname-extractor
```

**Option C: Add to user PATH**
Add the following to your `~/.bashrc` or `~/.zshrc`:
```bash
export PATH="$PATH:/path/to/hostname-extractor/target/release"
```

Then reload your shell:
```bash
source ~/.bashrc  # or source ~/.zshrc
```

**Verify system-wide installation:**
```bash
hostname-extractor --help
```

If this works, the installation is complete!

---

### macOS Installation

**Install prerequisites:**
```bash
# Install Xcode Command Line Tools (if not already installed)
xcode-select --install
```

**Install Rust:**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

**Build the project:**
```bash
git clone <repository-url>
cd hostname-extractor
cargo build --release
```

**Install system-wide:**
```bash
sudo cp target/release/hostname-extractor /usr/local/bin/
```

---

### Windows Installation

**Option 1: Using WSL (Windows Subsystem for Linux) - Recommended**

Follow the Linux installation guide above within your WSL environment.

**Option 2: Native Windows**

1. Download and install Rust from https://rustup.rs/
2. Install Visual Studio Build Tools (required for compilation)
3. Clone or download the repository
4. Build with: `cargo build --release`
5. The binary will be at `target\release\hostname-extractor.exe`

## Usage

### Basic Usage

```bash
./target/release/hostname-extractor -i input_file.jsonl.xz -o output_hostnames.txt
```

### Command Line Options

| Option | Short | Description | Required |
|--------|-------|-------------|----------|
| `--input` | `-i` | Input compressed .xz file path | Yes |
| `--output` | `-o` | Output file for hostnames (one per line) | No (default: `hostnames.txt`) |
| `--progress` | `-p` | Show progress bar (enabled by default) | No |
| `--no-progress` | | Disable progress bar for maximum speed | No |
| `--help` | `-h` | Show help message | No |

### Examples

#### Example 1: Extract to default output file
```bash
./target/release/hostname-extractor -i merklemap_dns_records_database_25_10_2024.jsonl.xz
```
Output will be written to `hostnames.txt` in the current directory.

#### Example 2: Extract to custom output file
```bash
./target/release/hostname-extractor \
  -i /path/to/large_file.jsonl.xz \
  -o /path/to/my_hostnames.txt
```

#### Example 3: Extract without progress bar (slightly faster)
```bash
./target/release/hostname-extractor \
  -i data.jsonl.xz \
  -o hostnames.txt \
  --no-progress
```

#### Example 4: Using absolute paths
```bash
./target/release/hostname-extractor \
  -i /mnt/e/domains/merklemap_dns_records_database_25_10_2024.jsonl.xz \
  -o /home/user/extracted_hostnames.txt
```

## Understanding the Progress Bar

The progress bar shows real-time information:

```
⠠ [00:05:23] [##########>--------------------------------] 18.5 GiB/41.0 GiB (45% | 58.2 MiB/s) ETA: 00:12:15
Progress: 45% | Compressed: 18.5/41.0 GB | Decompressed: 185.0 GB | Hostnames: 1250000
```

**Components:**
- **Spinner**: Indicates the tool is running
- **Elapsed time**: How long the process has been running
- **Progress bar**: Visual representation of completion
- **Bytes/Total**: Compressed bytes read vs total compressed file size
- **Percentage**: Completion percentage
- **Speed**: Current processing speed (compressed bytes per second)
- **ETA**: Estimated time to completion
- **Detailed stats**: Shows compressed/decompressed bytes and hostname count

## Performance

### Expected Performance

For a **40GB compressed file** (400GB uncompressed):

| System Type | Processing Time | Notes |
|------------|----------------|-------|
| Modern CPU (2020+, 8+ cores) | 15-25 minutes | Typical performance |
| High-end CPU (2022+, 12+ cores) | 10-15 minutes | Best case scenario |
| Older CPU (2018-, 4 cores) | 30-45 minutes | Still acceptable |

**Memory Usage**: < 1GB (constant, regardless of file size)

**Disk Space**: Only the output file is written (typically 1-10% of compressed file size)

### Performance Factors

1. **CPU Speed**: XZ decompression is CPU-intensive and single-threaded
2. **Storage Speed**: SSD recommended (NVMe > SATA SSD > HDD)
3. **System Load**: Close other CPU-intensive applications for best performance

### Optimizations Applied

- **32MB chunk processing** - Reduces overhead
- **16MB read buffer, 2MB write buffer** - Optimized I/O
- **Byte-level pattern matching** - Uses memchr for fast searching
- **Release optimizations** - LTO, maximum optimization level
- **Minimal allocations** - Reuses buffers efficiently

## Output Format

The output file contains one hostname per line in plain text format:

```
www.example.com
mail.example.com
api.example.com
subdomain.example.org
```

**Important Notes:**
- No deduplication is performed - all hostnames are extracted in order
- UTF-8 encoding
- One hostname per line
- Empty lines are skipped

## How It Works

1. **Opens compressed file** - Reads `.xz` file directly (stays compressed on disk)
2. **Streaming decompression** - Decompresses chunks in memory (32MB at a time)
3. **Pattern matching** - Searches for `"hostname":"value"` pattern using fast byte matching
4. **Extraction** - Extracts hostname value from JSON without full parsing
5. **Buffered writing** - Writes hostnames to output file with 2MB buffer
6. **Progress tracking** - Updates progress bar in real-time
7. **Never writes decompressed file** - All decompression happens in memory

## Troubleshooting

### Problem: "command not found"
**Solution**: Make sure you're using the full path or the binary is in your PATH:
```bash
./target/release/hostname-extractor -i file.xz
```

### Problem: "No such file or directory"
**Solution**: Check that the input file path is correct. Use absolute paths if needed:
```bash
./target/release/hostname-extractor -i /full/path/to/file.xz
```

### Problem: "Permission denied"
**Solution**: Make the binary executable (Linux/macOS):
```bash
chmod +x target/release/hostname-extractor
```

### Problem: Very slow processing
**Solutions**:
1. Ensure you're using the release build: `cargo build --release`
2. Close other CPU-intensive applications
3. Check if your storage drive is slow (use SSD if possible)
4. Disable progress bar: `--no-progress` (saves ~2-5% overhead)

### Problem: Out of memory errors
**Solution**: This shouldn't happen (tool uses < 1GB), but if it does:
- Check available system memory
- Close other applications
- The tool processes in chunks, so memory usage is constant

### Problem: Build fails
**Solutions**:
1. Update Rust: `rustup update`
2. Check internet connection (needed for downloading dependencies)
3. Ensure you have enough disk space (build requires ~500MB)
4. On Windows, you may need Visual Studio Build Tools

## Project Structure

```
hostname-extractor/
├── Cargo.toml          # Project configuration and dependencies
├── README.md           # This file
└── src/
    └── main.rs         # Main application code
```

## Dependencies

- **xz2** (0.1) - XZ compression/decompression
- **clap** (4.x) - Command-line argument parsing
- **indicatif** (0.17) - Progress bar and terminal UI
- **memchr** (2.7) - Fast byte pattern matching

## Building from Source

### Development Build (faster compilation, slower runtime):
```bash
cargo build
```

### Release Build (slower compilation, optimized runtime):
```bash
cargo build --release
```

### Clean Build (remove all build artifacts):
```bash
cargo clean
cargo build --release
```

## Error Handling

- **Malformed JSON lines**: Skipped with a warning (first 10 errors shown)
- **Decompression errors**: Reported with clear error messages
- **I/O errors**: Handled gracefully with descriptive messages
- **Missing files**: Clear error message with file path

## License

This project is provided as-is for extracting hostnames from compressed JSONL files.

## Contributing

Contributions are welcome! Please ensure:
- Code follows Rust best practices
- Performance optimizations are tested
- Documentation is updated

## Support

For issues or questions:
1. Check this README for common solutions
2. Review the error messages (they're designed to be helpful)
3. Check that you're using the latest version

## Version

Current version: **0.1.0**

---

**Note**: This tool is optimized for processing very large compressed JSONL files. For smaller files (< 1GB), the overhead may seem unnecessary, but it ensures consistent performance regardless of file size.
