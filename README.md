# Cache Analyzer

[![Crates.io](https://img.shields.io/crates/v/cache-analyzer.svg)](https://crates.io/crates/cache-analyzer)
[![Documentation](https://docs.rs/cache-analyzer/badge.svg)](https://docs.rs/cache-analyzer)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.74%2B-blue.svg)](https://www.rust-lang.org)

A powerful and flexible tool for simulating, benchmarking, and comparing different cache eviction algorithms with realistic traffic patterns. Built on top of the high-performance [cache-rs](https://crates.io/crates/cache-rs) library.

## 🚀 Features

- **Multiple Cache Algorithms**: Simulate and compare industry-standard cache eviction algorithms:
  - **LRU** (Least Recently Used) - Simple and widely used
  - **LFU** (Least Frequently Used) - Frequency-based eviction
  - **LFUDA** (LFU with Dynamic Aging) - Frequency with aging mechanism
  - **SLRU** (Segmented LRU) - Two-segment LRU for better scan resistance
  - **GDSF** (Greedy Dual Size Frequency) - Size and frequency aware
- **Realistic Traffic Generation**: Create realistic cache request patterns with configurable parameters
- **High Performance**: Built on the optimized [cache-rs](https://crates.io/crates/cache-rs) caching library
- **Parallel Processing**: Multi-threaded simulations for large-scale performance testing
- **Comprehensive Analytics**: Detailed metrics and performance statistics
- **Flexible CLI**: Both library API and command-line interface
- **Cross-platform**: Works on Linux, macOS, and Windows

## 📦 Dependencies

This crate extends and builds upon the high-performance **[cache-rs](https://crates.io/crates/cache-rs)** library, which provides the core cache implementations with multiple eviction algorithms. Cache Analyzer adds simulation capabilities, traffic generation, and comprehensive benchmarking tools on top of cache-rs's efficient cache implementations.

## 🛠️ Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
cache-analyzer = "0.1.0"
```

Or install the CLI tool:

```bash
cargo install cache-analyzer
```

## 📚 Quick Start

### As a Library

```rust
use cache_analyzer::{
    models::{CacheAlgorithm, SimulationConfig},
    runner::SimulationRunner,
};
use std::path::PathBuf;

// Configure simulation
let config = SimulationConfig {
    input_dir: PathBuf::from("traffic_logs"),
    memory_size: 100 * 1024 * 1024, // 100 MB
    disk_size: 1000 * 1024 * 1024,  // 1 GB
    algorithms: vec![CacheAlgorithm::Lru, CacheAlgorithm::Lfu],
};

// Run simulation
let runner = SimulationRunner::new(config);
let results = runner.run().expect("Simulation failed");

// Analyze results
for (algorithm, result) in results {
    println!("{}: {:.2}% hit rate", 
        algorithm.as_str(), 
        result.hit_rate() * 100.0
    );
}
```

## 💻 Usage

Cache Analyzer provides two dedicated binaries for different tasks:

### 📊 Cache Analysis

Analyze and compare cache performance with different algorithms:

```bash
# Basic cache analysis with default settings
cargo run --bin cache-simulator

# Analyze with specific memory size and algorithms  
cargo run --bin cache-simulator -- --memory-size 64 --algorithms lru,lfu,gdsf

# Use your own log files
cargo run --bin cache-simulator -- --input-dir ./my_logs --memory-size 128
```

Available options:
- `--input-dir`: Directory containing log files (creates test data if not provided)
- `--memory-size`: Memory cache size in MB (default: 1)
- `--disk-size`: Disk cache size in MB (default: 50)  
- `--algorithms`: Comma-separated list of algorithms to test

### 🎯 Traffic Generation

Generate realistic web traffic patterns for testing:

```bash
# Generate traffic with default settings
cargo run --bin traffic-generator

# Generate high-volume traffic for 2 hours
cargo run --bin traffic-generator -- --rps 1000 --duration 2

# Generate traffic with custom object distribution
cargo run --bin traffic-generator -- --objects 50000 --popular-traffic 90
```

Available options:
- `--rps`: Requests per second (default: 100)
- `--duration`: Duration in hours (default: 24)
- `--objects`: Number of unique objects (default: 10000)  
- `--popular-traffic`: Percentage of traffic from popular objects (default: 80%)
- `--popular-objects`: Percentage of objects that are popular (default: 20%)
- `--min-size`, `--max-size`: Object size range in MB
- `--min-ttl`, `--max-ttl`: TTL range in hours
- `--output`: Output directory (default: traffic_logs)

### 📈 Library Usage

## Generated Traffic Pattern

The traffic generator creates realistic access patterns with the following characteristics:

1. **Shifting Popularity**: Object popularity shifts over time
2. **Zipf Distribution**: Within each popularity group, objects follow a Zipf-like distribution
3. **Size Distribution**: Object sizes are correlated with popularity (configurable)
4. **TTL Variation**: Objects have varied time-to-live settings
5. **Parallelized Generation**: One file per hour, generated in parallel

## Examples

### Video Streaming Service

```bash
cargo run -- generate \
  --rps 1000 \
  --duration 24 \
  --objects 100000 \
  --popular-traffic 80 \
  --popular-objects 20 \
  --min-size 5 \
  --max-size 50 \
  --min-ttl 1 \
  --max-ttl 24 \
  --output video_logs
```

### Social Media CDN

```bash
cargo run -- generate \
  --rps 5000 \
  --duration 12 \
  --objects 500000 \
  --popular-traffic 90 \
  --popular-objects 10 \
  --min-size 0.01 \
  --max-size 5 \
  --min-ttl 24 \
  --max-ttl 168 \
  --output social_logs
```

### API Gateway Cache

```bash
cargo run -- generate \
  --rps 10000 \
  --duration 6 \
  --objects 50000 \
  --popular-traffic 95 \
  --popular-objects 5 \
  --min-size 0.001 \
  --max-size 0.1 \
  --min-ttl 0.01 \
  --max-ttl 1 \
  --output api_logs
```

## 🏗️ Architecture

Cache Analyzer is built on top of the high-performance [cache-rs](https://crates.io/crates/cache-rs) library:

- **cache-rs**: Provides the core cache implementations with optimized eviction algorithms
- **cache-analyzer**: Adds simulation framework, traffic generation, and benchmarking capabilities

The architecture separates concerns cleanly:
- Core caching logic in cache-rs (HashMap + Doubly-linked lists)
- Simulation orchestration and metrics collection in cache-analyzer
- Traffic generation and realistic workload modeling

## 🚀 Performance

Cache Analyzer leverages the high-performance implementations from cache-rs. Typical performance characteristics:

- **LRU**: ~887ns per operation (fastest)
- **SLRU**: ~983ns per operation (good scan resistance)  
- **GDSF**: ~7.5µs per operation (size-aware)
- **LFUDA**: ~20.5µs per operation (frequency with aging)
- **LFU**: ~22.7µs per operation (pure frequency)

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request. For major changes, please open an issue first to discuss what you would like to change.

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🔗 Related Projects

- [cache-rs](https://crates.io/crates/cache-rs) - The high-performance caching library that powers Cache Analyzer
- [cache-rs repository](https://github.com/your-org/cache-rs) - Core cache implementations

## 🏷️ Keywords

cache, simulation, benchmark, performance, eviction, lru, lfu, lfuda, slru, gdsf, analysis
