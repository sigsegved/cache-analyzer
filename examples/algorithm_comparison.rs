#!/usr/bin/env cargo run --example

//! # Cache Algorithm Comparison Example
//!
//! This example demonstrates how to use cache-analyzer to compare different
//! cache eviction algorithms with synthetic traffic data.

use cache_analyzer::{
    generator::{TrafficLogConfig, TrafficLogGenerator},
    models::{CacheAlgorithm, SimulationConfig},
    runner::SimulationRunner,
};
use std::{env, path::PathBuf, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 Cache Algorithm Comparison Example");
    println!("=====================================\n");

    // Generate synthetic traffic data
    println!("📊 Generating synthetic traffic data...");
    let traffic_dir = PathBuf::from("example_traffic");

    // Create a realistic web CDN scenario:
    // - 1000 RPS for 1 hour
    // - 10,000 unique objects
    // - 80% traffic from 20% of objects (80/20 rule)
    // - Object sizes: 1KB to 1MB
    // - TTL: 1 to 6 hours
    let config = TrafficLogConfig {
        rps: 1000,
        duration_hours: 1,
        unique_objects: 10000,
        popular_traffic_percent: 80,
        popular_objects_percent: 20,
        min_size: 1024,        // 1KB
        max_size: 1024 * 1024, // 1MB
        min_ttl: 3600,         // 1 hour in seconds
        max_ttl: 6 * 3600,     // 6 hours in seconds
        output_dir: traffic_dir.clone(),
    };

    let generator = TrafficLogGenerator::new(config);
    generator.generate()?;
    println!("✅ Generated traffic data in {traffic_dir:?}\n");

    // Set up simulation parameters
    let memory_size = 100 * 1024 * 1024; // 100 MB cache
    let algorithms = vec![
        CacheAlgorithm::Lru,
        CacheAlgorithm::Lfu,
        CacheAlgorithm::Lfuda,
        CacheAlgorithm::Slru,
        CacheAlgorithm::Gdsf,
    ];

    println!("🔬 Running simulation with:");
    println!("   Memory Size: {} MB", memory_size / (1024 * 1024));
    println!(
        "   Algorithms: {:?}",
        algorithms.iter().map(|a| a.as_str()).collect::<Vec<_>>()
    );
    println!();

    // Configure and run simulation
    let sim_config = SimulationConfig {
        input_dir: traffic_dir,
        memory_size,
        disk_size: 1000 * 1024 * 1024, // 1 GB (not used but required)
        algorithms: algorithms.clone(),
    };

    let start_time = Instant::now();
    let runner = SimulationRunner::new(sim_config);
    let result = runner.run()?;
    let simulation_time = start_time.elapsed();

    // Display results
    println!("🎯 Simulation Results");
    println!("====================");
    println!("Simulation took: {simulation_time:?}");
    println!("Total requests processed: {}", result.total_requests);
    println!(
        "Total data volume: {} MB",
        result.total_bytes / (1024 * 1024)
    );
    println!("Simulation duration: {:?}", result.duration);
    println!();

    // Print detailed results for each algorithm
    for (algorithm, stats) in &result.algorithm_stats {
        println!("📈 {} Performance:", algorithm.as_str());
        println!("   Hit Rate:      {:.2}%", stats.hit_rate());
        println!("   Byte Hit Rate: {:.2}%", stats.byte_hit_rate());
        println!("   Total Hits:    {}", stats.hits);
        println!("   Total Misses:  {}", stats.misses);
        println!("   Bytes Hit:     {} MB", stats.bytes_hit / (1024 * 1024));
        println!("   Bytes Missed:  {} MB", stats.bytes_miss / (1024 * 1024));
        println!();
    }

    // Show performance ranking
    let mut algorithm_performance: Vec<_> = result
        .algorithm_stats
        .iter()
        .map(|(algo, stats)| (algo, stats.hit_rate()))
        .collect();
    algorithm_performance.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

    println!("🏆 Performance Ranking (by hit rate):");
    for (i, (algo, hit_rate)) in algorithm_performance.iter().enumerate() {
        println!("   {}. {}: {:.2}%", i + 1, algo.as_str(), hit_rate);
    }
    println!();

    // Clean up (optional)
    if env::args().any(|arg| arg == "--cleanup") {
        std::fs::remove_dir_all("example_traffic").ok();
        println!("🧹 Cleaned up example traffic data");
    } else {
        println!("💡 Run with --cleanup to remove generated traffic data");
        println!("💡 Example: cargo run --example algorithm_comparison -- --cleanup");
    }

    Ok(())
}
