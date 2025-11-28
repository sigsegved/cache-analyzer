//! # Cache Analyzer - Binary Entry Point
//!
//! This is a simple entry point that directs users to the proper binaries.
//! The main functionality has been split into dedicated binaries:
//!
//! - `cache-simulator`: Analyze cache performance with different algorithms
//! - `traffic-generator`: Generate realistic web traffic patterns
//!
//! ## Usage
//!
//! For cache analysis:
//! ```bash
//! cargo run --bin cache-simulator -- --input-dir ./logs --memory-size 64
//! ```
//!
//! For traffic generation:
//! ```bash
//! cargo run --bin traffic-generator -- --rps 1000 --duration 2
//! ```

fn main() {
    println!("Cache Analyzer Suite");
    println!("===================");
    println!();
    println!("This project provides two main tools:");
    println!();
    println!("1. Cache Simulator - Simulate and compare cache algorithms");
    println!("   Usage: cargo run --bin cache-simulator -- [OPTIONS]");
    println!(
        "   Example: cargo run --bin cache-simulator -- --memory-size 64 --algorithms lru,lfu"
    );
    println!();
    println!("2. Traffic Generator - Generate realistic web traffic patterns");
    println!("   Usage: cargo run --bin traffic-generator -- [OPTIONS]");
    println!("   Example: cargo run --bin traffic-generator -- --rps 1000 --duration 2");
    println!();
    println!("Run with --help for detailed options:");
    println!("  cargo run --bin cache-simulator -- --help");
    println!("  cargo run --bin traffic-generator -- --help");
    println!();
    println!("For more information, see the README.md file or documentation at:");
    println!("  cargo doc --open");
}
